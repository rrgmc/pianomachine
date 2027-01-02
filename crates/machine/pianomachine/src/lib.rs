//! PianoMachine: plays MIDI and KAR songs as falling notes over a keyboard.
//!
//! ```text
//! pianomachine [--soundfont BANK.sf2] [--packages DIR]... [--play] [--part N,N] [--mute N,N]
//!              [--solo N,N] [--lane L:N,N]... [--lane-name L:NAME]...
//!              [--lane-type L:notes|chords|chart|detected|chord-part|lyrics]...
//!              [--i-play L,L] [--lane-solo L,L] [--lane-hide L,L]
//!              [--timelines] [--no-timelines] [--drums] [SONG.mid]
//! pianomachine --screenshot OUT.png|OUT.bmp [--packages DIR]... [--search TEXT]
//!              [--at SECONDS] [--part N,N] [--mute N,N] [--solo N,N]
//!              [--lane L:N,N]... [--lane-name L:NAME]... [--lane-type L:TYPE]... [SONG.mid]
//! ```
//!
//! The app opens on the **song browser**: every song of every `.pmpkg` package in the data
//! folder's `packages` folder, in folders given with `--packages`, and in `PM_PACKAGES` (a path
//! list); `PM_DATA` names another data folder. Typing searches titles and artists, and filters
//! show the songs opened last, the songs starred or one package's; Enter or a click opens the song,
//! Esc goes back to the browser. A MIDI or KAR file given on the command line or dropped on the
//! window plays on its own, with one automatic part per channel. A `.pmpkg` given or dropped is
//! added: copied into the packages folder and listed (see [`opened`]).
//!
//! The SoundFont comes from `--soundfont`, else from `PM_SOUNDFONT`. With neither, the app plays
//! the recommended Colombo GM GS2 from the data folder's `soundfonts` folder; until it is there,
//! the bundled GeneralUser GS plays. The song list asks once whether to download Colombo, and the
//! app changes to it when it has (`--no-download` turns that off). When a bank set does not load, the bundled one plays,
//! with a notice saying why. `--play` starts the song given at once. `--screenshot` draws one
//! frame into a PNG (for a name ending in `.png`) or else a BMP and exits, with no sound: the song
//! at `--at`, or the browser (searching `--search`) when no song is given. `--window WxH`,
//! `--touch on|off` and `--phone portrait|landscape` open the window at a size and with the touch
//! sizes for the run, a screenshot's too (see [`pm_machine_core::form`]).
//!
//! The song list's language chip, after the filters, opens the list of the languages the songs
//! are in, each with how many; one chosen shows only its songs, under every filter, and is
//! remembered. **Ctrl+Up** and **Ctrl+Down** step through them. `--song-language TAG` and
//! `--song-language-list` show one chosen and the list open in a screenshot.
//!
//! **H** or **?**, or a click on "H: keys" on the title line, opens the keys sheet over the song:
//! every key below, grouped, in pages turned with Left and Right or a click when the window is too
//! small for all of it; H, ? or Esc closes it, and while it is open it takes every key. `--keys
//! PAGE` opens it at that page over the song given, at the start and in a screenshot.
//!
//! Settings' *Licenses* opens the Licenses page over the whole window; `--licenses` opens it at the
//! start and in a screenshot.
//!
//! A song is played on **lanes**, lettered A to F, each standing in its box of the Stage: each
//! lane shows notes (its
//! parts'), chords or the lyrics, and a part is on one lane of notes or on none (see
//! [`pm_machine_core::lanes`]). The **Lanes panel**, open as a song opens (on All parts), is where
//! they are made: *New lane* with a part, chords or the lyrics, a lane's card with its parts, its
//! settings and its **I play** (its parts fall and are silent, for the player), **Solo** and
//! **Hide** switches. The **Parts panel** is the song's configuration: each part's own Mute and
//! Solo, its lane chip, its color, the chord part and the grouping. A number key takes its part
//! off its lane, or puts it back on the lane it was last on (else on a new one); Alt with it
//! moves the part to the next lane, Alt+Shift puts it alone on a new lane; Shift with it is the
//! part's own Mute, Ctrl its own Solo. The cursor starts on the busiest part; a click on a part,
//! or on one of its falling notes, puts it there. Any part, past 9 too, is reached with the
//! cursor: Page Up and Page Down move it, and Enter, with the same modifiers, does what the
//! number key does. `0` takes every part off its lane, Shift+`0` unmutes every part and
//! Ctrl+`0` unsolos every part (their own switches; a lane's stay). Alt+N names the lane of the
//! part in focus, as a click on a lane's label does. `--part` puts parts on lane A, `--lane
//! L:N,N` on lane L, and the other lane options set lanes up at the start (see [`lane_args`]);
//! `--layout TEXT` says where they stand, as `A:40|(B/C)` (A on the left in 40% of the stage, B
//! over C on the right); `--mute` and `--solo` set the parts' own switches. Tab opens and closes the Lanes panel.
//! The room between two boxes drags, and the Lanes panel's *Arrange* turns the Stage into a place
//! to move a lane onto another's edge or middle, or to pick a shape from *Shapes*; Esc ends it.
//! **R**, or Reset in the Parts panel, puts every part back as the song first opened; the
//! first press only asks ("Sure?"), and a second within a few seconds confirms it.
//!
//! **A song opens as it was left** ([`views::last`]): its lanes, where they stand, each part's lane
//! and switches, the colors, the chord part and the drum tracks, kept by the song's hash as they
//! change.
//!
//! A song from a package, or sent by the Package Builder, first opens with its curated parts; **C**, or
//! the Parts panel's By channel switch, opens it again with one part per channel instead,
//! as a loose file gets, and back, carrying on where it was. Its fixes and default transpose apply
//! both ways. With `--screenshot`, a `.pmpkg` draws its first song, by channel with `--by-channel`.
//!
//! Beside each part's name a light is lit while a note of the part sounds, so the parts playing
//! can be told apart by ear and eye; they are always on. In the colors by part, each part's name is
//! drawn in its color.
//!
//! The drum tracks are shown while a part with drums is played; **D** keeps them shown whenever the
//! song has drums (`--drums` at the start), with the drums of the parts not played falling dimmed,
//! to keep time by while playing another part. The choice is remembered for the next start.
//!
//! The practice aids: **-** and **=** slow the song down and speed it up in 5% steps (25% to
//! 150%); `--speed PERCENT` sets the speed at the start. **A** sets a loop's start, **B** its end
//! (and goes back to A), **Backspace** clears it; Home goes to A while one is set; `--loop A,B`
//! (seconds) sets one at the start, and shows it in a screenshot. **Up** and
//! **Down** transpose by a semitone, up to an octave either way; `--transpose N` at the start.
//! **M** turns the metronome on and off (`--metronome`); **Shift+M** the bar counted in before
//! playing from the start or from A, which is on unless `--no-count-in`. **[** and **]** make the
//! click quieter and louder in 10% steps (10% to 200%); `--click-volume PERCENT` at the start.
//! The same aids are in the Practice panel, and the bottom bar has a seek bar that is clicked or
//! dragged.
//!
//! A song's lyrics are drawn in a row of their own above the falling notes; **L** hides and shows
//! them, giving the row back to the notes. `--lyrics on|off` at the start. A lane of lyrics, made
//! in the Lanes panel, draws them on the stage whatever **L** says.
//! Each falling note carries its note's name, stacked where it is too wide for the note; **K**, or
//! the Names button, hides and shows them. `--note-names on|off` at the start. **Shift+K**, or the
//! Repeats button, names only the first of a run of one key in a part, leaving the notes repeating
//! it bare; `--repeated-names on|off` at the start.
//! **Z**, or the Auto-fit button, fits the keyboard to the section of the song being played
//! (fifteen seconds at least) rather than to the whole song, so the keys are wider where the
//! notes stay close together; `--auto-fit on|off` at the start (on).
//!
//! The switches of the panels that are the player's and not a song's (metronome,
//! count-in, click volume, lyrics, names, repeats, auto-fit, colors) are remembered in
//! `settings.json` (see [`settings`]) when changed in the app; a command line switch is for its run
//! only.
//! The screen shows the parts played, with the parts on the other lanes beside them: the
//! **Stage**. The title row's **Parts band** (F1) shows or hides the parts band over it, and
//! **All parts** (F2) turns on and off every part of the song on the whole screen, on a warmer
//! background edged in the accent, in place of the Stage; the lanes are kept while All parts is
//! on, and making lanes never closes it, so several can be made before turning it off. F3 to F7
//! open and close the panels (Lanes, Parts, Practice, View, Settings), as their buttons right of
//! the rule do. Its notes are always colored by part, whatever
//! the color scheme chosen for the lanes played. It can be a grid instead (Shift+A, the View
//! panel, `--every-grid on|off`): a box per kind of instrument, each with its own keys, and the
//! drums a box of their own tracks unless they are only a row of pads (Shift+D, the View panel,
//! `--grid-drums on|off`).
//! **Shift+F1**, **Shift+F2** and **Shift+F4**, or the View panel's Colors, choose the color scheme
//! of the lanes played: by pitch class, by part, or by octave (a hue per octave, lighter from C to
//! B); `--colors pitch|part|octave` at the start. **Shift+F3**, or the View panel's Softer colors, draws
//! every note color at 45% of its brightness, for a screen that glares less;
//! `--soft-colors on|off` at the start. The View panel's Note strength, or
//! `--note-strength on|off`, has the falling notes say how hard they are struck, as the drum
//! tracks always do: a white triangle across the top of a strong note, and, where the colors are
//! the pitches', a soft note lifted toward white. The View panel's Darken sounding notes, or
//! `--dim-sounding on|off`, draws a note dark once it starts sounding, so the notes still to
//! play are the brightest on the screen; the key it lights keeps the note's full color. The
//! View panel's Chord keys in note colors, or `--chord-note-colors on|off`, has a lane of chords
//! light its keys in the notes' colors, by the scheme above, rather than in blue (on at first).
//! The View panel's Note names on the
//! neck, or `--neck-names on|off`, letters the dots and open-string rings on a guitar or
//! ukulele lane's neck with their notes, apart from the note names on the falling notes (off at
//! first). The View panel's Chord bass key, or
//! `--chord-bass on|off`, has a lane of chords show a slash chord's bass under the chord (on at
//! first); a lane's Bass button in the Lanes panel, or `--lane-bass C:auto|on|off`, overrides it
//! for that lane. A lane of chords' instrument setting, or
//! `--lane-instrument C:keys|guitar|ukulele|staff|names`, draws its chords on a guitar's or a
//! ukulele's strings, on a staff, or as their names alone, in place of keys; the View panel's
//! Chord names in root colors, or `--chord-name-colors on|off`, writes those names in their
//! root's pitch color. The song's chord part (the Parts panel's Chord part, or Shift+C on the
//! part in focus) is where the lyrics' chords (`--chords off|chart|part`), the lanes' chord
//! part choice and a lane of chords from the chord part take their chords.
//!
//! Built with the `midi` feature, the song can play through an external synthesizer and the keys
//! pressed on a MIDI instrument light up: **O** cycles the output (the built-in synthesizer, then
//! each MIDI output), **I** the input (none, then each MIDI input), **T** turns thru on and off
//! (what is played on the input sounds with the song). **Shift+O** and **Shift+I**, or a click on
//! "Out:" or "In:" in the status line, open a list of the outputs or inputs to pick from with the
//! arrows and Enter, or a click; `--port-list out|in` draws one in a screenshot. `--midi-out NAME`
//! and `--midi-in NAME` choose them at the start by name or part of one, `--midi-thru` turns thru
//! on, `--midi-thin` thins the song's messages for a slow link such as Bluetooth MIDI,
//! `--midi-level PERCENT` (**Shift+[** and **Shift+]**, 10% to 100%) sends the song's parts
//! quieter to the port, for an instrument that plays them louder than the keys the person
//! presses on it; `--held
//! KEYS` and `--held-drums KEYS` draw keys and drum pads as held in a screenshot, and with `--wait`,
//! `--awaited KEYS` (`--struck KEYS` of them) as the keys the song waits for.
//!
//! **The chord played** (the View panel; off at first, or `--played-chord on`)
//! names, above the left end of the keys, the chord the keys held on the input spell: only those
//! under the split, the left hand's (`--chord-split KEY`, middle C at first). Keys that spell no
//! chord are left unnamed. See [`pm_song::name_held`].
//!
//! **Your own keyboard** (the View panel; off at first, or `--input-keyboard on`) draws every key
//! your instrument has as a band across the foot of the screen, over the row of drum pads, and
//! marks the keys you hold on it. The lanes' keys fit the parts played, so a press outside them
//! is not marked there; this band is where every press lands. Its range is one of the usual sizes
//! (the View panel steps through them) or any range at all with `--input-keys C2:C7`. It is drawn
//! only while a MIDI input is connected.
//!
//! **Ctrl+L**, on either screen, opens the list of languages the app speaks (US English and
//! Brazilian Portuguese, each named in itself, after the system's): the choice takes effect at
//! once and is remembered. `--locale TAG` chooses one for a run only, and `--language-list` draws
//! the list in a screenshot. **Ctrl+Shift+L** says the General MIDI instrument names that name
//! parts in that language or in their original English, remembered too;
//! `--instrument-names translated|original` for a run. See [`words`].
//!
//! `--api-card` draws the address card in a screenshot, as the home network shows it: the page's
//! address and QR code, the code, and the remote's QR code beside the page's.
//!
//! `--remote-form` draws the song list's *Remote* open in a screenshot, once it has found an app
//! on the home network or a few seconds have passed (`pm_api::discover`).
//!
//! `--library-list` draws Settings' *Song library* list open in a screenshot, likewise once it
//! has found a song library on the home network or a few seconds have passed.
//!
//! The title row's Lanes, Parts, Practice, View and Settings open a panel beside the notes, which
//! narrow to make room; each slim panel is remembered.
//! **G** shows each part's timeline in the Parts panel under its name, remembered.
//! **Ctrl+,** opens and closes Settings, and Escape ends Arrange, or closes the panel open. `--panel
//! lanes|slim-lanes|parts|slim|practice|view|settings|none` draws one in a screenshot, Lanes
//! unless another is named. See `pm_display::panels`.

mod bank;
mod controlling;
mod lane_args;
mod library_list;
mod licenses;
mod machine;
mod register;
mod remote;
// The phones' entry point is `phone.rs`, which only Android and iOS compile.
#[cfg(any(target_os = "android", target_os = "ios"))]
mod phone;
#[cfg(any(target_os = "android", target_os = "ios"))]
pub use phone::run_on_phone;
mod views;
mod views_menu;

// The machine under the screen, in `pm-machine-core`: named here so the modules read as they did
// when they were this crate's own.
use pm_display::icon::Program;
#[cfg(feature = "midi")]
use pm_machine_core::args::held_keys;
use pm_machine_core::args::part_numbers;
use pm_machine_core::audiofocus;
use pm_machine_core::clock::{Clock, FrameMeter};
use pm_machine_core::form::{Form, Insets};
#[cfg(feature = "midi")]
use pm_machine_core::midi;
use pm_machine_core::prepared::{Curation, Prepared, busiest_part, singing_parts};
use pm_machine_core::song_list::{self, ON_SCREEN_KEYBOARD, SongList, Told};
use pm_machine_core::song_lists::SongLists;
use pm_machine_core::window::{WINDOW_IS_FIXED, plain_window_rect};
use pm_machine_core::{
    audio, browser, fetch, language, opened, pacing, practice, scan, settings, share,
    song_language, touch, typing, words,
};
use pm_machine_core::{install_logging, ioscfg};

use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use crate::words::{say, say_hint, say_hint_with, say_with};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use pm_audio::{AudioOutput, Command, WaitPoints};
use pm_display::Awaited;
use pm_display::Grid as LaneGrid;
use pm_display::Sheet;
use pm_display::battery::Battery;
use pm_display::layout::Drop as LaneDrop;
use pm_display::menu::{self, Item as MenuItem, MenuHit, MenuView};
use pm_display::ui::Layer;
use pm_display::view::Spotlit;
use pm_display::{
    ApiRows, ChoiceHit, ChoiceList, ChordPartChoice, ChordsFrom, ColorOpen, FrameHit, FrameView,
    LaneChoice, LaneLine, LaneShows, LaneType, LanesHit, LanesLayout, LanesList, LanesSheet,
    LanesView, Letter, Listening, NewLaneOf, Notice, PanelId, PanelSection, PanelState, PartsHit,
    PartsLayout, PartsList, PartsView, PutOn, RollChords, ScreenOn, SideHit, SidePanelLayout,
    SongFrame, Transport,
};
use pm_display::{Arrange, ArrangeHit, Layout, Lead, ListItem, ListPopup, Split};
use pm_display::{BandView, PartsBand};
use pm_display::{
    BrowserHit, BrowserLayout, ColorGuide, ControlHit, Controls, DrumTrack, DrumTracks,
    HelpSection, HelpSheet, LyricChords, LyricsPosition, LyricsView, Overlay, PartLine,
    PlayedChords, QrMatrix, Scheme, Screen, SheetSize, Shown, StaffLine, Text,
};
use pm_machine_core::compact::Fit;
use pm_machine_core::lanes::{ByLetter, Lane, Lanes, NewLaneRefused};
use pm_machine_core::wait::{self, WaitNote};
use pm_pkg::{Grouping, SongEntry};
use pm_song::{NO_PART, Parts, Song};
use rustysynth::SoundFont;
use sdl3::event::{Event, WindowEvent};
use sdl3::keyboard::{Keycode, Mod, Scancode};
use sdl3::mouse::MouseButton;
use sdl3::render::FRect;
use sdl3::render::WindowCanvas;

use crate::audio::{Device, SongPlace, carry_on_commands, restore_commands};
use crate::browser::Grid;
use crate::practice::{LoopSet, Practice, clock_time};
use crate::settings::{Settings, WindowRect};
use crate::views_menu::{Answer, FolderFor, Line, Menu};

/// How far the arrow keys move.
const SEEK_STEP_US: u64 = 5_000_000;

/// How much larger lyrics are than the rest of the text.
const LYRICS_SCALE: f32 = 1.6;

/// The largest the words of the lyrics' sheet of medium letters are drawn, beside the text: a sheet is read from a
/// music stand's distance, and a smaller lane draws it smaller.
const SHEET_SCALE: f32 = 2.8;

/// The most characters a lane's name takes.
const LANE_NAME_MAX: usize = 40;

/// How long a notice stays on the screen.
const NOTICE_FOR: Duration = Duration::from_millis(2_500);

/// How often the song's setup is looked at, to be written as its last when it has changed
/// ([`App::poll_last`]).
const LAST_EVERY: Duration = Duration::from_secs(1);

/// How often the keys wait mode waits for pulse, a little under once a second: steady enough not
/// to hurry the player, quick enough to catch the eye.
const WAIT_PULSE_HZ: f32 = 0.8;

/// How many lanes a compact screen shows and makes, A to C: three still fit a phone, and more
/// would leave keys too narrow to play.
const COMPACT_LANES: usize = 3;

/// The whole panel a menu's panel is a part of: the Practice panel's speed and loop, transpose
/// and metronome, the View panel, and the Settings panel's sound, language, updates and about.
fn sheet_panel(sheet: Sheet) -> PanelId {
    match sheet {
        Sheet::SpeedLoop | Sheet::Transpose | Sheet::Metronome => PanelId::Practice,
        Sheet::View => PanelId::View,
        Sheet::Sound | Sheet::Language | Sheet::Updates | Sheet::About => PanelId::Settings,
    }
}

/// The lanes a compact screen shows: the first three there are, by letter.
fn compact_letters(lanes: &Lanes) -> Vec<Letter> {
    lanes
        .iter()
        .map(|(letter, _)| letter)
        .take(COMPACT_LANES)
        .collect()
}

/// The layout `lanes` stand in on a compact screen's `stage`: their own, less the lanes past the
/// first three ([`compact_letters`]), which are kept but not shown, and turned on a stage taller
/// than wide.
fn compact_layout(lanes: &Lanes, stage: FRect) -> Layout {
    let first = compact_letters(lanes);
    let mut layout = lanes.layout().clone();
    for letter in layout.letters() {
        if !first.contains(&letter) {
            layout.remove(letter);
        }
    }
    if stage.h > stage.w {
        layout.turned()
    } else {
        layout
    }
}

/// The shapes the lanes a compact screen shows can stand in ([`Layout::shapes`]), in landscape
/// terms, the lanes in the order their layout now has them.
fn compact_shapes(lanes: &Lanes) -> Vec<Layout> {
    let first = compact_letters(lanes);
    let mut letters: Vec<Letter> = lanes.layout().letters();
    letters.retain(|letter| first.contains(letter));
    for letter in first {
        if !letters.contains(&letter) {
            letters.push(letter);
        }
    }
    Layout::shapes(&letters)
}

/// The menu's panel `--panel` names, by the compact menu's names for them.
fn sheet_named(name: &str) -> Option<Sheet> {
    Some(match name {
        "speed" => Sheet::SpeedLoop,
        "transpose" => Sheet::Transpose,
        "metronome" => Sheet::Metronome,
        "sound" => Sheet::Sound,
        "language" => Sheet::Language,
        "updates" => Sheet::Updates,
        "about" => Sheet::About,
        _ => return None,
    })
}

/// How long Reset waits for the second click that confirms it: as long as its notice shows.
const RESET_CONFIRM_FOR: Duration = NOTICE_FOR;

/// How far the position must move while the seek bar is dragged before it is sought again.
const DRAG_SEEK_US: u64 = 50_000;

/// The text size, in points; multiplied by the display's scale.
const TEXT_PT: f32 = 20.0;

/// Whether the battery shows at the bottom right, as on a tablet or a phone, where the app hides
/// the system's status bar; a computer keeps its own. Not in the iOS simulator: it has no battery
/// (UIKit gives the level as unknown, so nothing would show), and it ignores turning battery
/// monitoring on, which SDL asserts it did three seconds after each read
/// (`SDL_UIKit_UpdateBatteryMonitoring`): a debug build's modal alert that stopped every touch.
/// SDL dropped that assertion after 3.4.22 (libsdl-org/SDL#16913); with no battery to show, the
/// simulator still skips the read.
const SHOWS_BATTERY: bool = cfg!(any(
    target_os = "android",
    all(target_os = "ios", not(target_env = "sim"))
));

/// How often the battery is read again: its level moves slowly, and iOS gives it in 5% steps.
const BATTERY_EVERY: Duration = Duration::from_secs(30);

/// Whether the window is made full screen to hide the system's bars, as the app hides the status
/// bar on a tablet. On Android a window lies under the status and navigation bars (drawn edge to
/// edge from API 35) unless it is full screen, which SDL makes immersive: the bars hidden, a swipe
/// in from an edge showing them for a moment. The song screen is laid out for a window with nothing
/// over it; iOS's borderless window already hides its status bar. The compact layout keeps the
/// safe area clear as well, for a phone's cutout.
const HIDES_SYSTEM_BARS: bool = cfg!(target_os = "android");

/// Whether F10 opens the packages folder in a file manager, as KaraokeMachine's `FILE_MANAGER`:
/// nothing on iOS or Android takes a folder and shows it (`sm-osopen` would answer `NotFound`).
const FILE_MANAGER: bool = !cfg!(any(target_os = "android", target_os = "ios"));

/// Whether F11 opens the admin page in the system's browser, as KaraokeMachine's `WEB_BROWSER`
/// opens its remote: on iOS and Android the browser would cover the app, on the one screen where
/// the page and the app are the same screen.
const WEB_BROWSER: bool = !cfg!(any(target_os = "android", target_os = "ios"));

/// How the keys sheet names the admin page's key. **Ctrl+F11 on macOS**, as KaraokeMachine's:
/// the window server takes a bare F11 for Show Desktop before the app is offered it. Both
/// spellings open the page everywhere; only what the sheet says differs.
const ADMIN_PAGE_KEY: &str = if cfg!(target_os = "macos") {
    "Ctrl+F11"
} else {
    "F11"
};

/// The keys sheet, open on page `page`: every key of the song screen, by what it is for. A key
/// named in words (`keys-key-…`, such as Space or Up / Down) is said in the language; the others
/// are written as the keyboard prints them.
fn keys_sheet(page: usize) -> HelpSheet {
    let key = |keys: &str| {
        if keys.starts_with("keys-key-") {
            say(keys)
        } else {
            keys.into()
        }
    };
    let section = |title: &str, keys: &[(&str, &str)]| HelpSection {
        title: say(title),
        keys: keys
            .iter()
            .map(|&(keys, words)| (key(keys), say(words)))
            .collect(),
    };
    #[cfg_attr(
        not(feature = "midi"),
        allow(unused_mut, reason = "the MIDI keys are added only with `midi`")
    )]
    let mut sections = vec![
        section(
            "keys-section-playing",
            &[
                ("keys-key-space", "keys-play-pause"),
                ("keys-key-left-right", "keys-seek"),
                ("Home", "keys-home"),
                ("Shift+Esc", "keys-back"),
                ("Esc", "keys-close-panel"),
                ("keys-key-h-or-question", "keys-sheet"),
                ("Shift+H", "keys-color-guide"),
                ("Ctrl+L", "keys-language"),
                ("Ctrl+,", "keys-settings"),
            ],
        ),
        section(
            "keys-section-lanes",
            &[
                ("1-9", "keys-play-part"),
                ("Alt+1-9", "keys-next-lane"),
                ("Alt+Shift+1-9", "keys-new-lane"),
                ("Enter", "keys-play-picked"),
                ("Alt+Enter", "keys-picked-next-lane"),
                ("Alt+Shift+Enter", "keys-picked-new-lane"),
                ("0", "keys-clear-lanes"),
                ("Alt+N", "keys-name-lane"),
            ],
        ),
        section(
            "keys-section-parts",
            &[
                ("Shift+1-9", "keys-mute-part"),
                ("Ctrl+1-9", "keys-solo-part"),
                ("PgUp / PgDn", "keys-pick-part"),
                ("Shift / Ctrl+Enter", "keys-mute-solo-picked"),
                ("Shift+0", "keys-unmute-all"),
                ("Ctrl+0", "keys-unsolo-all"),
                ("R R", "keys-reset-parts"),
                ("C", "keys-grouping"),
                ("Shift+C", "keys-chord-part"),
                ("V", "keys-views"),
            ],
        ),
        section(
            "keys-section-practice",
            &[
                ("- / =", "keys-speed"),
                ("keys-key-up-down", "keys-transpose"),
                ("A / B", "keys-loop"),
                ("Alt+A / Alt+B", "keys-loop-exact"),
                ("Backspace", "keys-clear-loop"),
                ("M", "keys-metronome"),
                ("Shift+M", "keys-count-in"),
                ("[ / ]", "keys-click-volume"),
            ],
        ),
        section(
            "keys-section-view",
            &[
                ("F1", "keys-parts-band"),
                ("F2", "keys-every"),
                ("F3-F7", "keys-panels"),
                ("Tab", "keys-lanes-panel"),
                ("Ctrl+Tab", "keys-clear-stage"),
                ("L", "keys-lyrics"),
                ("K", "keys-note-names"),
                ("Shift+K", "keys-repeated-names"),
                ("Z", "keys-auto-fit"),
                ("Shift+F1 / F2 / F4", "keys-colors"),
                ("Shift+F3", "keys-soft-colors"),
                ("G", "keys-part-timelines"),
                ("Shift+A", "keys-every-grid"),
                ("D", "keys-drums-always"),
                ("Shift+D", "keys-grid-drums"),
                ("Ctrl+Shift+L", "keys-instrument-names"),
            ],
        ),
    ];
    if FILE_MANAGER {
        sections[0]
            .keys
            .push(("F10".into(), say("keys-packages-folder")));
    }
    if WEB_BROWSER {
        sections[0]
            .keys
            .push((ADMIN_PAGE_KEY.into(), say("keys-admin-page")));
    }
    #[cfg(feature = "midi")]
    sections.push(section(
        "keys-section-midi",
        &[
            ("O / I", "keys-next-port"),
            ("Shift+O / I", "keys-list-ports"),
            ("T", "keys-thru"),
            ("W", "keys-thin"),
            ("Shift+W", "keys-wait"),
            ("Shift+[ / ]", "keys-midi-level"),
        ],
    ));
    HelpSheet {
        title: say("keys-title"),
        sections,
        page,
        locale: words::locale(),
    }
}

/// The MIDI options, added to the usage.
#[cfg(feature = "midi")]
const MIDI_USAGE: &str = "\n       MIDI: [--midi-out NAME] [--midi-in NAME] [--midi-in-channels LIST] \
                          [--midi-thru] [--midi-thin] [--midi-level PERCENT] [--wait] \
                          [--wait-octaves exact|near|any] [--wait-chord 1s|2s|3s] \
                          [--wait-doubles all|no-bass|one]; \
                          with --screenshot, [--held KEY,KEY] [--held-drums KEY,KEY] \
                          [--awaited KEY,KEY [--struck KEY,KEY]] \
                          [--port-list out|in]";
#[cfg(not(feature = "midi"))]
const MIDI_USAGE: &str = "";

const USAGE: &str = "usage: pianomachine [--soundfont BANK.sf2 | --no-download] [--packages DIR]...                      [--play] \
                     [--part N,N] [--mute N,N] [--solo N,N] [--lane L:N,N]... \
                     [--lane-name L:NAME]... [--lane-type L:notes|chords|chart|detected|chord-part|lyrics]... [--lane-bass L:auto|on|off]... [--lane-instrument L:keys|guitar|ukulele|staff|names|sheet]... [--lane-clef L:auto|treble|bass|grand]... [--lane-capo L:none|1|2|3|4|5|6|7]... [--lane-drums L:sounds|drums]... [--lane-simplify L:on|off]... [--i-play L,L] [--lane-solo L,L] [--lane-hide L,L] [--layout TEXT] [--speed PERCENT] \
                     [--transpose N] \
                     [--loop A,B] [--keys PAGE] [--color-guide] [--licenses] [--metronome] [--no-count-in] [--click-volume PERCENT] \
                     [--lyrics on|off] [--chords off|chart|part] [--roll-chords off|chart|part|detected|struck] [--chord-name-colors on|off] [--beat-lines on|off] [--hit-line on|off] [--staff-line 25|33|50] [--sheet-size small|medium|large] [--every-grid on|off] [--grid-speed on|off] [--grid-drums on|off] [--seek-timeline on|off] [--parts-band on|off] [--last-chord on|off] [--played-chord on|off] [--chord-split KEY] [--input-keyboard on|off] [--input-keys LOW:HIGH] [--note-timing MS] [--instrument-names translated|original] [--note-names on|off] [--repeated-names on|off] [--auto-fit on|off] \n                     [--timelines] [--no-timelines] [--drums] \
                     [--colors pitch|part|octave] [--soft-colors on|off] [--note-strength on|off] [--dim-sounding on|off] [--chord-note-colors on|off] [--staff-note-colors on|off] [--neck-names on|off] [--staff-names on|off] [--staff-durations on|off] [--chord-bass on|off] [--api | --api-network | --no-api] [--api-port N] [--remote ADDRESS [--remote-code CODE]] [SONG.mid | PACKAGE.pmpkg]\n       \
                     pianomachine --screenshot OUT.png|OUT.bmp [--packages DIR]... [--search TEXT] [--song-language TAG] [--song-language-list] \
                     [--at SECONDS] [--part N,N] [--mute N,N] [--solo N,N] [--every on|off] \
                     [--lane L:N,N]... [--lane-name L:NAME]... [--lane-type L:TYPE]... [--lane-bass L:auto|on|off]... [--lane-instrument L:INSTRUMENT]... [--lane-clef L:auto|treble|bass|grand]... [--lane-capo L:none|1|2|3|4|5|6|7]... [--lane-drums L:sounds|drums]... [--lane-simplify L:on|off]... [--i-play L,L] [--lane-solo L,L] [--lane-hide L,L] [--layout TEXT] \
                     [--speed PERCENT] \
                     [--transpose N] [--loop A,B] [--keys PAGE] [--color-guide] [--chord-part N] [--language-list] [--api-card] [--remote-form] [--library-list] [--panel lanes|slim-lanes|parts|slim|practice|view|settings|speed|transpose|metronome|sound|language|updates|about|none] [--menu] \
                     [--remote ADDRESS [--remote-code CODE]] [SONG.mid | PACKAGE.pmpkg [--by-channel]]\n       \
                     pianomachine --register | --unregister   (.pmpkg packages open with this app)";

struct Args {
    soundfont: Option<PathBuf>,
    /// The window's size and touch sizes, when the command line chose them for this run.
    form: Form,
    /// Whether, with no bank set, Colombo may be asked about and downloaded (not with
    /// `--no-download`).
    download: bool,
    /// Package folders from `--packages`, before `PM_PACKAGES` and the data folder's.
    packages: Vec<PathBuf>,
    /// The folder of loose MIDI and KAR files from `--song-folder`, read for this run instead of
    /// the folder remembered, and not remembered itself.
    song_folder: Option<PathBuf>,
    song: Option<PathBuf>,
    play: bool,
    screenshot: Option<PathBuf>,
    /// Another app to control from the start, for this run only (`--remote ADDRESS`, its code
    /// with `--remote-code`); with `--screenshot`, its screen once it answers (its song list
    /// searched for `--search`).
    remote: Option<pm_machine_core::remote::RemoteTarget>,
    /// The search a browser screenshot shows.
    search: String,
    at_us: u64,
    /// Parts soloed on their own at the start, numbered from 0.
    solo: Vec<usize>,
    /// Whether All parts is shown in a screenshot (`--every on|off`); `None` leaves it
    /// as a song opens.
    every: Option<bool>,
    /// The lane options at the start (`--lane`, `--lane-type`, …), by letter, and the parts
    /// `--part` puts on lane A.
    lanes: lane_args::LaneArgs,
    /// Whether the Parts panel shows the parts' timelines under their names (`--timelines`,
    /// `--no-timelines`).
    timelines: bool,
    /// Whether the General MIDI instrument names are said in the app's language at the start,
    /// rather than in their original English.
    translate_instruments: bool,
    /// Whether the row of drum pads is shown whenever the song has drums (`--drums`).
    drums: bool,
    /// Whether a screenshot of a package's song groups its parts by channel (`--by-channel`).
    by_channel: bool,
    /// Parts muted at the start, numbered from 0.
    mute: Vec<usize>,
    /// The practice aids at the start.
    practice: Practice,
    /// Whether lyrics are shown at the start.
    lyrics: bool,
    /// Whether the lyrics above the notes take two lines at the start (`--lyrics-lines`).
    lyrics_two_lines: bool,
    /// Which chords are drawn over the lyrics at the start (`--chords`).
    chords: LyricChords,
    /// Which chords the lanes show at the start (`--roll-chords`).
    roll_chords: RollChords,
    /// Whether a line falls across the lanes at every beat at the start (`--beat-lines`).
    beat_lines: bool,
    /// Whether notes are played as they cross a line above the keys at the start (`--hit-line`).
    hit_line: bool,
    /// Where the play line stands on a staff lane at the start (`--staff-line`).
    staff_line: StaffLine,
    /// How large the letters of a chord sheet are at the start (`--sheet-size`).
    sheet_size: SheetSize,
    /// Whether All parts is a grid of a box per kind of instrument at the start
    /// (`--every-grid`).
    every_grid: bool,
    /// Whether the grid's boxes fall as fast as the whole stage at the start (`--grid-speed`).
    grid_speed: bool,
    /// Whether the drums are a box of their own in the grid at the start (`--grid-drums`).
    grid_drums: bool,
    /// Whether the combined timeline of the parts on the lanes is shown under the seek bar at the
    /// start (`--seek-timeline`).
    seek_timeline: bool,
    /// Whether the parts band shows over the Stage while it has lanes, at the start
    /// (`--parts-band`).
    parts_band: bool,
    /// Whether the chord that last reached the keyboard is named in each lane's corner at the
    /// start (`--last-chord`).
    last_chord: bool,
    /// Whether the chord held on the MIDI instrument is named above the keys at the start
    /// (`--played-chord`).
    played_chord: bool,
    /// The key the left hand ends below, for that chord (`--chord-split`).
    chord_split: u8,
    /// Whether the player's own keyboard is a band across the foot of the screen at the start
    /// (`--input-keyboard`).
    input_keyboard: bool,
    /// The lowest key of that keyboard, and the highest (`--input-keys`).
    input_first: u8,
    /// Its highest key.
    input_last: u8,
    /// How much later than the sound the falling notes land, in milliseconds (`--note-timing`).
    note_timing_ms: i16,
    /// Whether falling notes carry their names at the start.
    note_names: bool,
    /// Whether every note of a run of one key is named at the start, not only the first.
    repeated_names: bool,
    /// Whether the keyboard fits the section of the song being played at the start.
    auto_fit: bool,
    /// How notes are colored at the start.
    scheme: Scheme,
    /// Whether the note colors are softened at the start (`--soft-colors`).
    soft_colors: bool,
    /// Whether the falling notes say how hard they are struck at the start (`--note-strength`).
    note_strength: bool,
    /// Whether a note goes dark once it starts sounding at the start (`--dim-sounding`).
    dim_sounding: bool,
    /// Whether a bent note shows the key it bends to at the start (`--bends`).
    bends: bool,
    /// Whether a bend to the next key joins the two notes in one box cut corner to corner,
    /// rather than an arrow, at the start (`--bend-join`).
    bend_join: bool,
    /// Whether a lane of chords lights its keys in the notes' colors at the start
    /// (`--chord-note-colors`).
    chord_note_colors: bool,
    /// Whether a staff chord lane colors its noteheads in the notes' colors
    /// (`--staff-note-colors`).
    staff_note_colors: bool,
    /// Whether a fretted lane's neck letters its dots with their notes at the start
    /// (`--neck-names`).
    neck_names: bool,
    /// Whether a staff chord lane's noteheads carry their notes' letters beside them
    /// (`--staff-names`).
    staff_names: bool,
    /// Whether a staff lane of notes writes their lengths as note values at the start
    /// (`--staff-durations`).
    staff_durations: bool,
    /// Whether a lane of chords shows a slash chord's bass at the start (`--chord-bass`).
    chord_bass: bool,
    /// Whether a lane of chord names writes each in its root's color at the start
    /// (`--chord-name-colors`).
    chord_name_colors: bool,
    /// The song's chord part in a screenshot, by its number from 1 (`--chord-part`); `None`
    /// leaves it to the song.
    chord_part: Option<usize>,
    /// The port the API listens on (`--api-port`); `None` takes [`pm_api::DEFAULT_PORT`].
    api_port: Option<u16>,
    /// Who this run's API listens to, whatever the settings say: `--api` and `--api-port` this
    /// device, `--api-network` the home network, `--no-api` nothing. `None` follows the setting.
    api: Option<Listening>,
    /// The language for this run (`--locale TAG`), over the one chosen in the app.
    locale: Option<String>,
    /// The MIDI output (`--midi-out`), by name or part of one.
    #[cfg(feature = "midi")]
    midi_out: Option<String>,
    /// The MIDI input (`--midi-in`), by name or part of one.
    #[cfg(feature = "midi")]
    midi_in: Option<String>,
    /// Whether thru is on at the start (`--midi-thru`).
    #[cfg(feature = "midi")]
    midi_thru: bool,
    /// Whether the song's messages are thinned for a slow link (`--midi-thin`).
    #[cfg(feature = "midi")]
    midi_thin: bool,
    /// Whether the song named starts in wait mode (`--wait`).
    #[cfg(feature = "midi")]
    wait: bool,
    /// How loud the song is sent to the MIDI output (`--midi-level`), the level remembered
    /// unless the switch gives another for the run.
    #[cfg(feature = "midi")]
    midi_level: pm_midi::Level,
    /// The input's channels to read (`--midi-in-channels`); `None` for the automatic choice.
    #[cfg(feature = "midi")]
    midi_in_channels: Option<u16>,
    /// Keys drawn as held in a screenshot, one bit per key: `--held`, and on the drum channel
    /// `--held-drums`.
    #[cfg(feature = "midi")]
    held: (u128, u128),
    /// Keys a screenshot draws as wait mode awaiting them, one bit per key: `--awaited`, and of
    /// those the ones already struck, `--struck`. They show on the wait lane with `--wait`.
    #[cfg(feature = "midi")]
    awaited: (u128, u128),
    /// The port list a screenshot shows open (`--port-list`).
    #[cfg(feature = "midi")]
    port_list: Option<pm_midi::Direction>,
    /// Whether a screenshot shows the language list open (`--language-list`).
    language_list: bool,
    /// Whether a screenshot shows the address card open, as on the home network (`--api-card`).
    api_card: bool,
    /// Whether a screenshot shows the song list's *Remote* open, with the apps it found on the
    /// home network (`--remote-form`).
    remote_form: bool,
    /// Whether a screenshot shows Settings' *Song library* list open, with the libraries it found
    /// on the home network (`--library-list`).
    library_list: bool,
    /// The panel a screenshot shows open (`--panel`): Lanes unless another is named, or none.
    panel: Option<PanelId>,
    /// The part of that panel a compact screenshot shows as a sheet (`--panel speed`, and
    /// the compact menu's other names); `None` shows the panel's first.
    sheet: Option<Sheet>,
    /// Whether a compact screenshot shows the folding menu unfolded (`--menu`).
    menu: bool,
    /// Whether a screenshot of the song list shows it as a table (`--table`).
    table: bool,
    /// The only language whose songs a screenshot of the song list shows (`--song-language`).
    song_language: Option<String>,
    /// Whether a screenshot of the song list shows its languages' list open
    /// (`--song-language-list`).
    song_language_list: bool,
    /// Whether a browser screenshot shows the folders list open.
    song_folder_list: bool,
    /// Whether that panel is the slim Parts panel, the part in focus opened (`--panel slim`);
    /// `None` leaves the remembered setting alone.
    parts_slim: Option<bool>,
    /// Whether that panel is the slim Lanes panel (`--panel slim-lanes`), as a tablet opens it;
    /// `None` leaves the remembered setting alone.
    lanes_slim: Option<bool>,
    /// The page of the keys sheet open over the song given, at the start and in a screenshot,
    /// from 0 (`--keys PAGE`, from 1).
    keys_page: Option<usize>,
    /// Whether the color guide is open over the song given, at the start and in a screenshot
    /// (`--color-guide`).
    color_guide: bool,
    /// Whether the Licenses page opens at the start, and in a screenshot (`--licenses`).
    licenses: bool,
}

/// A port name given to `--midi-out` or `--midi-in`.
#[cfg(feature = "midi")]
fn port_arg(option: &str, value: Option<std::ffi::OsString>) -> Result<String> {
    value
        .map(|v| v.to_string_lossy().into_owned())
        .filter(|v| !v.is_empty())
        .with_context(|| format!("{option} needs a port name, or part of one"))
}

/// A key's name with its octave, as the keyboard writes it: `C4` for middle C.
/// The part a click off a note in a box of the grid picks among the box's `parts`: the one after
/// `focus` when it is among them, round to the first after the last, else the first.
fn next_in_box(parts: &[usize], focus: Option<usize>) -> Option<usize> {
    let at = focus.and_then(|focus| parts.iter().position(|&p| p == focus));
    match at {
        Some(at) => parts.get((at + 1) % parts.len()).copied(),
        None => parts.first().copied(),
    }
}

fn split_name(key: u8) -> String {
    format!(
        "{}{}",
        pm_display::keyboard::note_name(key),
        i16::from(key / 12) - 1
    )
}

/// Names the chords held on either side of `split`: the keys below `split` (left hand) and the
/// keys at or above `split` (right hand).
fn split_played_chords(held: u128, split: u8) -> (Option<String>, Option<String>) {
    let below = if split < 128 {
        (1u128 << split) - 1
    } else {
        u128::MAX
    };
    let left = pm_song::name_held(held & below).map(|c| c.to_string());
    let right = pm_song::name_held(held & !below).map(|c| c.to_string());
    (left, right)
}

/// A keyboard from its lowest key to its highest, said in full: `61 keys, C2 to C7`.
fn input_size_name(first: u8, last: u8) -> String {
    let keys = u32::from(u16::from(last) - u16::from(first) + 1);
    say_with(
        "midi-keyboard-size",
        &[
            ("keys", keys.into()),
            ("first", split_name(first).into()),
            ("last", split_name(last).into()),
        ],
    )
}

/// A key from its number (`36`) or its name with an octave (`C2`); `None` for anything else, or
/// for a name outside the 128 keys MIDI has.
fn key_of_name(name: &str) -> Option<u8> {
    if let Ok(key) = name.parse::<u8>() {
        return (key < 128).then_some(key);
    }
    let name = name.trim();
    let split = name.find(|c: char| c.is_ascii_digit() || c == '-')?;
    let (note, octave) = name.split_at(split);
    let step = match note.to_ascii_uppercase().as_str() {
        "C" => 0,
        "C#" | "DB" => 1,
        "D" => 2,
        "D#" | "EB" => 3,
        "E" => 4,
        "F" => 5,
        "F#" | "GB" => 6,
        "G" => 7,
        "G#" | "AB" => 8,
        "A" => 9,
        "A#" | "BB" => 10,
        "B" => 11,
        _ => return None,
    };
    let octave: i16 = octave.parse().ok()?;
    let key = (octave + 1) * 12 + step;
    (0..128).contains(&key).then_some(key as u8)
}

/// The lowest and highest key of an `--input-keys LOW:HIGH` pair, such as `C2:C7` or `36:96`;
/// `None` unless both are keys and the first is below the second.
fn key_range_of(pair: &str) -> Option<(u8, u8)> {
    let (low, high) = pair.split_once(':')?;
    let (low, high) = (key_of_name(low)?, key_of_name(high)?);
    (low < high).then_some((low, high))
}

/// The command line `arguments` (without the program's name), its switches starting from
/// `settings`.
fn parse_args(
    settings: &Settings,
    arguments: impl IntoIterator<Item = std::ffi::OsString>,
) -> Result<Args> {
    let mut args = Args {
        soundfont: std::env::var_os("PM_SOUNDFONT")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from),
        download: true,
        form: Form::default(),
        packages: Vec::new(),
        song_folder: None,
        song: None,
        play: false,
        screenshot: None,
        remote: None,
        search: String::new(),
        at_us: 0,
        mute: Vec::new(),
        solo: Vec::new(),
        every: None,
        lanes: lane_args::LaneArgs::default(),
        timelines: settings.display.part_timelines_under_names,
        translate_instruments: settings.display.translate_instruments,
        drums: settings.display.drums_always,
        by_channel: false,
        practice: Practice {
            metronome: settings.practice.metronome,
            count_in: settings.practice.count_in,
            click_volume: settings.practice.click_volume,
            wait_octaves: settings.practice.wait_octaves(),
            wait_chord: settings.practice.wait_chord(),
            wait_doubles: settings.practice.wait_doubles(),
            ..Practice::default()
        },
        lyrics: settings.display.lyrics,
        lyrics_two_lines: settings.display.lyrics_two_lines,
        chords: settings.display.lyric_chords(),
        roll_chords: settings.display.roll_chords(),
        beat_lines: settings.display.beat_lines,
        hit_line: settings.display.hit_line,
        staff_line: settings.display.staff_line(),
        sheet_size: settings.display.sheet_size(),
        every_grid: settings.display.every_grid,
        grid_speed: settings.display.grid_speed,
        grid_drums: settings.display.grid_drums,
        seek_timeline: settings.display.seek_timeline,
        parts_band: settings.display.parts_band,
        last_chord: settings.display.last_chord,
        played_chord: settings.display.played_chord,
        chord_split: settings.display.chord_split,
        input_keyboard: settings.display.input_keyboard,
        input_first: settings.display.input_first,
        input_last: settings.display.input_last,
        note_timing_ms: settings.display.note_timing_ms,
        note_names: settings.display.note_names,
        repeated_names: settings.display.repeated_names,
        auto_fit: settings.display.auto_fit,
        scheme: settings.display.scheme(),
        soft_colors: settings.display.soft_colors,
        note_strength: settings.display.note_strength,
        dim_sounding: settings.display.dim_sounding,
        bends: settings.display.bends,
        bend_join: settings.display.bend_join,
        chord_note_colors: settings.display.chord_note_colors,
        staff_note_colors: settings.display.staff_note_colors,
        neck_names: settings.display.neck_names,
        staff_names: settings.display.staff_names,
        staff_durations: settings.display.staff_durations,
        chord_bass: settings.display.chord_bass,
        chord_name_colors: settings.display.chord_name_colors,
        chord_part: None,
        api_port: None,
        api: None,
        locale: None,
        #[cfg(feature = "midi")]
        midi_out: None,
        #[cfg(feature = "midi")]
        midi_in: None,
        #[cfg(feature = "midi")]
        midi_thru: false,
        #[cfg(feature = "midi")]
        midi_thin: false,
        #[cfg(feature = "midi")]
        wait: false,
        #[cfg(feature = "midi")]
        midi_level: pm_midi::Level::new(settings.midi.level),
        #[cfg(feature = "midi")]
        midi_in_channels: None,
        #[cfg(feature = "midi")]
        held: (0, 0),
        #[cfg(feature = "midi")]
        awaited: (0, 0),
        #[cfg(feature = "midi")]
        port_list: None,
        language_list: false,
        api_card: false,
        remote_form: false,
        library_list: false,
        panel: None,
        sheet: None,
        menu: false,
        parts_slim: None,
        lanes_slim: None,
        table: false,
        song_language: None,
        song_language_list: false,
        song_folder_list: false,
        keys_page: None,
        color_guide: false,
        licenses: false,
    };
    let mut it = arguments.into_iter();
    while let Some(arg) = it.next() {
        if let Some(option) = arg.to_str()
            && (args.form.option(option, || it.next())?
                || args.practice.option(option, || it.next())?)
        {
            continue;
        }
        match arg.to_str() {
            Some("--soundfont") => {
                args.soundfont = Some(it.next().context("--soundfont needs a path")?.into());
            }
            Some("--packages") => {
                args.packages
                    .push(it.next().context("--packages needs a folder")?.into());
            }
            Some("--song-folder") => {
                args.song_folder = Some(it.next().context("--song-folder needs a folder")?.into());
            }
            Some("--play") => args.play = true,
            Some("--table") => args.table = true,
            Some("--song-language") => {
                args.song_language = Some(
                    it.next()
                        .and_then(|s| s.into_string().ok())
                        .context("--song-language needs a language, such as pt")?,
                );
            }
            Some("--song-language-list") => args.song_language_list = true,
            Some("--song-folder-list") => args.song_folder_list = true,
            Some("--screenshot") => {
                args.screenshot = Some(it.next().context("--screenshot needs a path")?.into());
            }
            Some("--search") => {
                args.search = it
                    .next()
                    .context("--search needs text")?
                    .to_string_lossy()
                    .into_owned();
            }
            Some("--at") => {
                let seconds: f64 = it
                    .next()
                    .and_then(|s| s.to_str()?.parse().ok())
                    .context("--at needs a number of seconds")?;
                args.at_us = (seconds.max(0.0) * 1_000_000.0) as u64;
            }
            Some("--part") => args.lanes.played = part_numbers("--part", it.next())?,
            Some("--mute") => args.mute = part_numbers("--mute", it.next())?,
            Some("--solo") => args.solo = part_numbers("--solo", it.next())?,
            Some("--every") => {
                args.every = Some(match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--every needs on or off"),
                });
            }
            Some(option) if lane_args::OPTIONS.contains(&option) => {
                let value = it.next();
                let value = value.as_ref().map(|v| v.to_string_lossy());
                args.lanes.take(option, value.as_deref())?;
            }
            Some("--timelines") => args.timelines = true,
            Some("--no-timelines") => args.timelines = false,
            Some("--drums") => args.drums = true,
            Some("--by-channel") => args.by_channel = true,
            Some("--remote") => {
                let typed = it.next().and_then(|s| s.into_string().ok());
                let (host, port) = typed
                    .as_deref()
                    .and_then(pm_machine_core::remote::connect::parse_address)
                    .context("--remote needs an address, such as 192.168.1.5:7370")?;
                let target = args.remote.get_or_insert_default();
                (target.host, target.port) = (host, port);
            }
            Some("--remote-code") => {
                let code = it.next().and_then(|s| s.into_string().ok());
                let code = code.filter(|c| pm_api::auth::is_password(c));
                args.remote.get_or_insert_default().code = code.context(
                    "--remote-code needs the six digits, or the password chosen on the page",
                )?;
            }
            Some("--no-api") => args.api = Some(Listening::Off),
            Some("--api") => args.api = Some(Listening::ThisDevice),
            Some("--api-network") => args.api = Some(Listening::HomeNetwork),
            Some("--language-list") => args.language_list = true,
            Some("--api-card") => args.api_card = true,
            Some("--remote-form") => args.remote_form = true,
            Some("--library-list") => args.library_list = true,
            Some("--menu") => args.menu = true,
            Some("--panel") => {
                args.panel = match it.next().and_then(|s| s.into_string().ok()).as_deref() {
                    Some("none") => None,
                    Some("parts") => Some(PanelId::Parts),
                    Some("lanes") => Some(PanelId::Lanes),
                    Some("slim-lanes") => {
                        args.lanes_slim = Some(true);
                        Some(PanelId::Lanes)
                    }
                    Some("slim") => {
                        args.parts_slim = Some(true);
                        Some(PanelId::Parts)
                    }
                    Some("practice") => Some(PanelId::Practice),
                    Some("view") => Some(PanelId::View),
                    Some("settings") => Some(PanelId::Settings),
                    // A compact screen's sheets, by its menu's names.
                    Some(name) if sheet_named(name).is_some() => {
                        args.sheet = sheet_named(name);
                        args.sheet.map(sheet_panel)
                    }
                    _ => {
                        bail!(
                            "--panel needs parts, slim, lanes, slim-lanes, practice, view, \
                             settings, speed, transpose, metronome, sound, language, updates, about or \
                             none"
                        )
                    }
                };
            }
            Some("--locale") => {
                let tag = it.next().and_then(|s| s.into_string().ok());
                let tag = tag.filter(|t| sm_locale::Locale::best_match(t).is_some());
                args.locale = Some(tag.context("--locale needs en or pt-BR")?);
            }
            Some("--no-download") => args.download = false,
            Some("--api-port") => {
                let port: u16 = it
                    .next()
                    .and_then(|s| s.to_str()?.parse().ok())
                    .context("--api-port needs a port number")?;
                args.api_port = Some(port);
                // A port asks for the API, on this device unless the network is asked for.
                args.api.get_or_insert(Listening::ThisDevice);
            }
            Some("--colors" | "--colours") => {
                args.scheme = it
                    .next()
                    .as_ref()
                    .and_then(|s| s.to_str())
                    .and_then(Scheme::from_name)
                    .context("--colors needs pitch, part or octave")?;
            }
            Some("--soft-colors" | "--soft-colours") => {
                args.soft_colors = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--soft-colors needs on or off"),
                };
            }
            Some("--note-strength") => {
                args.note_strength = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--note-strength needs on or off"),
                };
            }
            Some("--dim-sounding") => {
                args.dim_sounding = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--dim-sounding needs on or off"),
                };
            }
            Some("--bends") => {
                args.bends = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--bends needs on or off"),
                };
            }
            Some("--bend-join") => {
                args.bend_join = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--bend-join needs on or off"),
                };
            }
            Some("--chord-note-colors") => {
                args.chord_note_colors = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--chord-note-colors needs on or off"),
                };
            }
            Some("--staff-note-colors") => {
                args.staff_note_colors = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--staff-note-colors needs on or off"),
                };
            }
            Some("--neck-names") => {
                args.neck_names = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--neck-names needs on or off"),
                };
            }
            Some("--staff-names") => {
                args.staff_names = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--staff-names needs on or off"),
                };
            }
            Some("--staff-durations") => {
                args.staff_durations = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--staff-durations needs on or off"),
                };
            }
            Some("--chord-bass") => {
                args.chord_bass = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--chord-bass needs on or off"),
                };
            }
            Some("--instrument-names") => {
                args.translate_instruments = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("translated") => true,
                    Some("original") => false,
                    _ => bail!("--instrument-names needs translated or original"),
                };
            }
            Some("--lyrics") => {
                args.lyrics = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--lyrics needs on or off"),
                };
            }
            Some("--lyrics-lines") => {
                args.lyrics_two_lines = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("1") => false,
                    Some("2") => true,
                    _ => bail!("--lyrics-lines needs 1 or 2"),
                };
            }
            Some("--roll-chords") => {
                args.roll_chords = it
                    .next()
                    .as_ref()
                    .and_then(|s| s.to_str())
                    .and_then(RollChords::from_name)
                    .context("--roll-chords needs off, chart, part, detected or struck")?;
            }
            Some("--hit-line") => {
                args.hit_line = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--hit-line needs on or off"),
                };
            }
            Some("--staff-line") => {
                args.staff_line = it
                    .next()
                    .as_ref()
                    .and_then(|s| s.to_str())
                    .and_then(StaffLine::from_name)
                    .context("--staff-line needs 25, 33 or 50")?;
            }
            Some("--sheet-size") => {
                args.sheet_size = it
                    .next()
                    .as_ref()
                    .and_then(|s| s.to_str())
                    .and_then(SheetSize::from_name)
                    .context("--sheet-size needs small, medium or large")?;
            }
            Some("--every-grid") => {
                args.every_grid = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--every-grid needs on or off"),
                };
            }
            Some("--grid-speed") => {
                args.grid_speed = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--grid-speed needs on or off"),
                };
            }
            Some("--grid-drums") => {
                args.grid_drums = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--grid-drums needs on or off"),
                };
            }
            Some("--parts-band") => {
                args.parts_band = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--parts-band needs on or off"),
                };
            }
            Some("--seek-timeline") => {
                args.seek_timeline = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--seek-timeline needs on or off"),
                };
            }
            Some("--beat-lines") => {
                args.beat_lines = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--beat-lines needs on or off"),
                };
            }
            Some("--last-chord") => {
                args.last_chord = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--last-chord needs on or off"),
                };
            }
            Some("--played-chord") => {
                args.played_chord = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--played-chord needs on or off"),
                };
            }
            Some("--chord-split") => {
                let key = it
                    .next()
                    .as_ref()
                    .and_then(|s| s.to_str())
                    .and_then(|s| s.parse::<u8>().ok())
                    .filter(|k| settings::CHORD_SPLIT_RANGE.contains(k));
                let (first, last) = settings::CHORD_SPLIT_RANGE.into_inner();
                args.chord_split = key
                    .with_context(|| format!("--chord-split needs a key from {first} to {last}"))?;
            }
            Some("--input-keyboard") => {
                args.input_keyboard = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--input-keyboard needs on or off"),
                };
            }
            Some("--input-keys") => {
                let keys = it
                    .next()
                    .as_ref()
                    .and_then(|s| s.to_str())
                    .and_then(key_range_of)
                    .context(
                        "--input-keys needs the lowest and highest key, such as C2:C7 or 36:96",
                    )?;
                (args.input_first, args.input_last) = keys;
            }
            Some("--chords") => {
                args.chords = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => LyricChords::Chart,
                    Some(name) if LyricChords::from_name(name).is_some() => {
                        LyricChords::from_name(name).unwrap_or_default()
                    }
                    _ => bail!("--chords needs off, chart (or on) or part"),
                };
            }
            Some("--chord-name-colors") => {
                args.chord_name_colors = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--chord-name-colors needs on or off"),
                };
            }
            Some("--chord-part") => {
                let part = it
                    .next()
                    .and_then(|s| s.to_str()?.trim().parse::<usize>().ok())
                    .filter(|&n| n >= 1)
                    .context("--chord-part needs a part's number, from 1")?;
                args.chord_part = Some(part - 1);
            }
            Some("--note-names") => {
                args.note_names = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--note-names needs on or off"),
                };
            }
            Some("--repeated-names") => {
                args.repeated_names = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--repeated-names needs on or off"),
                };
            }
            Some("--auto-fit") => {
                args.auto_fit = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--auto-fit needs on or off"),
                };
            }
            Some("--note-timing") => {
                let (first, last) = settings::NOTE_TIMING_RANGE.into_inner();
                args.note_timing_ms = it
                    .next()
                    .and_then(|s| s.to_str()?.trim_end_matches("ms").parse().ok())
                    .filter(|ms| settings::NOTE_TIMING_RANGE.contains(ms))
                    .with_context(|| {
                        format!("--note-timing needs milliseconds from {first} to {last}")
                    })?;
            }
            #[cfg(feature = "midi")]
            Some("--midi-out") => args.midi_out = Some(port_arg("--midi-out", it.next())?),
            #[cfg(feature = "midi")]
            Some("--midi-in") => args.midi_in = Some(port_arg("--midi-in", it.next())?),
            #[cfg(feature = "midi")]
            Some("--midi-thru") => args.midi_thru = true,
            #[cfg(feature = "midi")]
            Some("--midi-thin") => args.midi_thin = true,
            #[cfg(feature = "midi")]
            Some("--wait") => args.wait = true,
            #[cfg(feature = "midi")]
            Some("--midi-level") => {
                let percent: u16 = it
                    .next()
                    .and_then(|s| s.to_str()?.trim_end_matches('%').parse().ok())
                    .filter(|p| (pm_midi::LEVEL_MIN..=pm_midi::LEVEL_FULL).contains(p))
                    .with_context(|| {
                        format!(
                            "--midi-level needs a percent from {} to {}",
                            pm_midi::LEVEL_MIN,
                            pm_midi::LEVEL_FULL
                        )
                    })?;
                args.midi_level = pm_midi::Level::new(percent);
            }
            #[cfg(feature = "midi")]
            Some("--midi-in-channels") => {
                let list = it
                    .next()
                    .context("--midi-in-channels needs channels, such as 1-4 or 1,4,10")?;
                let list = list.to_string_lossy();
                let channels = pm_midi::parse_channels(&list)
                    .map_err(|e| anyhow::anyhow!("--midi-in-channels: {e}"))?;
                args.midi_in_channels = Some(channels);
            }
            #[cfg(feature = "midi")]
            Some("--held") => args.held.0 = held_keys("--held", it.next())?,
            #[cfg(feature = "midi")]
            Some("--held-drums") => args.held.1 = held_keys("--held-drums", it.next())?,
            #[cfg(feature = "midi")]
            Some("--awaited") => args.awaited.0 = held_keys("--awaited", it.next())?,
            #[cfg(feature = "midi")]
            Some("--struck") => args.awaited.1 = held_keys("--struck", it.next())?,
            #[cfg(feature = "midi")]
            Some("--port-list") => {
                args.port_list = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("out") => Some(pm_midi::Direction::Out),
                    Some("in") => Some(pm_midi::Direction::In),
                    _ => bail!("--port-list needs out or in"),
                };
            }
            Some("--color-guide") => args.color_guide = true,
            Some("--licenses") => args.licenses = true,
            Some("--keys") => {
                let page = it.next().and_then(|s| s.to_str()?.parse::<usize>().ok());
                match page {
                    Some(page @ 1..) => args.keys_page = Some(page - 1),
                    _ => bail!("--keys needs a page number, from 1"),
                }
            }
            // Done at once, like --help: nothing else on the line matters, and no window opens.
            Some("--register") => {
                register::register()?;
                std::process::exit(0);
            }
            Some("--unregister") => {
                register::unregister()?;
                std::process::exit(0);
            }
            Some("-h" | "--help") => {
                println!(
                    "{USAGE}{MIDI_USAGE}
       window, for a run or a screenshot: {}",
                    pm_machine_core::form::USAGE
                );
                std::process::exit(0);
            }
            Some(s) if s.starts_with("--") => bail!("unknown option {s}"),
            _ if args.song.is_none() => args.song = Some(arg.into()),
            _ => bail!("only one song can be given"),
        }
    }
    Ok(args)
}

/// A song ready to play: its notes, its parts, its lanes, and each part's own switches.
struct Loaded {
    song: Arc<Song>,
    parts: Arc<Parts>,
    /// What it was prepared from, when it has curated parts to switch from and back to.
    curation: Option<Curation>,
    /// The lanes, by letter, and the lane each part is on: a part on none is not drawn. A song
    /// opens with no lane, on All parts. After any change, [`Loaded::lanes_changed`].
    lanes: Lanes,
    /// Whether All parts is shown instead of the lanes: the lanes keep what they are, and can be
    /// changed while it is on. Making lanes never turns it off.
    play_all: bool,
    /// The part family All parts shows alone, cycled by F or a tap on its notes on a compact
    /// screen ([`Loaded::next_family`]); `None` shows every part. The whole song is heard either
    /// way, and the lanes are not touched.
    family: Option<pm_display::PartKind>,
    /// Which parts belong to [`Self::family`], by part number: All parts' one lane while a family
    /// is shown.
    family_played: Vec<bool>,
    /// Every part's lane while a family is shown: the one, the first.
    family_lane: Vec<u8>,
    /// Each part's own Mute (the Parts panel's), by part number; a lane's I play silences its
    /// parts too. After a change, [`Loaded::lanes_changed`].
    muted: Vec<bool>,
    /// Each part's own Solo, by part number; a soloed lane solos its parts too. After a change,
    /// [`Loaded::lanes_changed`].
    solo: Vec<bool>,
    /// The player's color override for each part, by part number; `None` uses the part's automatic
    /// kind shade.
    part_color: Vec<Option<pm_display::color::Rgb>>,
    /// The part the parts list's cursor is on, once it has been moved.
    cursor: Option<usize>,
    /// The part with the most melodic notes, or the first: in focus mode, the part in focus until
    /// the cursor moves.
    busiest: usize,
    /// Whether each part plays the sung line, by part number: see [`singing_parts`].
    sings: Vec<bool>,
    /// Whether each drum track is muted, in [`DrumTrack::ALL`]'s order, in every part.
    drum_muted: [bool; DrumTrack::ALL.len()],
    /// Whether each drum track is soloed: while any is, the other tracks are silent.
    drum_solo: [bool; DrumTrack::ALL.len()],
    /// The song's id, the hash of its file's bytes, which its views are kept by; `None` when the
    /// bytes are not known.
    hash: Option<Arc<str>>,
    /// The part the player chose as the song's chord part, whose chords the lanes and the lyrics
    /// can show; `None` leaves it to [`Screen::chord_part`], the part that names chords longest.
    chord_part: Option<usize>,
    /// What the screen and the audio read of the lanes and the switches, kept by
    /// [`Loaded::lanes_changed`].
    derived: Derived,
    /// The parts band over the Stage: each part's range of keys, and where its rows were drawn.
    band: PartsBand,
}

/// The lanes and the parts' switches as the screen and the audio read them: copies
/// [`Shown`] borrows, made again by [`Loaded::lanes_changed`] after every change.
#[derive(Debug, Clone, Default)]
struct Derived {
    /// Whether each part is on a lane, by part number.
    played: Vec<bool>,
    /// Each part's lane as the screen numbers lanes, its letter's place from 0.
    lane: Vec<u8>,
    /// Whether each part is silent: its own Mute, or on a lane the player plays.
    muted: Vec<bool>,
    /// Whether each part is soloed: its own Solo, or on a soloed lane.
    solo: Vec<bool>,
    /// Each letter's lane, as the screen's per-lane lists take them.
    by_letter: ByLetter,
    /// Whether each letter's lane exists, by letter from A.
    on: [bool; Letter::COUNT],
    /// The place of the lane of lyrics, when there is one.
    lyrics_lane: Option<u8>,
}

impl Derived {
    /// What `lanes` make of `parts`, with each part's own Mute and Solo, `muted` and `solo`.
    fn of(lanes: &Lanes, parts: &Parts, muted: &[bool], solo: &[bool]) -> Self {
        let kinds: Vec<pm_display::PartKind> = parts
            .parts
            .iter()
            .map(|part| pm_display::PartKind::of_program(part.program))
            .collect();
        Self {
            played: lanes.played(),
            lane: lanes.lane_numbers(),
            muted: lanes.muted(muted),
            solo: lanes.soloed(solo),
            by_letter: lanes.by_letter(&kinds),
            on: Letter::ALL.map(|letter| lanes.lane(letter).is_some()),
            lyrics_lane: lanes.lyrics_lane().map(|letter| letter.index() as u8),
        }
    }
}

impl From<Prepared> for Loaded {
    /// A song prepared, as it opens: no lane, on All parts.
    fn from(prepared: Prepared) -> Self {
        let mut loaded = Self::new(prepared.song, prepared.parts);
        loaded.curation = prepared.curation;
        loaded.hash = prepared.hash;
        loaded
    }
}

impl Loaded {
    fn new(song: Song, parts: Parts) -> Self {
        let count = parts.parts.len();
        let busiest = busiest_part(&song, &parts);
        let sings = singing_parts(&song, &parts);
        let drums: Vec<bool> = parts
            .parts
            .iter()
            .map(|p| pm_display::PartKind::of_program(p.program) == pm_display::PartKind::Drums)
            .collect();
        let band = PartsBand::for_song(&song, &parts.note_part, &drums);
        let mut loaded = Self {
            song: Arc::new(song),
            parts: Arc::new(parts),
            curation: None,
            // A song opens with no lane and every part falling, on All parts: the whole song
            // first, then the lanes the player makes.
            lanes: Lanes::new(count),
            play_all: false,
            family: None,
            family_played: vec![false; count],
            family_lane: vec![0; count],
            muted: vec![false; count],
            solo: vec![false; count],
            part_color: vec![None; count],
            cursor: None,
            busiest,
            sings,
            drum_muted: [false; DrumTrack::ALL.len()],
            drum_solo: [false; DrumTrack::ALL.len()],
            hash: None,
            chord_part: None,
            derived: Derived::default(),
            band,
        };
        loaded.lanes_changed();
        loaded
    }

    /// Every part back as the song opened: no lane, the Stage shown, none muted or soloed, and
    /// every drum track sounding. The cursor and the scroll stay.
    fn reset(&mut self) {
        self.set_every(false);
        self.family = None;
        self.family_played.fill(false);
        self.lanes.reset();
        for switches in [&mut self.muted, &mut self.solo] {
            switches.fill(false);
        }
        self.part_color.fill(None);
        self.drum_muted = [false; DrumTrack::ALL.len()];
        self.drum_solo = [false; DrumTrack::ALL.len()];
        self.chord_part = None;
        self.lanes_changed();
    }

    /// Makes again what the screen and the audio read: after any change of the lanes or of a
    /// part's own Mute or Solo.
    fn lanes_changed(&mut self) {
        self.derived = Derived::of(&self.lanes, &self.parts, &self.muted, &self.solo);
    }

    /// What lane `letter` is called while the player has not named it, in the app's language: the
    /// name of its one part, as the Parts panel shows it ("Electric Bass (pick)"); with more, its
    /// parts' families, one or two joined by "+" ("Keys+Bass"). Empty for a lane with no part, or
    /// with parts of more than [`LANE_FAMILIES_NAMED`] families.
    fn lane_default_name(&self, letter: Letter) -> String {
        if let [part] = self.lanes.parts_on(letter)[..]
            && let Some(name) = self.parts.parts.get(part).map(|p| p.name.trim())
            && !name.is_empty()
        {
            return words::instrument_name(name);
        }
        let families = &self.derived.by_letter.families[letter.index()];
        if families.len() > LANE_FAMILIES_NAMED {
            return String::new();
        }
        families
            .iter()
            .map(|&kind| family_word(kind))
            .collect::<Vec<_>>()
            .join("+")
    }

    /// What lane `letter` is called: the name the player gave it, else
    /// [its default name](Loaded::lane_default_name): its one part's, else its parts' families;
    /// empty for neither.
    fn lane_called(&self, letter: Letter) -> String {
        let name = &self.derived.by_letter.names[letter.index()];
        if name.is_empty() {
            self.lane_default_name(letter)
        } else {
            name.clone()
        }
    }

    /// Whether the song's chord marks read as a chart, for a lane of chords to show.
    fn has_chart(&self) -> bool {
        pm_song::read_chart(&self.song.chord_marks).is_some()
    }

    /// Whether the song has lyrics, for a lane of lyrics to show.
    fn has_lyrics(&self) -> bool {
        !self.song.lyrics.is_empty()
    }

    /// Sets the lanes and the parts' own switches the command line gives (`--part`, `--lane`…,
    /// `--mute`, `--solo`), saying why when the lanes asked for cannot be made. All parts is
    /// left as it is.
    fn switch_from(&mut self, args: &Args) -> Result<(), String> {
        let (has_chart, has_lyrics) = (self.has_chart(), self.has_lyrics());
        let result = lane_args::apply(&args.lanes, &mut self.lanes, has_chart, has_lyrics);
        for (switches, given) in [(&mut self.muted, &args.mute), (&mut self.solo, &args.solo)] {
            for &part in given {
                if let Some(slot) = switches.get_mut(part) {
                    *slot = true;
                }
            }
        }
        self.lanes_changed();
        result
    }

    /// Where a new lane of chords takes them from: the chart when the song has one, else chords
    /// detected from every part.
    fn chords_from(&self) -> ChordsFrom {
        if self.has_chart() {
            ChordsFrom::Chart
        } else {
            ChordsFrom::Detected
        }
    }

    /// The part in focus in focus mode: the cursor's, or before it has moved the busiest.
    fn focus(&self) -> usize {
        self.cursor.unwrap_or(self.busiest)
    }

    /// Whether All parts is shown.
    fn every(&self) -> bool {
        self.play_all
    }

    /// Turns All parts on or off.
    fn set_every(&mut self, every: bool) {
        self.play_all = every;
    }

    /// The part families the song has, in the order its parts first show them.
    fn families(&self) -> Vec<pm_display::PartKind> {
        let mut families = Vec::new();
        for part in &self.parts.parts {
            let kind = pm_display::PartKind::of_program(part.program);
            if !families.contains(&kind) {
                families.push(kind);
            }
        }
        families
    }

    /// Shows the next part family alone on All parts: every part, then each family in turn, and
    /// every part again. The family now shown, or `None` when the song has fewer than two
    /// families to switch between.
    fn next_family(&mut self) -> Option<Option<pm_display::PartKind>> {
        let families = self.families();
        if families.len() <= 1 {
            return None;
        }
        let next = match self.family {
            None => Some(families[0]),
            Some(current) => families
                .iter()
                .position(|&kind| kind == current)
                .and_then(|i| families.get(i + 1).copied()),
        };
        self.family = next;
        for (played, part) in self.family_played.iter_mut().zip(&self.parts.parts) {
            *played = Some(pm_display::PartKind::of_program(part.program)) == next;
        }
        Some(next)
    }

    /// The part family All parts shows alone now: none while the Stage is shown.
    fn family_shown(&self) -> Option<pm_display::PartKind> {
        self.family.filter(|_| self.play_all)
    }

    /// The lanes standing on the Stage, shown, in letter order: what Arrange arranges.
    fn shown_letters(&self) -> Vec<Letter> {
        Letter::ALL
            .into_iter()
            .filter(|&letter| self.lanes.shown(letter))
            .collect()
    }

    /// Which lanes are shown, by letter: read by the layout while it is changed.
    fn shown_mask(&self) -> [bool; Letter::COUNT] {
        Letter::ALL.map(|letter| self.lanes.shown(letter))
    }

    /// Which way divider `id` splits, on a stage `area` as the screen laid the boxes out.
    fn divider_split(&self, area: FRect, id: usize) -> Option<Split> {
        let shown = self.shown_mask();
        self.lanes
            .layout()
            .dividers(area, |l| shown[l.index()], Screen::BOX_GAP)
            .into_iter()
            .find(|d| d.id == id)
            .map(|d| d.split)
    }

    /// The divider whose room between two boxes is within `slop` of `at`, the nearest, on a stage
    /// `area` as the screen laid the boxes out ([`Screen::layout_area`]).
    fn divider_at(&self, area: FRect, at: (f32, f32), slop: f32) -> Option<usize> {
        let shown = self.shown_mask();
        let (x, y) = at;
        let off = |at: f32, start: f32, length: f32| (start - at).max(at - start - length).max(0.0);
        self.lanes
            .layout()
            .dividers(area, |l| shown[l.index()], Screen::BOX_GAP)
            .into_iter()
            .filter_map(|d| {
                let g = d.gap;
                let (across, along) = match d.split {
                    Split::Across => (off(x, g.x, g.w), off(y, g.y, g.h)),
                    Split::Down => (off(y, g.y, g.h), off(x, g.x, g.w)),
                };
                (across <= slop && along == 0.0).then_some((d.id, across))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id)
    }

    /// Moves the divider `id` to the pointer at `at`, on a stage `area` ([`Layout::drag`]).
    fn drag_divider(&mut self, id: usize, at: (f32, f32), area: FRect) {
        let shown = self.shown_mask();
        self.lanes
            .layout_mut()
            .drag(id, at, area, |l| shown[l.index()], Screen::BOX_GAP);
    }

    /// Where lane `dragged` would land dropped at `at`, on a stage `area`: another lane's box and
    /// where on it ([`Layout::drop_at`]); never its own box.
    fn drop_target(
        &self,
        dragged: Letter,
        area: FRect,
        at: (f32, f32),
    ) -> Option<(Letter, LaneDrop)> {
        let shown = self.shown_mask();
        self.lanes
            .layout()
            .drop_at(area, |l| shown[l.index()], Screen::BOX_GAP, at)
            .filter(|&(onto, _)| onto != dragged)
    }

    /// Lane `dragged` dropped on `onto`'s box: on an edge it docks there, on the middle the two
    /// swap.
    fn drop_lane(&mut self, dragged: Letter, (onto, drop): (Letter, LaneDrop)) {
        let layout = self.lanes.layout_mut();
        match drop {
            LaneDrop::Edge(edge) => layout.dock(dragged, onto, edge),
            LaneDrop::Middle => layout.swap(dragged, onto),
        }
    }

    /// The shapes Arrange's *Shapes* offers for the lanes shown ([`Layout::shapes`]), and which
    /// of them they stand in now, whatever its ratios.
    fn shapes(&self) -> (Vec<Layout>, Option<usize>) {
        let letters = self.shown_letters();
        let shapes = Layout::shapes(&letters);
        let mut now = self.lanes.layout().clone();
        for letter in now.letters() {
            if !letters.contains(&letter) {
                now.remove(letter);
            }
        }
        let current = shapes.iter().position(|shape| shape.same_shape(&now));
        (shapes, current)
    }

    /// Stands the lanes in `shape`, on a stage `size`: a hidden lane, not in it, gets its box
    /// back as a new lane does ([`Lanes::sync_layout`]).
    fn set_shape(&mut self, shape: Layout, size: (f32, f32)) {
        self.lanes.set_layout(shape);
        self.lanes.sync_layout(size);
    }

    /// Solos or unsolos, on their own, every part in the same instrument family as `part`: if all
    /// parts in that family are soloed, unsolos them all; otherwise solos them all. Parts in other
    /// families are left alone. A right-click on a part's Solo.
    fn toggle_solo_family(&mut self, part: usize) {
        Self::toggle_family(&self.parts, &mut self.solo, part);
        self.lanes_changed();
    }

    /// Mutes or unmutes every part in the same instrument family as `part`, as
    /// [`Self::toggle_solo_family`] does Solo. A right-click on a part's Mute.
    fn toggle_muted_family(&mut self, part: usize) {
        Self::toggle_family(&self.parts, &mut self.muted, part);
        self.lanes_changed();
    }

    /// Switches `flags` of every part in `part`'s instrument family: off if all are on, otherwise
    /// on.
    fn toggle_family(parts: &Parts, flags: &mut [bool], part: usize) {
        let kind = |p: &pm_song::Part| pm_display::PartKind::of_program(p.program);
        let Some(family) = parts.parts.get(part).map(kind) else {
            return;
        };
        let members = || {
            parts
                .parts
                .iter()
                .enumerate()
                .filter(move |(_, p)| kind(p) == family)
                .map(|(i, _)| i)
        };
        let on = !members().all(|i| flags.get(i).copied().unwrap_or(false));
        for i in members() {
            if let Some(slot) = flags.get_mut(i) {
                *slot = on;
            }
        }
    }

    /// Puts the cursor on `part`, and nothing more: a click on a part's name.
    fn pick(&mut self, part: usize) {
        if part < self.parts.parts.len() {
            self.cursor = Some(part);
        }
    }

    /// A loose file, with one automatic part per channel.
    fn loose(song: Song) -> Self {
        Self::from(Prepared::loose(song))
    }

    /// A song with curated parts, prepared from `midi` and `entry` with its notes grouped as
    /// `grouping` says; it can be prepared again grouped the other way.
    fn curated(
        midi: Arc<[u8]>,
        entry: Arc<SongEntry>,
        grouping: Grouping,
    ) -> Result<Self, pm_pkg::PackageError> {
        Prepared::curated(midi, entry, grouping).map(Self::from)
    }

    /// How its notes are grouped, when it has curated parts to switch between; `None` for a loose
    /// file.
    fn grouping(&self) -> Option<Grouping> {
        self.curation.as_ref().map(|c| c.grouping)
    }

    fn shown<'a>(
        &'a self,
        practice: &Practice,
        lyrics: Option<LyricsView<'a>>,
        (
            scheme,
            soft_colors,
            note_strength,
            dim_sounding,
            (bends, bend_join),
            chord_note_colors,
            staff_note_colors,
            chord_bass,
        ): (Scheme, bool, bool, bool, (bool, bool), bool, bool, bool),
        (held, held_drums): (u128, u128),
        (drums_always, family_grid): (bool, bool),
        (note_names, repeated_names, neck_names, (staff_names, staff_durations), auto_fit): (
            bool,
            bool,
            bool,
            (bool, bool),
            bool,
        ),
    ) -> Shown<'a> {
        let lanes = &self.derived.by_letter;
        let shown = Shown {
            spotlight: None,
            lyric_chords: None,
            // The screen stands the lettered lanes in their boxes; All parts keeps its own grid.
            layout: Some(self.lanes.layout()),
            arrange: None,
            lyrics,
            lyrics_lane: self.derived.lyrics_lane,
            scheme,
            soft_colors,
            note_strength,
            dim_sounding,
            bends,
            bend_join,
            chord_note_colors,
            staff_note_colors,
            chord_bass,
            roll_chords: RollChords::Off,
            beat_lines: false,
            hit_line: false,
            staff_line: StaffLine::default(),
            every_grid: false,
            grid_only: None,
            grid_speed: false,
            grid_drums: false,
            grid: LaneGrid::default(),
            of_row: None,
            last_chord: false,
            chord_part: self.chord_part,
            chord_name_colors: false,
            played_chords: None,
            input_keys: None,
            song: &self.song,
            parts: &self.parts,
            played: if self.play_all {
                &[]
            } else {
                &self.derived.played
            },
            lane: &self.derived.lane,
            lanes: Letter::COUNT as u8,
            lane_hidden: &lanes.hidden,
            lane_types: &lanes.types,
            lane_bass: &lanes.bass,
            lane_instruments: &lanes.instruments,
            lane_clefs: &lanes.clefs,
            lane_capos: &lanes.capos,
            lane_drums: &lanes.drums,
            lane_simplify: &lanes.simplify,
            lane_own: &[],
            lanes_on: Some(&self.derived.on),
            every: self.play_all,
            note_names,
            repeated_names,
            neck_names,
            staff_names,
            staff_durations,
            muted: &self.derived.muted,
            solo: &self.derived.solo,
            loop_marks: [practice.loop_a, practice.loop_b],
            transpose: practice.transpose,
            held,
            held_drums,
            // The app's own frame says which keys are awaited ([`App::awaited`]).
            awaited: Awaited::default(),
            drums_always,
            auto_fit,
            muted_tracks: DrumTrack::ALL.map(|track| !self.drum_audible(track)),
            solo_tracks: self.drum_solo,
        };
        // A family alone on All parts: the grid of its parts where `family_grid` says it has
        // one, else one lane of its parts, as the Stage draws a lane, with the drum pads under it
        // unless the family is the drums.
        match self.family_shown() {
            Some(_) if family_grid => Shown {
                grid_only: Some(&self.family_played),
                ..shown
            },
            Some(kind) => Shown {
                layout: None,
                played: &self.family_played,
                lane: &self.family_lane,
                lanes: 1,
                lane_hidden: &[false],
                lane_types: &[LaneType::Notes],
                lane_bass: &[pm_display::LaneBass::Auto],
                lane_instruments: &[pm_display::LaneInstrument::Keys],
                lane_clefs: &[pm_display::LaneClef::Auto],
                lane_capos: &[],
                lane_drums: &[pm_display::LaneDrums::Drums],
                lane_simplify: &[],
                lanes_on: None,
                every: false,
                drums_always: kind != pm_display::PartKind::Drums && drums_always,
                ..shown
            },
            None => shown,
        }
    }

    /// Each part's automatic color in [`Scheme::Part`], from its kind of instrument.
    fn default_part_colors(&self) -> Vec<pm_display::color::Rgb> {
        pm_display::color::part_colors(
            self.parts
                .parts
                .iter()
                .map(|part| pm_display::PartKind::of_program(part.program)),
        )
    }

    /// Each part's effective color in [`Scheme::Part`]: the player's override when set, else its
    /// automatic kind shade.
    fn part_colors(&self) -> Vec<pm_display::color::Rgb> {
        let mut colors = self.default_part_colors();
        for (slot, custom) in colors.iter_mut().zip(&self.part_color) {
            if let Some(rgb) = custom {
                *slot = *rgb;
            }
        }
        colors
    }

    /// Sets `part`'s color override (`None` returns to its automatic kind shade). Picking the
    /// part's own automatic shade clears the override rather than keeping a redundant one.
    fn set_part_color(&mut self, part: usize, color: Option<pm_display::color::Rgb>) {
        let default = self.default_part_colors().get(part).copied();
        if let Some(slot) = self.part_color.get_mut(part) {
            *slot = color.filter(|&rgb| Some(rgb) != default);
        }
    }

    /// The parts list at `now_us`: each part's lane and own switches, its part color softened
    /// with `soft` (shown in the panels and on its kind picture whatever color scheme is in use),
    /// and whether a note of it sounds.
    fn part_lines(&self, now_us: u64, soft: bool) -> Vec<PartLine> {
        let sounding = self.sounding(now_us);
        let colors = self.part_colors();
        self.parts
            .parts
            .iter()
            .enumerate()
            .map(|(i, part)| {
                let color = pm_display::color::soften(colors[i], soft);
                PartLine {
                    name: words::instrument_name(&part.name),
                    key: char::from_digit(i as u32 + 1, 10).filter(|_| i < 9),
                    played: self.derived.played[i],
                    muted: self.muted[i],
                    solo: self.solo[i],
                    lane: self.derived.lane[i],
                    // The screen says which parts miss their lane: see `App::parts_lines`.
                    off_lane: false,
                    color: Some(color),
                    icon_color: color,
                    sounding: Some(sounding[i]),
                    sings: self.sings[i],
                    chords: false,
                    kind: pm_display::PartKind::of_program(part.program),
                }
            })
            .collect()
    }

    /// Whether a note of each part sounds at `now_us`, by part number. A note shorter than a drum
    /// pad's flash counts for that long, so a short hit still blinks.
    fn sounding(&self, now_us: u64) -> Vec<bool> {
        let mut sounding = vec![false; self.parts.parts.len()];
        let from = now_us.saturating_sub(DrumTracks::FLASH_US);
        for (i, note) in self.song.notes_between(from, now_us + 1) {
            let lasts = note.end_us.max(note.start_us + DrumTracks::FLASH_US);
            if note.start_us > now_us || lasts <= now_us {
                continue;
            }
            let part = self.parts.note_part.get(i).copied().unwrap_or(NO_PART);
            if let Some(slot) = sounding.get_mut(usize::from(part)) {
                *slot = true;
            }
        }
        sounding
    }

    /// Whether the drums of `track` sound as switched: not muted, and soloed if any track is.
    fn drum_audible(&self, track: DrumTrack) -> bool {
        let soloing = self.drum_solo.contains(&true);
        !self.drum_muted[track as usize] && (!soloing || self.drum_solo[track as usize])
    }

    /// Whether `part` sounds as switched: not silent, by itself or its lane, and soloed if any
    /// part is.
    #[cfg(test)]
    fn audible(&self, part: usize) -> bool {
        pm_machine_core::audio::part_audible(&self.derived.muted, &self.derived.solo, part)
    }

    /// The lanes and the parts as they are set now, as a view called `name`.
    fn capture(&self, name: String) -> views::View {
        views::View::capture(
            name,
            &views::v3::Capture {
                // A loose file's parts are by channel.
                by_channel: self.grouping().is_none_or(|g| g == Grouping::ByChannel),
                parts: &self.parts.parts,
                lanes: &self.lanes,
                muted: &self.muted,
                solo: &self.solo,
                colors: &self.part_color,
                chord_part: self.chord_part,
                drum_muted: &self.drum_muted,
                drum_solo: &self.drum_solo,
            },
        )
    }

    /// The switches as they are: what a view keeps of them.
    fn switches(&self) -> Switches {
        Switches::of(
            &self.lanes,
            self.muted.clone(),
            self.solo.clone(),
            self.part_color.clone(),
            (self.drum_muted, self.drum_solo),
            self.chord_part,
        )
    }

    /// The lanes and switches `view` gives this song, finding each part by what it is (see
    /// [`views::match_parts`]): a part of the song the view does not find is on no lane, neither
    /// muted nor soloed. A view with no lane at all (no part on a lane, and no lane of chords or
    /// lyrics) puts the busiest part on lane A. Also how many of the view's parts the song no
    /// longer has. A song's last setup (`named` false) is put back as it is, with no lane when it
    /// had none.
    fn switches_of(&self, view: &views::View, named: bool) -> (Lanes, Switches, usize) {
        let found = views::match_parts(&view.parts, &self.parts.parts);
        let count = self.parts.parts.len();
        let defaults = self.default_part_colors();
        let mut lanes = Lanes::new(count);
        view.restore(&found, &mut lanes);
        if named && lanes.count() == 0 {
            let _ = lanes.put_on_new(self.busiest);
        }
        let mut muted = vec![false; count];
        let mut solo = vec![false; count];
        let mut part_color = vec![None; count];
        let mut chord_part = None;
        for (setting, part) in view.parts.iter().zip(&found) {
            if let Some(part) = *part {
                if setting.chord_part {
                    chord_part = Some(part);
                }
                muted[part] = setting.muted;
                solo[part] = setting.solo;
                part_color[part] = setting
                    .color
                    .filter(|&rgb| defaults.get(part).copied() != Some(rgb));
            }
        }
        let mut drums = ([false; DrumTrack::ALL.len()], [false; DrumTrack::ALL.len()]);
        for (tracks, saved) in [
            (&mut drums.0, &view.drum_muted),
            (&mut drums.1, &view.drum_solo),
        ] {
            if saved.len() == tracks.len() {
                tracks.copy_from_slice(saved);
            }
        }
        let switches = Switches::of(&lanes, muted, solo, part_color, drums, chord_part);
        (
            lanes,
            switches,
            found.iter().filter(|f| f.is_none()).count(),
        )
    }

    /// Sets the lanes and the parts as `view` has them (see [`Loaded::switches_of`]), ending All
    /// parts. Says how many of the view's parts the song no longer has. The grouping is the
    /// caller's.
    fn apply(&mut self, view: &views::View) -> usize {
        let (lanes, switches, missing) = self.switches_of(view, true);
        self.set_every(false);
        self.lanes = lanes;
        self.muted = switches.muted;
        self.solo = switches.solo;
        self.part_color = switches.part_color;
        (self.drum_muted, self.drum_solo) = switches.drums;
        self.chord_part = switches.chord_part;
        self.lanes_changed();
        missing
    }

    /// Sets the lanes and the parts as the song's last setup `last` left them (see
    /// [`Loaded::switches_of`]), on the Stage, as every song opens. The grouping is the
    /// caller's.
    fn restore(&mut self, last: &views::View) {
        let (lanes, switches, _) = self.switches_of(last, false);
        self.set_every(false);
        self.lanes = lanes;
        self.muted = switches.muted;
        self.solo = switches.solo;
        self.part_color = switches.part_color;
        (self.drum_muted, self.drum_solo) = switches.drums;
        self.chord_part = switches.chord_part;
        self.lanes_changed();
    }

    /// Whether the parts are still as `view` put them: the same grouping, lanes and switches, and
    /// the same layout when the view keeps one. A view with no lane shows both as it puts it back
    /// (the busiest part on lane A) and as it was saved (no lane), so one saved from a song as it
    /// opens is not changed the moment it is saved.
    fn shows(&self, view: &views::View) -> bool {
        let by_channel = self.grouping().is_none_or(|g| g == Grouping::ByChannel);
        if by_channel != view.by_channel {
            return false;
        }
        let now = self.switches();
        let is = |named: bool| {
            let theirs = self.switches_of(view, named).1;
            if theirs.layout.is_empty() && !now.layout.is_empty() {
                // A view with no layout gave the lanes the default shape, whatever they stand in.
                let mut now = now.clone();
                now.layout.clear();
                return now == theirs;
            }
            now == theirs
        };
        is(true) || (now.lanes.is_empty() && is(false))
    }
}

/// What a song about to open was left as ([`App::as_left`]).
#[derive(Debug)]
enum Left {
    /// Nothing kept: it opens as new.
    New,
    /// Its last setup, and the speed and wait mode it was left at.
    Last(views::last::Last),
}

/// What a press on the Stage drags until it lifts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StageDrag {
    /// The divider with this id ([`Layout::dividers`]): the two boxes beside it share their room
    /// where the pointer is.
    Divider(usize),
    /// A lane, while arranging: dropped on another's edge it docks there, on its middle the two
    /// swap.
    Lane(Letter),
}

/// The mouse pointer's look over the stage: a resize arrow while it is over a divider between
/// two lanes' boxes, or drags one, so the room between them shows it can be dragged.
#[derive(Default)]
struct StageCursor {
    /// The system's arrow, left-right arrow and up-down arrow, made when first needed.
    cursors: Option<[sdl3::mouse::Cursor; 3]>,
    /// Which divider's arrow is shown: an upright one's, a flat one's, or none (the arrow).
    shown: Option<Split>,
}

impl StageCursor {
    /// Shows the arrow for a divider that splits `split`, or the plain arrow for none; nothing
    /// when that is already shown, or the system has no such cursors.
    fn show(&mut self, split: Option<Split>) {
        use sdl3::mouse::{Cursor, SystemCursor};
        if split == self.shown {
            return;
        }
        if self.cursors.is_none() {
            let made = [
                SystemCursor::Arrow,
                SystemCursor::SizeWE,
                SystemCursor::SizeNS,
            ]
            .map(Cursor::from_system);
            if let [Ok(arrow), Ok(across), Ok(down)] = made {
                self.cursors = Some([arrow, across, down]);
            }
        }
        let Some([arrow, across, down]) = &self.cursors else {
            return;
        };
        match split {
            None => arrow.set(),
            Some(Split::Across) => across.set(),
            Some(Split::Down) => down.set(),
        }
        self.shown = split;
    }
}

/// What a click on Arrange's list of shapes hits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ShapesHit {
    /// The shape at this place in [`Loaded::shapes`]' list.
    Pick(usize),
    /// Off the list: it closes.
    Close,
}

/// A small picture of `shape`'s boxes, as [`Lead::Shape`] takes it: each box in unit rects, laid
/// out over a stage `aspect` times wider than tall.
fn shape_picture(shape: &Layout, aspect: f32) -> Vec<(Letter, FRect)> {
    let aspect = aspect.max(0.1);
    shape
        .rects(FRect::new(0.0, 0.0, aspect, 1.0), |_| true, 0.0)
        .into_iter()
        .map(|(letter, r)| (letter, FRect::new(r.x / aspect, r.y, r.w / aspect, r.h)))
        .collect()
}

/// State of the open part color picker: which part, its live HSV coordinates (kept so dragging
/// hue when saturation or value is 0 remembers the chosen hue), and any active drag.
#[derive(Debug, Clone, Copy)]
struct ColorPickerState {
    part: usize,
    hue: f32,
    sat: f32,
    val: f32,
    drag: Option<ColorDrag>,
}

/// Which control of the part color picker is currently being dragged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ColorDrag {
    Field,
    Hue,
}

/// What a number key, or Enter on the cursor's part, does with its modifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PartAction {
    /// The key alone: the part off its lane, or back on one ([`Lanes::toggle`]).
    OnLane,
    /// Alt: the part on the next lane of notes ([`Lanes::step`]).
    NextLane,
    /// Alt+Shift: the part alone on a new lane ([`Lanes::put_on_new`]).
    NewLane,
    /// Shift: the part's own Mute.
    Mute,
    /// Ctrl: the part's own Solo.
    Solo,
}

impl PartAction {
    /// The action of the modifiers held.
    fn of(shift: bool, ctrl: bool, alt: bool) -> Self {
        match (shift, ctrl, alt) {
            (true, _, true) => Self::NewLane,
            (false, _, true) => Self::NextLane,
            (_, true, false) => Self::Solo,
            (true, false, false) => Self::Mute,
            (false, false, false) => Self::OnLane,
        }
    }
}

/// The lanes and the switches of a song's parts that a view keeps, to tell whether they still
/// stand as a view put them.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Switches {
    /// The lanes there are, by letter.
    lanes: Vec<(Letter, Lane)>,
    /// Each part's lane.
    part_lane: Vec<Option<Letter>>,
    muted: Vec<bool>,
    solo: Vec<bool>,
    part_color: Vec<Option<pm_display::color::Rgb>>,
    drums: ([bool; DrumTrack::ALL.len()], [bool; DrumTrack::ALL.len()]),
    chord_part: Option<usize>,
    /// Where the lanes stand, as a view writes it ([`views::v3::layout_text`]); empty for none.
    layout: String,
    /// Whether the song waits for both hands, and the wait lanes.
    wait: (bool, [Option<Letter>; 2]),
}

impl Switches {
    fn of(
        lanes: &Lanes,
        muted: Vec<bool>,
        solo: Vec<bool>,
        part_color: Vec<Option<pm_display::color::Rgb>>,
        drums: ([bool; DrumTrack::ALL.len()], [bool; DrumTrack::ALL.len()]),
        chord_part: Option<usize>,
    ) -> Self {
        Self {
            lanes: lanes
                .iter()
                .map(|(letter, lane)| (letter, lane.clone()))
                .collect(),
            part_lane: (0..lanes.parts()).map(|p| lanes.part_lane(p)).collect(),
            muted,
            solo,
            part_color,
            drums,
            chord_part,
            layout: views::v3::layout_text(lanes).unwrap_or_default(),
            wait: (lanes.both_hands(), lanes.waits()),
        }
    }
}

/// Sets `mutes` to the parts of `loaded` that are silent as switched (by their own Mute and Solo
/// and their lane's I play and Solo), and the notes in no part.
fn set_mutes(mutes: &pm_audio::Mutes, loaded: &Loaded) {
    pm_machine_core::audio::set_mutes(
        mutes,
        (&loaded.derived.muted, &loaded.derived.solo),
        |track| loaded.drum_audible(track),
    );
}

/// What a refused new lane for `part` says.
fn refusal(why: NewLaneRefused, part: usize, max: usize) -> String {
    match why {
        NewLaneRefused::Full => say_with("lanes-at-most", &[("count", max.into())]),
        NewLaneRefused::Alone => say_with("lanes-alone", &[("part", (part + 1).into())]),
        NewLaneRefused::NoPart => say_with("lanes-no-part", &[("part", (part + 1).into())]),
    }
}

/// Whether a right-click or a long press on the title row's `hit` clears the screen, as Ctrl+Tab
/// does: on Lanes, and on All parts, whose click only turns it on and off.
fn clears_stage(hit: FrameHit) -> bool {
    matches!(hit, FrameHit::Panel(PanelId::Lanes) | FrameHit::Every(_))
}

/// A press on a row of [the parts band](pm_display::parts_band): its part, when it came down,
/// and whether it has been held long enough to sound the part alone.
#[derive(Clone, Copy, Debug)]
struct BandPress {
    part: usize,
    at: Instant,
    held: bool,
}

/// How long a press on a row of the parts band is held before its part sounds alone: longer
/// than a click, short enough not to wait for.
const BAND_HOLD: std::time::Duration = std::time::Duration::from_millis(350);

/// What Ctrl+Tab closed (a side panel and/or All parts) so the next Ctrl+Tab restores it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct ClearedStage {
    panel: Option<PanelId>,
    every: bool,
}

/// The outcome of Ctrl+Tab: clear what is open and save it, restore what the previous Ctrl+Tab
/// closed, or fall back to Tab (open the Lanes panel) when nothing was saved.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum StageToggle {
    Clear,
    Restore(ClearedStage),
    OpenLanes,
}

impl ClearedStage {
    /// Decides what Ctrl+Tab does given the current panel, All parts state, and what the
    /// previous Ctrl+Tab saved.
    fn step(saved: &mut Option<Self>, panel: Option<PanelId>, every: bool) -> StageToggle {
        if panel.is_some() || every {
            *saved = Some(Self { panel, every });
            StageToggle::Clear
        } else if let Some(prev) = saved.take() {
            StageToggle::Restore(prev)
        } else {
            StageToggle::OpenLanes
        }
    }
}

/// The active audio output's [`pm_audio::Shared`], kept behind a short-held lock so SDL's
/// background event watch can pause playback from Android's or iOS's UI thread without touching
/// [`App`].
#[derive(Default)]
struct BackgroundAudio {
    shared: std::sync::Mutex<Option<Arc<pm_audio::Shared>>>,
}

impl BackgroundAudio {
    fn set(&self, shared: Arc<pm_audio::Shared>) {
        *self.shared.lock().unwrap_or_else(|e| e.into_inner()) = Some(shared);
    }

    fn pause(&self) {
        let shared = self
            .shared
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        if let Some(shared) = shared {
            shared.request_pause();
        }
    }
}

struct App {
    audio: Option<AudioOutput>,
    /// Shared handle to [`App::audio`]'s player state, for SDL's background event watch.
    background_audio: Arc<BackgroundAudio>,
    /// Whether the audio output is open, and where the song waits while it is not.
    device: Device,
    /// The SoundFont loaded, kept to build a synthesizer for an output opened again.
    soundfont: Option<Arc<SoundFont>>,
    loaded: Option<Loaded>,
    song_number: u64,
    /// The song's title, in the title row.
    title: String,
    /// Its artist, under the title, when it is known.
    artist: Option<String>,
    /// The song's catalog key when it was opened from the song list, so the title row can star
    /// it; `None` for a file opened on its own.
    song_key: Option<String>,
    /// The panel open at the side, if any.
    panel: Option<PanelId>,
    /// What the previous Ctrl+Tab closed (side panel and/or All parts), to restore on the next
    /// Ctrl+Tab when nothing is open.
    cleared_stage: Option<ClearedStage>,
    /// Where the song was and whether it played, as [`App::position`] last read it: what the
    /// bottom bar shows.
    shown_position: (u64, bool),
    screen: Screen,
    clock: Clock,
    /// Whether the Parts panel is slim (its header's width button): names, each with a "⋯" whose
    /// list holds its Solo and Mute. Kept while the panel is closed.
    parts_slim: bool,
    /// Whether the Lanes panel is slim (its header's width button): narrower, its switches
    /// pictures alone. Kept while the panel is closed.
    lanes_slim: bool,
    /// Whether the Lanes panel is being edited (its header's Edit): *Add a part*, *New lane* and
    /// the parts on no lane show. Remembered.
    lanes_editing: bool,
    /// The lanes whose parts the Lanes panel shows, unfolded.
    lanes_opened: Vec<Letter>,
    /// The list open over the Lanes panel, if any: a lane's settings, its parts to add, a part's
    /// lanes, or what a new lane shows. Never kept past the song or the panel.
    lanes_list: Option<LanesList>,
    /// The menu a lane's "⋯", or a right-click (or a long press) on a lane, on the Stage opened,
    /// if any: the lane's settings, or one setting's values, and where in the window it hangs
    /// from. Never kept past the song.
    lane_menu: Option<(LanesList, (f32, f32))>,
    /// The list open over the Parts panel, if any: a part's lanes, or the chord part. Never kept
    /// past the song or the panel.
    parts_list: Option<PartsList>,
    /// How far the list open over a panel is scrolled, in pixels.
    list_scroll: f32,
    /// Which part's number has the color picker open under it: stays open while dragging or
    /// picking colors so changes show live, and closes on a click anywhere off it. Never kept
    /// past the song or the panel.
    parts_color_open: Option<ColorPickerState>,
    /// Whether the Parts panel shows each part's timeline under its name (G), remembered.
    timelines: bool,
    /// When the screen is kept from sleeping (Settings, on a tablet or a phone), remembered.
    screen_on: ScreenOn,
    /// Whether the row of drum pads is shown across the foot of the screen whenever the song has
    /// drums; otherwise only the all-parts grid keeps a row, across its own foot.
    drums_always: bool,
    /// Problems with sound, shown on both screens until they are fixed.
    problems: Vec<String>,
    /// The bank playing and the changes to it under way: its name, what the browser says of it
    /// (shown there only, so the song's screen keeps its own hints), Colombo's download, the
    /// file dialog and the bank being read.
    banks: pm_machine_core::bank::Banks,
    /// Why the last song did not open; cleared when one does.
    song_problem: Option<String>,
    /// Whether the browser is shown rather than the song.
    browsing: bool,
    text: Text,
    /// Points to pixels, and whether the screen is touched: the widgets' sizes.
    scale: pm_display::ui::Scale,
    /// The practice aids as set.
    practice: Practice,
    /// The lyrics' font, larger than [`App::text`].
    lyric_text: Text,
    /// The font of the lyrics' sheet, loaded the first time one is drawn.
    sheet_text: std::cell::OnceCell<Text>,
    /// How large the letters of a chord sheet are (the View panel).
    sheet_size: SheetSize,
    /// Whether lyrics are drawn.
    lyrics_shown: bool,
    /// Whether the lyrics above the notes take two lines, one above the other (the View panel).
    lyrics_two_lines: bool,
    /// Which chords are drawn over the lyrics (the View panel): none, the song's chart, or its
    /// chord part's.
    lyric_chords: LyricChords,
    /// Whether a lane of chord names writes each in its root's pitch color (the View panel).
    chord_name_colors: bool,
    /// Whether the color guide is open over the screen.
    color_guide: bool,
    /// Which chords the lanes show (the View panel).
    roll_chords: RollChords,
    /// Whether a line falls across the lanes at every beat (the View panel).
    beat_lines: bool,
    /// Whether notes are played as they cross a line above the keys (the View panel).
    hit_line: bool,
    /// Where the play line stands on a staff lane (the View panel).
    staff_line: StaffLine,
    /// Whether All parts is a grid of a box per kind of instrument (the View panel,
    /// Shift+A).
    every_grid: bool,
    /// Whether the grid's boxes fall as fast as the whole stage, each showing less ahead (the
    /// View panel).
    grid_speed: bool,
    /// Whether the drums are a box of their own in the grid, their hits falling, rather than a
    /// row of pads (the View panel, Shift+D).
    grid_drums: bool,
    /// Whether the combined timeline of the parts on the lanes is shown under the seek bar (the
    /// View panel).
    seek_timeline: bool,
    /// Whether the parts band shows over the Stage while it has lanes (its button in the title
    /// row, F1), remembered; with no lane it shows unless [`App::band_hidden`].
    parts_band: bool,
    /// Whether the parts band was hidden while the Stage had no lane, for the song open: not
    /// remembered, so the band is back with the next song.
    band_hidden: bool,
    /// The part whose lane box on the parts band was clicked, and where the box is: the list of
    /// lanes to put it on hangs from it.
    band_lane: Option<(usize, FRect)>,
    /// A press on a row of the parts band, not yet let go: a click picks its part when it is let
    /// go, and held a moment it sounds the part alone until then.
    band_press: Option<BandPress>,
    /// Whether the chord that last reached the keyboard is named in each lane's corner (the View
    /// panel).
    last_chord: bool,
    /// Whether the chord held on the MIDI instrument is named above the keys (the View
    /// panel).
    played_chord: bool,
    /// The key the left hand ends below, for that chord: only keys under it are read.
    chord_split: u8,
    /// Whether the player's own keyboard is drawn as a band across the foot of the screen (the
    /// View panel).
    input_keyboard: bool,
    /// The lowest key of that keyboard, and the highest.
    input_first: u8,
    /// Its highest key.
    input_last: u8,
    /// How much later than the sound measured the falling notes land, in milliseconds (the
    /// Settings panel): see [`Clock`].
    note_timing_ms: i16,
    /// The chords last named for the left and right hands, kept so a frame draws strings it does
    /// not allocate.
    played_chord_names: (Option<String>, Option<String>),
    /// Whether falling notes carry their note's name.
    note_names: bool,
    /// Whether every note of a run of one key is named, not only the first.
    repeated_names: bool,
    /// Whether the keyboard fits the section of the song being played, not the whole song.
    auto_fit: bool,
    /// How notes are colored.
    scheme: Scheme,
    /// Whether the note colors are softened, in every scheme (Shift+F3).
    soft_colors: bool,
    /// Whether the falling notes say how hard they are struck (the View panel).
    note_strength: bool,
    /// Whether a note goes dark once it starts sounding, so the notes still to play stand out
    /// (the View panel).
    dim_sounding: bool,
    /// Whether a note its channel bends shows the key it is bent to, and lights that key as it
    /// sounds (the View panel).
    bends: bool,
    /// Whether a bend to the next key joins the two notes in one box cut corner to corner,
    /// rather than an arrow (the View panel).
    bend_join: bool,
    /// Whether a lane of chords lights its keys in the notes' colors (the View panel).
    chord_note_colors: bool,
    /// Whether a staff chord lane colors its noteheads in the notes' colors
    /// (`--staff-note-colors`).
    staff_note_colors: bool,
    /// Whether a fretted lane's neck letters its dots and rings with their notes (the View
    /// panel).
    neck_names: bool,
    staff_names: bool,
    /// Whether a staff lane of notes writes their lengths as note values (the View panel).
    staff_durations: bool,
    /// Whether a lane of chords shows a slash chord's bass where the lane does not say (the
    /// View panel).
    chord_bass: bool,
    /// When Reset (its button, or **R**) was asked for once, waiting [`RESET_CONFIRM_FOR`] for the
    /// second that confirms it.
    reset_asked: Option<Instant>,
    /// The lane whose Remove lane was asked for once, and when, waiting [`RESET_CONFIRM_FOR`] for
    /// the second that confirms it; asked only of a lane with parts or of chords or lyrics.
    lane_remove_asked: Option<(Letter, Instant)>,
    /// The switches as the person last set them in the app, which [`App::remember`] writes. Not
    /// this run's: a command line switch changes the run and not these.
    settings: Settings,
    /// A short notice and when it was given, shown for [`NOTICE_FOR`].
    notice: Option<(String, Instant)>,
    /// The parts last picked out and when: a part whose number was clicked, or every part on a
    /// lane whose letter was (on the admin page). They are picked out on every lane for
    /// [`pm_display::view::SPOTLIGHT_FOR`], the other parts fading back.
    spotlight: Option<(Spotlit, Instant)>,
    /// While the seek bar is dragged, the last position sought.
    dragging: Option<u64>,
    /// Arrange, while the lanes are arranged on the Stage (the Lanes panel's *Arrange*): the lane
    /// dragged and where it would land. `None` the rest of the time.
    arrange: Option<Arrange>,
    /// Whether Arrange's list of shapes is open under its *Shapes*.
    shapes_open: bool,
    /// What a press on the Stage drags until it lifts: a divider between two boxes, or while
    /// arranging, a lane.
    stage_drag: Option<StageDrag>,
    /// A finger down over something that scrolls, until it is lifted: see [`touch`].
    touch: Option<touch::Press>,
    /// Whether the current finger press started in the top or bottom system edge zone and is being
    /// ignored so OS edge swipes (app switcher, Control Center, hidden bars) do not scroll the app.
    edge_touch: bool,
    /// The fingers on the screen, which make the touch mouse ([`touch::Fingers`]).
    fingers: touch::Fingers,
    /// What a finger flung keeps scrolling, until it stops or a press stops it.
    fling: Option<touch::Fling>,
    /// Where a finger came down on the song screen, in the stage's pixels, and the part whose
    /// falling note was there then: a tap lands when the finger lifts, by which time the notes
    /// have fallen on, so the note picked is the one the finger came down on.
    pressed_note: Option<((f32, f32), usize)>,
    /// When this frame started, right after the last one was presented: the instant the song's
    /// time is read at, so a frame's time does not wander with how long its events took. Read
    /// when the events were done, it moved up to 7 ms from frame to frame on an iPad.
    frame_at: Instant,
    /// The device's battery and when it was read, while [`SHOWS_BATTERY`]: shown at the bottom
    /// right.
    battery: (Option<Battery>, Option<Instant>),
    /// Where the mouse is in the window, in pixels, for the words shown over what it points at;
    /// nowhere once it leaves the window, or once a finger lifts (see [`touch::Hover`]).
    pointer: touch::Hover,
    /// The safe area faked for this run (`--phone`, `--safe-area`), in points; `None` reads the
    /// window's. The song list keeps inside it ([`App::songs_rect`]).
    faked_safe_area: Option<Insets>,
    /// MIDI out and in, once the audio output is open.
    #[cfg(feature = "midi")]
    midi: Option<midi::MidiState>,
    /// What the command line chose for MIDI, for starting it once an audio output opens.
    #[cfg(feature = "midi")]
    midi_choices: midi::Choices,
    /// The list of MIDI ports open to pick from, if one is.
    #[cfg(feature = "midi")]
    port_list: Option<midi::PortList>,
    /// The keys a screenshot draws as held, given on the command line.
    #[cfg(feature = "midi")]
    screenshot_held: (u128, u128),
    /// The keys a screenshot draws as awaited and, of those, struck, given on the command line.
    #[cfg(feature = "midi")]
    screenshot_awaited: (u128, u128),
    /// The page of the keys sheet shown, from 0, while it is open.
    keys_page: Option<usize>,
    /// The list of languages open to pick from (Ctrl+L), if it is: over either screen, and over
    /// any other list.
    language_list: Option<language::LanguageList>,
    /// The Licenses page, while it is open: over the whole window, taking every input.
    licenses: Option<pm_display::LicensesPage>,
    /// Settings' *Song library* list, while it is open: over either screen, as the language list.
    library_list: Option<pm_machine_core::library_list::LibraryList>,
    /// The camera open looking for a share code (see `scan`), from the Views list or a favorites
    /// folder's: over either screen, and over any other list.
    scanner: Option<scan::Scanner>,
    /// The favorites folder, as it is kept, that the camera open reads a folder's code into: its
    /// own list opened the camera. `None` asks which folder, as an opened link does.
    scan_into: Option<String>,
    /// What the API asks of the main loop, while it serves.
    orders: Option<Receiver<machine::Order>>,
    /// The API serving, while it is on; dropping it stops listening.
    api: Option<pm_api::Server>,
    /// The port the API listens on when it is turned on.
    api_port: u16,
    /// The code the home network gives the API, made at the first start and kept in the settings,
    /// or a password the person chose on the admin page ([`App::api_chosen`]).
    api_code: String,
    /// Whether [`App::api_code`] is a password the person chose, which the screen never shows.
    api_chosen: bool,
    /// The id the app announces itself by on the home network, made at the first start and kept
    /// in the settings (`pm_api::discover`).
    api_id: String,
    /// The app announced on the home network while the API listens there; dropping it withdraws
    /// the announcement.
    api_advert: Option<pm_api::discover::Advert>,
    /// The page's address on the home network while the API listens there, found when it starts.
    api_address: Option<String>,
    /// The app's own link for a remote while the API listens on the home network and the machine
    /// has an address there: the address card's second code.
    api_remote: Option<share::RemoteLink>,
    /// The card with that address, its QR code and the code, while it is open: over either
    /// screen, as a list is.
    api_card: Option<ChoiceList>,
    /// Another app controlled from this one, while it is: the window's input and drawing are
    /// its remote's ([`controlling`]).
    controlling: Option<pm_machine_core::remote::Remote>,
    /// The list asking where that app is, while it is open over the song list.
    remote_form: Option<pm_machine_core::remote::ConnectForm>,
    /// The id of the app controlled whose code was last kept, so it is kept once a connection.
    remote_known: Option<String>,
    /// Whether a television's empty song list has shown the card once: BACK closes it, and it
    /// stays closed.
    empty_card_shown: bool,
    /// Where a television's highlight is on the song screen; `None` while it is hidden
    /// ([`remote`]).
    highlight: Option<remote::Highlight>,
    /// Where it was drawn last, its middle in pixels: the highlight goes to the button nearest it
    /// when the one it was on has gone.
    highlight_at: (f32, f32),
    /// Where a television's highlight is above the song list's songs: the search, a filter, a
    /// title row button; `None` while it is on the songs.
    songs_highlight: Option<BrowserHit>,
    /// What the app shows the API's clients, published from the main loop ([`App::publish_live`]).
    live: Arc<pm_api::Live>,
    /// When it was last published.
    live_at: Instant,
    /// The MIDI ports the API's Settings panel offers, and when they were read: read again at
    /// most every [`machine::PORTS_EVERY`], since the panel is described ten times a second.
    #[cfg(feature = "midi")]
    api_ports: std::cell::RefCell<Option<(Instant, midi::Ports)>>,
    /// The window's size in pixels as last seen, to tell whether another lane has room.
    frame_size: (f32, f32),
    /// The window's safe area as last seen, in pixels: a compact screen lays out inside it.
    safe: Insets,
    /// How the window lays the app out ([`Fit::of`]), as last seen: whole, or compact.
    fit: Fit,
    /// Whether the folding menu is unfolded, on a compact screen.
    menu_open: bool,
    /// The menu's panel open over the notes on a compact screen: a part of [`App::panel`]'s
    /// ([`sheet_panel`]); `None` shows the panel's first.
    sheet: Option<Sheet>,
    /// Where the song views are kept.
    views: views::Store,
    /// The views of the song open.
    song_views: views::SongViews,
    /// The view last put back on the song open, marked in the list.
    applied_view: Option<usize>,
    /// Where each song's last setup is kept ([`views::last`]).
    last: views::last::Store,
    /// The song open's setup, speed and wait mode as last read or written, to tell when they have
    /// changed; `None` to write them at the next look.
    last_kept: Option<(views::View, u16, bool)>,
    /// The notes wait mode stops for, on the wait lane ([`wait::wait_notes`]): kept by
    /// [`App::wait_changed`], empty while wait mode is off.
    wait_notes: Vec<WaitNote>,
    /// Whether a MIDI input was connected at the last look ([`App::poll_midi`]), to send the
    /// player its wait points again when one comes or goes.
    #[cfg(feature = "midi")]
    wait_input_was: bool,
    /// When the song's setup was last looked at ([`LAST_EVERY`]).
    last_looked: Instant,
    /// The Views list, or the question an import asks, while it is open.
    views_menu: Option<Menu>,
    /// The lane whose name is being typed, and the text so far: a click on its label, its name in
    /// the Lanes panel, or Alt+N. It takes every key until Enter keeps it or Esc drops it.
    lane_naming: Option<(Letter, String)>,
    /// The Settings list (Ctrl+`,`), while it is open: under the language list it opens.
    /// How far the side panel's rows are scrolled down, in pixels.
    panel_scroll: f32,
    /// Whether the finger on the screen pressed on the side panel, so a drag scrolls it.
    drag_on_panel: bool,
    /// A folder to ask for, which the main loop does with the system's dialog.
    folder_wanted: Option<FolderFor>,
    /// The folder dialog open, and what its answer is for.
    folder_pick: Option<(FolderFor, Receiver<Option<PathBuf>>)>,
    /// The song list: the catalog, the search and filters, and the lists and dialogs opened
    /// from it.
    songs: SongList,
    /// Looks for a newer release, which the song list then offers; `None` in a copy that an app
    /// store installed and updates.
    updates: Option<pm_machine_core::updates::Checker>,
}

impl App {
    /// Reads the battery again when [`BATTERY_EVERY`] has gone by, on a device.
    fn poll_battery(&mut self) {
        if !SHOWS_BATTERY {
            return;
        }
        let now = Instant::now();
        if self
            .battery
            .1
            .is_none_or(|at| now.duration_since(at) >= BATTERY_EVERY)
        {
            self.battery = (Battery::read(), Some(now));
        }
    }

    /// Shows `loaded`, titled `title` by `artist`, and hands it to the audio thread, paused at the
    /// start.
    fn show(&mut self, loaded: Loaded, title: String, artist: Option<String>) {
        // The song open keeps its setup as it was left, before the next takes its place.
        self.keep_last();
        // The same song shown again, grouped the other way, keeps the view it was put back from.
        let same_song = self
            .loaded
            .as_ref()
            .is_some_and(|before| before.hash.is_some() && before.hash == loaded.hash);
        // A new song opens as it was left: grouped as it was, then set up so once it is shown.
        let (loaded, left) = if same_song {
            (loaded, Left::New)
        } else {
            self.as_left(loaded)
        };
        tracing::info!(
            title,
            notes = loaded.song.notes.len(),
            parts = loaded.parts.parts.len(),
            seconds = loaded.song.duration_us / 1_000_000,
            discarded = loaded.song.discarded_events,
            "song loaded"
        );
        self.song_number += 1;
        self.song_key = None;
        // A song plays at the speed it was left at, or its own; the same song regrouped keeps
        // the speed it plays at.
        let (speed, wait) = match &left {
            _ if same_song => (self.practice.speed, self.practice.wait),
            Left::Last(last) => (last.speed, last.wait_mode),
            Left::New => (practice::SPEED_FULL, false),
        };
        self.practice.for_new_song(speed, wait);
        self.screen = Screen::for_song(&loaded.song, &loaded.parts, 0);
        self.device.seek(0);
        if let Some(audio) = &mut self.audio {
            audio.shared().mutes.clear();
            audio.send(Command::Load(
                Arc::clone(&loaded.song),
                Arc::clone(&loaded.parts),
                self.song_number,
            ));
            audio.send(Command::Speed(self.practice.speed));
        }
        self.song_views = loaded
            .hash
            .as_deref()
            .map(|hash| self.views.load(hash))
            .unwrap_or_default();
        if !same_song {
            self.applied_view = None;
            // A new song opens on the Stage with no panel, whatever was open over the last one:
            // the parts band over it, while it has no lane, is where its parts are chosen.
            self.panel = None;
            self.menu_open = false;
            self.sheet = None;
            self.panel_scroll = 0.0;
            self.cleared_stage = None;
        }
        self.views_menu = None;
        let mut loaded = loaded;
        loaded.lanes.set_max(self.lane_max());
        self.loaded = Some(loaded);
        // The song's own Lyrics line decides the row the screen keeps for its lyrics.
        self.refresh_lyrics();
        self.lanes_opened.clear();
        self.unfold_compact_lanes();
        self.close_lists();
        self.end_arranging();
        self.stage_drag = None;
        self.parts_color_open = None;
        self.reset_asked = None;
        self.title = title;
        self.artist = artist;
        self.clock = Clock::default();
        self.song_problem = None;
        self.songs.added = None;
        self.browsing = false;
        if same_song {
            // Set up as left, below, it is done there.
            self.wait_changed();
        } else {
            self.band_hidden = false;
            self.band_lane = None;
            self.set_up_as_left(left);
        }
        // The load cleared the player's points, whether or not the notes changed.
        self.send_wait();
    }

    /// What `loaded`, a song about to open, was left as ([`views::last`]): its last setup, with
    /// the song grouped as that setup was, by channel or curated.
    fn as_left(&self, loaded: Loaded) -> (Loaded, Left) {
        let Some(hash) = loaded.hash.clone() else {
            return (loaded, Left::New);
        };
        if let Some(last) = self.last.load(&hash) {
            let wanted = if last.setup.by_channel {
                Grouping::ByChannel
            } else {
                Grouping::Curated
            };
            let loaded = match &loaded.curation {
                Some(curation) if curation.grouping != wanted => {
                    let (midi, entry) = (Arc::clone(&curation.midi), Arc::clone(&curation.entry));
                    match Loaded::curated(midi, entry, wanted) {
                        Ok(regrouped) => regrouped,
                        Err(e) => {
                            tracing::warn!("cannot group the song as it was left: {e}");
                            loaded
                        }
                    }
                }
                _ => loaded,
            };
            return (loaded, Left::Last(last));
        }
        (loaded, Left::New)
    }

    /// Sets the song just shown up as it was `left`, and takes that as its setup kept.
    fn set_up_as_left(&mut self, left: Left) {
        let Some(loaded) = &mut self.loaded else {
            return;
        };
        if let Left::Last(last) = left {
            loaded.restore(&last.setup);
        }
        self.sync_part_colors();
        self.lanes_changed();
        let (speed, wait) = (self.practice.speed, self.practice.wait);
        self.last_kept = (self.loaded.as_ref()).map(|l| (l.capture(String::new()), speed, wait));
        self.last_looked = Instant::now();
    }

    /// Writes the song open's setup as its last ([`views::last`]) when it has changed since it was
    /// last read or written; a failure is logged, and not tried again until it changes again.
    fn keep_last(&mut self) {
        let Some(loaded) = &self.loaded else {
            return;
        };
        let Some(hash) = loaded.hash.as_deref() else {
            return;
        };
        if self.last.dir().is_none() {
            return;
        }
        let now = (
            loaded.capture(String::new()),
            self.practice.speed,
            self.practice.wait,
        );
        if self.last_kept.as_ref() == Some(&now) {
            return;
        }
        if let Err(e) = self.last.save(hash, &self.title, &now.0, now.1, now.2) {
            tracing::warn!(song = hash, "cannot keep the song's last setup: {e}");
        }
        self.last_kept = Some(now);
    }

    /// Writes the song's setup as its last when it has changed, looking every [`LAST_EVERY`].
    fn poll_last(&mut self) {
        if self.last_looked.elapsed() >= LAST_EVERY {
            self.last_looked = Instant::now();
            self.keep_last();
        }
    }

    /// Opens a file handed to the app from outside: a package is added to the catalog, anything
    /// else played as a loose song. See [`opened`].
    fn open(&mut self, path: &Path) {
        // What was opened shows, not the licenses over it.
        self.licenses = None;
        if let Some(why) = opened::refusal(path) {
            self.song_problem = Some(why);
        } else if opened::is_package(path) {
            self.add_package(path);
        } else {
            self.load(path);
        }
    }

    /// Opens a loose MIDI or KAR file.
    fn load(&mut self, path: &Path) {
        match Prepared::read_file(path) {
            Ok((prepared, title)) => self.show(Loaded::from(prepared), title, None),
            Err(why) => self.song_problem = Some(why),
        }
    }

    /// Opens the selected song of the browser.
    fn open_selected(&mut self) {
        if let Some(index) = self.songs.browser.selected_song() {
            let _shown = self.open_listed(index);
        }
    }

    /// Opens song `index` of the catalog, as a click on it in the song list does; or why it
    /// cannot be, also the song list's problem line.
    fn open_listed(&mut self, index: usize) -> Result<(), String> {
        let song = &self.songs.catalog.songs[index];
        let (title, artist, key) = (song.title.clone(), song.artist.clone(), song.key.clone());
        match Prepared::read_listed(&self.songs.catalog, index) {
            Ok(prepared) => {
                self.show(Loaded::from(prepared), title, artist);
                self.song_key = Some(key);
                self.songs.opened(index);
                Ok(())
            }
            Err(why) => {
                self.song_problem = Some(why.clone());
                Err(why)
            }
        }
    }

    /// Does what the API asked since the last frame, as a key or a click would; says whether it
    /// asked anything (`None` when not), and whether a song was sent, so the window can come
    /// forward.
    fn take_orders(&mut self) -> Option<bool> {
        let mut shown = None;
        while let Some(order) = self.orders.as_ref().and_then(|o| o.try_recv().ok()) {
            match order {
                machine::Order::Play {
                    loaded,
                    midi,
                    entry,
                    title,
                    done,
                } => {
                    tracing::info!(title, "playing a song sent to the API");
                    let loaded = Loaded::from(Prepared::from_package(
                        *loaded,
                        midi,
                        entry,
                        Grouping::Curated,
                    ));
                    self.show(loaded, title, None);
                    self.send(Command::Play);
                    self.publish_live(true);
                    let _gone = done.send(());
                    shown = Some(true);
                }
                machine::Order::Run(run) => {
                    run(self);
                    shown.get_or_insert(false);
                }
            }
        }
        shown
    }

    /// The title row's star: stars the song open, or takes its star away.
    fn toggle_song_favorite(&mut self) {
        let index = self
            .song_key
            .as_ref()
            .and_then(|key| self.songs.catalog.songs.iter().position(|s| &s.key == key));
        if let Some(index) = index {
            self.toggle_favorite(index);
        }
    }

    /// Back to the browser, pausing the song.
    fn back_to_browser(&mut self) {
        self.highlight = None;
        self.send(Command::Pause);
        self.browsing = true;
        self.songs.reload_lists();
    }

    /// The part Enter acts on: the part in focus, which the cursor shows from the start.
    fn cursor_part(&self) -> Option<usize> {
        let loaded = self.loaded.as_ref()?;
        Some(loaded.focus()).filter(|&part| part < loaded.parts.parts.len())
    }

    /// After any change of the lanes or of a part's own Mute or Solo: the layout in step with the
    /// lanes ([`App::sync_layout`]), what the screen draws and the audio silences made again, and
    /// the row the screen keeps for the lyrics.
    fn lanes_changed(&mut self) {
        self.sync_layout();
        if let Some(loaded) = &mut self.loaded {
            loaded.lanes_changed();
        }
        self.settle_arranging();
        self.sync_mutes();
        self.refresh_lyrics();
        self.wait_changed();
    }

    /// **The one hook for wait mode's points**: called whenever anything they depend on changes,
    /// so the notes waited for are never stale. Its callers: wait mode switched
    /// ([`App::toggle_wait`]); and [`App::lanes_changed`], which every change to the lanes, the
    /// parts on them and their settings ends in: the wait lane moved, a part put on or off it,
    /// its Simplify changed, a view applied, the song reset, and a song shown
    /// ([`App::set_up_as_left`]); and [`App::show`] for the same song shown again; and `--wait`.
    ///
    /// It sends the player the points only when the notes changed: a send starts the keys afresh,
    /// so a part muted or a lane renamed while the song waits would forget the keys of the chord
    /// already struck. Where the player needs them whatever they are (a song loaded, an output
    /// opened, the input come or gone), [`App::send_wait`] is called itself.
    fn wait_changed(&mut self) {
        let notes = match &self.loaded {
            Some(loaded) if self.practice.wait => {
                wait::wait_notes(&loaded.song, &loaded.parts, &loaded.lanes)
            }
            _ => Vec::new(),
        };
        if notes != self.wait_notes {
            self.wait_notes = notes;
            self.send_wait();
        }
    }

    /// Hands the player the points to wait at, from [`App::wait_notes`]: none while wait mode is
    /// off, there is no lane to wait on, or no MIDI input is connected, so a song never waits for
    /// keys that cannot come. Sent again whenever the player needs it: after the hook, after a
    /// song is loaded (a load clears it), when an output opens again, and when the input comes
    /// or goes.
    fn send_wait(&mut self) {
        if self.loaded.is_none() {
            return;
        }
        let points = (self.practice.wait && self.wait_input() && !self.wait_notes.is_empty())
            .then(|| Arc::new(WaitPoints::new(self.wait_notes.iter().copied())));
        self.send(Command::Wait(points));
    }

    /// Whether a MIDI input is connected, which wait mode needs: the player's notes come from it.
    fn wait_input(&self) -> bool {
        #[cfg(feature = "midi")]
        return self.midi.as_ref().is_some_and(midi::MidiState::input_open);
        #[cfg(not(feature = "midi"))]
        return false;
    }

    /// Wait mode on or off (the Practice panel's Wait for me, **Shift+W**), for the song open:
    /// on only with a MIDI input connected, else it says one is needed and changes nothing.
    fn toggle_wait(&mut self) {
        let Some(loaded) = &self.loaded else {
            return;
        };
        if !self.practice.wait && !self.wait_input() {
            self.notify(say("notice-wait-needs-input"));
            return;
        }
        let lanes = loaded.lanes.waits();
        self.practice.wait = !self.practice.wait;
        self.wait_changed();
        self.notify(match (self.practice.wait, lanes) {
            (false, _) => say("notice-wait-off"),
            (true, [Some(lane), Some(second)]) => say_with(
                "notice-wait-on-both",
                &[
                    ("lane", lane.to_string().into()),
                    ("second", second.to_string().into()),
                ],
            ),
            (true, [Some(letter), None]) => {
                say_with("notice-wait-on", &[("lane", letter.to_string().into())])
            }
            (true, [None, _]) => say("notice-wait-no-lane"),
        });
    }

    /// Makes `letter` a lane wait mode waits on: a click on its dim hourglass, its menu's *Wait
    /// on this lane*, or the Practice panel's *Wait on*. With both hands, it takes the place of
    /// the wait lane chosen longer ago ([`Lanes::choose_wait`]); from the panel's *Wait on*
    /// (`first`), the first's.
    fn set_wait_lane(&mut self, letter: Letter, first: bool) {
        let chosen = self.edit_lanes(|lanes| {
            if first {
                lanes.set_wait(letter)
            } else {
                lanes.choose_wait(letter)
            }
        });
        if chosen == Some(true) {
            self.notify_wait_lanes();
        }
    }

    /// Makes `letter` the second lane wait mode waits on, for both hands: the Practice panel's
    /// *And on*.
    fn set_second_wait_lane(&mut self, letter: Letter) {
        if self.edit_lanes(|lanes| lanes.set_second_wait(letter)) == Some(true) {
            self.notify_wait_lanes();
        }
    }

    /// Wait mode waits for both hands, on two lanes, or for one: the Practice panel's *Both
    /// hands*.
    fn toggle_both_hands(&mut self) {
        let Some(both) = (self.loaded.as_ref()).map(|l| !l.lanes.both_hands()) else {
            return;
        };
        self.edit_lanes(|lanes| lanes.set_both_hands(both));
        let first = (self.loaded.as_ref()).and_then(|l| l.lanes.wait());
        match first {
            Some(lane) if !both => self.notify(say_with(
                "notice-wait-one-hand",
                &[("lane", lane.to_string().into())],
            )),
            _ => self.notify_wait_lanes(),
        }
    }

    /// Says which lanes the song waits on: one, or two for both hands.
    fn notify_wait_lanes(&mut self) {
        let Some(loaded) = &self.loaded else {
            return;
        };
        let notice = match loaded.lanes.waits() {
            [Some(lane), Some(second)] => say_with(
                "notice-wait-lanes",
                &[
                    ("lane", lane.to_string().into()),
                    ("second", second.to_string().into()),
                ],
            ),
            [Some(lane), None] => {
                say_with("notice-wait-lane", &[("lane", lane.to_string().into())])
            }
            [None, _] => say("notice-wait-no-lane"),
        };
        self.notify(notice);
    }

    /// Each lane's hourglass, by its letter's place ([`Overlay::lane_wait`]): while wait mode is
    /// on, lit on the wait lane and dim on the others that can wait; empty while it is off.
    fn lane_waits(&self) -> Vec<Option<bool>> {
        let Some(loaded) = self.loaded.as_ref().filter(|_| self.practice.wait) else {
            return Vec::new();
        };
        Letter::ALL
            .iter()
            .map(|&letter| {
                loaded
                    .lanes
                    .can_wait(letter)
                    .then(|| loaded.lanes.is_wait(letter))
            })
            .collect()
    }

    /// The keys wait mode waits for, for the screen to light on the wait lane.
    ///
    /// **Fed from here alone.** The lane is the wait lane while wait mode is on; the keys awaited
    /// and struck are the player's while the song stands waiting at a point (as sent, so
    /// transposed as the keyboard is), none otherwise; the pulse runs on the frame's time, a
    /// little under once a second.
    fn awaited(&self) -> Awaited {
        let waits = self
            .loaded
            .as_ref()
            .filter(|_| self.practice.wait)
            .map_or([None; 2], |loaded| loaded.lanes.waits())
            .map(|letter| letter.map(|letter| letter.index() as u8));
        let [lane, second] = waits;
        let waiting = self
            .audio
            .as_ref()
            .map(AudioOutput::shared)
            .filter(|shared| shared.song.load(Ordering::Acquire) == self.song_number)
            .and_then(pm_audio::Shared::awaited)
            .filter(|_| lane.is_some());
        // A screenshot has no song waiting: `--awaited` draws one, at the pulse's height.
        #[cfg(feature = "midi")]
        if waiting.is_none() && lane.is_some() && self.screenshot_awaited.0 != 0 {
            let (keys, struck) = self.screenshot_awaited;
            return Awaited {
                lane,
                keys: (keys, 0),
                struck: (struck & keys, 0),
                pulse: 1.0,
                ..Awaited::default()
            };
        }
        let Some(at) = waiting else {
            return Awaited {
                lane,
                ..Awaited::default()
            };
        };
        static EPOCH: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
        let epoch = *EPOCH.get_or_init(|| self.frame_at);
        let seconds = self.frame_at.saturating_duration_since(epoch).as_secs_f32();
        Awaited {
            lane,
            second,
            hands: at.hands,
            others: 0,
            keys: (at.keys, at.drums),
            struck: (at.struck_keys, at.struck_drums),
            also: at.also,
            bent: at.bent,
            pulse: 0.5 - 0.5 * (seconds * std::f32::consts::TAU * WAIT_PULSE_HZ).cos(),
        }
    }

    /// Gives every lane a box in the layout, a new one halving the largest box of the stage as it
    /// is now, and takes out the boxes of lanes there are not ([`Lanes::sync_layout`]).
    fn sync_layout(&mut self) {
        if self.loaded.is_none() {
            return;
        }
        let (w, h) = self.stage_size();
        // A compact screen keeps one layout in landscape terms, turned on a stage taller than
        // wide ([`App::compact_layout`]).
        let size = if self.compact() && h > w {
            (h, w)
        } else {
            (w, h)
        };
        if let Some(loaded) = &mut self.loaded {
            loaded.lanes.sync_layout(size);
        }
    }

    /// How far ahead a compact screen shows: as far as its shortest lane keeps its notes tall
    /// ([`pm_machine_core::compact::lookahead_for`]), All parts' one lane the whole stage; `None`
    /// on the whole layout, which shows [`Screen::LOOKAHEAD_US`].
    fn compact_lookahead(&self) -> Option<u64> {
        let layout = self.compact_layout()?;
        let loaded = self.loaded.as_ref()?;
        let stage = self.stage();
        let shortest = if loaded.every() {
            stage.h
        } else {
            layout
                .rects(stage, |letter| loaded.lanes.shown(letter), Screen::BOX_GAP)
                .iter()
                .map(|(_, rect)| rect.h)
                .fold(stage.h, f32::min)
        };
        Some(pm_machine_core::compact::lookahead_for(
            shortest / self.scale.px.max(1.0),
        ))
    }

    /// The layout the Stage stands in on a compact screen: the first three lanes by letter, the
    /// rest kept but not shown, turned on a stage taller than wide; `None` on a
    /// whole screen, which shows the lanes' own.
    fn compact_layout(&self) -> Option<Layout> {
        if !self.compact() {
            return None;
        }
        let loaded = self.loaded.as_ref()?;
        Some(compact_layout(&loaded.lanes, self.stage()))
    }

    /// The shapes the lanes a compact screen shows can stand in ([`Layout::shapes`]), in
    /// landscape terms, the lanes in the order the shape now has them.
    fn compact_shapes(&self) -> Vec<Layout> {
        self.loaded
            .as_ref()
            .map_or_else(Vec::new, |loaded| compact_shapes(&loaded.lanes))
    }

    /// Changes the lanes with `change`, then [`App::lanes_changed`]; `None` with no song.
    /// Compact, a lane the change makes starts unfolded.
    fn edit_lanes<T>(&mut self, change: impl FnOnce(&mut Lanes) -> T) -> Option<T> {
        let lanes = &mut self.loaded.as_mut()?.lanes;
        let before: Vec<Letter> = lanes.iter().map(|(letter, _)| letter).collect();
        let out = change(lanes);
        let made: Vec<Letter> = lanes
            .iter()
            .map(|(letter, _)| letter)
            .filter(|letter| !before.contains(letter))
            .collect();
        if self.compact() {
            for letter in made {
                self.unfold_lane(letter);
            }
        }
        self.lanes_changed();
        Some(out)
    }

    /// The number key: `part` off its lane, or back on the lane it was last on, else on a new
    /// one ([`Lanes::toggle`]). Puts the cursor on it.
    fn toggle_on_lane(&mut self, part: usize) {
        let Some(loaded) = &mut self.loaded else {
            return;
        };
        if part >= loaded.parts.parts.len() {
            return self.notify(say_with("lanes-no-part", &[("part", (part + 1).into())]));
        }
        loaded.cursor = Some(part);
        let was_on = loaded.lanes.part_lane(part).is_some();
        if self.edit_lanes(|lanes| lanes.toggle(part)) == Some(false) && !was_on {
            self.notify(say_with(
                "lanes-at-most",
                &[("count", self.lane_max().into())],
            ));
        }
    }

    /// Puts `part` alone on a new lane ([`Lanes::put_on_new`]), saying why when refused, and the
    /// cursor on it.
    fn put_on_new_lane(&mut self, part: usize) {
        if let Some(loaded) = &mut self.loaded
            && part < loaded.parts.parts.len()
        {
            loaded.cursor = Some(part);
        }
        if let Some(Err(why)) = self.edit_lanes(|lanes| lanes.put_on_new(part)) {
            self.notify(refusal(why, part, self.lane_max()));
        }
    }

    /// Puts `part` on the next lane of notes, or with `back` the one before ([`Lanes::step`]),
    /// and the cursor on it.
    fn step_lane(&mut self, part: usize, back: bool) {
        if let Some(loaded) = &mut self.loaded
            && part < loaded.parts.parts.len()
        {
            loaded.cursor = Some(part);
        }
        self.edit_lanes(|lanes| lanes.step(part, back));
    }

    /// What a number key, or Enter on the cursor, does to `part`.
    fn part_action(&mut self, part: usize, action: PartAction) {
        match action {
            PartAction::OnLane => self.toggle_on_lane(part),
            PartAction::NextLane => self.step_lane(part, false),
            PartAction::NewLane => self.put_on_new_lane(part),
            PartAction::Mute => self.toggle_muted(part),
            PartAction::Solo => self.toggle_solo(part),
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

    /// `0`: every part off its lane; the lanes of chords and lyrics stay.
    fn clear_lanes(&mut self) {
        self.edit_lanes(|lanes| {
            for part in 0..lanes.parts() {
                lanes.put(part, None);
            }
        });
    }

    /// Closes the list open over the Lanes or the Parts panel, and a lane's menu on the Stage.
    fn close_lists(&mut self) {
        self.band_lane = None;
        self.lanes_list = None;
        self.lane_menu = None;
        self.parts_list = None;
        self.list_scroll = 0.0;
    }

    /// The Lanes panel's *Arrange*: starts arranging the lanes on the Stage, or ends it. It needs
    /// two lanes shown; All parts gives way to the Stage, and a panel lying over the Stage closes,
    /// since Arrange is done on it.
    fn toggle_arranging(&mut self) {
        // The Lanes sheet's button in its place is *Shape*, which hangs the list of shapes.
        if self.compact() {
            self.list_scroll = 0.0;
            self.shapes_open = !self.shapes_open;
            return;
        }
        if self.arrange.is_some() {
            return self.end_arranging();
        }
        let Some(loaded) = &self.loaded else {
            return;
        };
        if loaded.shown_letters().len() < 2 {
            return self.notify(say("lanes-arrange-two"));
        }
        if loaded.every() {
            self.set_every(false);
        }
        self.close_lists();
        self.parts_color_open = None;
        self.arrange = Some(Arrange::default());
    }

    /// Ends arranging, with its list of shapes and any lane being dragged.
    fn end_arranging(&mut self) {
        self.arrange = None;
        self.shapes_open = false;
        if matches!(self.stage_drag, Some(StageDrag::Lane(_))) {
            self.stage_drag = None;
        }
    }

    /// Ends arranging once there is nothing to arrange: fewer than two lanes shown, All parts, or
    /// no song.
    fn settle_arranging(&mut self) {
        let can = self
            .loaded
            .as_ref()
            .is_some_and(|l| !l.every() && l.shown_letters().len() >= 2);
        if self.arrange.is_some() && (!can || self.compact()) {
            self.end_arranging();
        }
    }

    /// The divider near `(x, y)`, in the stage's own pixels, while the lanes stand in boxes: what
    /// a press there drags.
    fn divider_at(&self, x: f32, y: f32) -> Option<usize> {
        // A compact screen's lanes stand in shapes only, with nothing to drag.
        if self.compact() {
            return None;
        }
        let loaded = self.loaded.as_ref().filter(|l| !l.every())?;
        let area = self.screen.layout_area()?;
        loaded.divider_at(area, (x, y), self.scale.pt(Screen::DIVIDER_SLOP))
    }

    /// Which way the divider the pointer at `(x, y)`, in the window's pixels, is over or drags
    /// splits, for [`StageCursor`]: one being dragged, else one a press there would drag, on the
    /// stage and off its panels, frame and lists. `None` while arranging or browsing. While it
    /// controls another app, the remote's Stage's.
    fn stage_cursor(&self, (x, y): (f32, f32)) -> Option<Split> {
        if self.controlling.is_some() {
            return self.remote_divider((x, y));
        }
        if self.browsing || self.arrange.is_some() {
            return None;
        }
        let area = self.screen.layout_area()?;
        let loaded = self.loaded.as_ref()?;
        if let Some(StageDrag::Divider(id)) = self.stage_drag {
            return loaded.divider_split(area, id);
        }
        if self.list_open() {
            return None;
        }
        let frame = self.song_frame();
        let stage = frame.stage;
        let over = pm_display::ui::inside(stage, x, y)
            && frame.hit(x, y).is_none()
            && !frame.covers(x, y)
            && !self.on_panel(&frame, x, y);
        let id = over
            .then(|| self.divider_at(x - stage.x, y - stage.y))
            .flatten()?;
        loaded.divider_split(area, id)
    }

    /// Whether a press at `(x, y)` on the Stage, in its own pixels, is one [`App::stage_press`]
    /// takes: anywhere while arranging, else on a divider.
    fn stage_grabs(&self, x: f32, y: f32) -> bool {
        self.arrange.is_some() || self.divider_at(x, y).is_some()
    }

    /// A press on the Stage at `(x, y)`, in its own pixels: while arranging, Arrange's bar or a
    /// lane to drag, and nothing else; else a divider to drag. Whether it took the press.
    fn stage_press(&mut self, x: f32, y: f32) -> bool {
        if let Some(arrange) = &mut self.arrange {
            match self.screen.arrange_hit(x, y) {
                Some(ArrangeHit::Done) => self.end_arranging(),
                Some(ArrangeHit::Shapes) => {
                    self.close_lists();
                    self.shapes_open = true;
                }
                Some(ArrangeHit::Lane(letter)) => {
                    arrange.dragging = Some((letter, (x, y)));
                    arrange.target = None;
                    self.stage_drag = Some(StageDrag::Lane(letter));
                }
                None => {}
            }
            return true;
        }
        if let Some(id) = self.divider_at(x, y) {
            self.stage_drag = Some(StageDrag::Divider(id));
            return true;
        }
        false
    }

    /// The pointer moved to `(x, y)`, in the window's pixels, while a press on the Stage drags: a
    /// divider follows it, or a lane's badge does, lighting where it would land.
    fn drag_stage(&mut self, (x, y): (f32, f32)) {
        let (Some(drag), Some(area)) = (self.stage_drag, self.screen.layout_area()) else {
            return;
        };
        let stage = self.stage();
        let at = (x - stage.x, y - stage.y);
        match drag {
            StageDrag::Divider(id) => {
                if let Some(loaded) = &mut self.loaded {
                    loaded.drag_divider(id, at, area);
                }
            }
            StageDrag::Lane(letter) => {
                let target = self
                    .loaded
                    .as_ref()
                    .and_then(|l| l.drop_target(letter, area, at));
                if let Some(arrange) = &mut self.arrange {
                    arrange.dragging = Some((letter, at));
                    arrange.target = target;
                }
            }
        }
    }

    /// The press dragging on the Stage lifted: a lane dragged lands where it was lit, if anywhere.
    fn end_stage_drag(&mut self) {
        let Some(StageDrag::Lane(letter)) = self.stage_drag.take() else {
            return;
        };
        let target = self.arrange.as_mut().and_then(|arrange| {
            arrange.dragging = None;
            arrange.target.take()
        });
        if let (Some(target), Some(loaded)) = (target, &mut self.loaded) {
            loaded.drop_lane(letter, target);
        }
    }

    /// Arrange's list of shapes, hung under its *Shapes* in `frame`, while it is open: a small
    /// picture and the name of each shape for the lanes shown, the one they stand in checked.
    fn shapes_list(&self, frame: &SongFrame) -> Option<ListPopup<ShapesHit>> {
        if self.compact() {
            return self.compact_shapes_list(frame);
        }
        if !self.shapes_open || self.arrange.is_none() {
            return None;
        }
        let loaded = self.loaded.as_ref()?;
        let stage = frame.stage;
        let button = self.screen.arrange_button(ArrangeHit::Shapes)?;
        let anchor = FRect::new(stage.x + button.x, stage.y + button.y, button.w, button.h);
        let area = self
            .screen
            .layout_area()
            .unwrap_or(FRect::new(0.0, 0.0, stage.w, stage.h));
        let aspect = area.w / area.h.max(1.0);
        let (shapes, current) = loaded.shapes();
        let items: Vec<ListItem<ShapesHit>> = shapes
            .iter()
            .enumerate()
            .map(|(i, shape)| {
                ListItem::item(shape.name(words::locale()), ShapesHit::Pick(i))
                    .lead(Lead::Shape(shape_picture(shape, aspect)))
                    .checked(current == Some(i))
            })
            .collect();
        Some(ListPopup::new(
            &self.text,
            self.scale,
            anchor,
            stage,
            &items,
            ShapesHit::Close,
            self.list_scroll,
        ))
    }

    /// The list of shapes hung from the Lanes sheet's *Shape* button on a compact screen, each
    /// drawn and named as the Stage would show it, the one the lanes stand in checked; `None` unless it is
    /// open. Its items are the shapes' places in [`App::compact_shapes`].
    fn compact_shapes_list(&self, frame: &SongFrame) -> Option<ListPopup<ShapesHit>> {
        if !self.shapes_open {
            return None;
        }
        let sheet = self.lanes_panel(frame)?;
        let anchor = sheet.shape_button?;
        let tall = frame.stage.h > frame.stage.w;
        let current = self.loaded.as_ref()?.lanes.layout();
        let items: Vec<ListItem<ShapesHit>> = self
            .compact_shapes()
            .iter()
            .enumerate()
            .map(|(index, shape)| {
                let shown = if tall { shape.turned() } else { shape.clone() };
                ListItem::item(shown.name(words::locale()), ShapesHit::Pick(index))
                    .lead(Lead::Shape(shown.picture()))
                    .checked(shape.same_shape(current))
            })
            .collect();
        let within = FRect::new(
            sheet.panel.rect.x,
            frame.body.y,
            sheet.panel.rect.w,
            frame.body.h,
        );
        Some(ListPopup::new(
            &self.text,
            self.scale,
            anchor,
            within,
            &items,
            ShapesHit::Close,
            self.list_scroll,
        ))
    }

    /// Stands the lanes in the shape at `index` of Arrange's list, closes the list and ends
    /// arranging, as *Done* does: a right-click or a long press on a shape, once it is the one.
    fn pick_shape(&mut self, index: usize) {
        self.try_shape(index);
        self.end_arranging();
    }

    /// Stands the lanes in the shape at `index` of Arrange's list, leaving the list open: a click
    /// on a shape, to try one after another and see each on the Stage.
    fn try_shape(&mut self, index: usize) {
        if self.compact() {
            if let Some(shape) = self.compact_shapes().into_iter().nth(index) {
                self.edit_lanes(|lanes| lanes.set_layout(shape));
            }
            return;
        }
        let size = self.stage_size();
        if let Some(loaded) = &mut self.loaded {
            let (shapes, _) = loaded.shapes();
            if let Some(shape) = shapes.into_iter().nth(index) {
                loaded.set_shape(shape, size);
            }
        }
    }

    /// Whether the finger down came down on Arrange's list of shapes.
    fn pressed_on_shapes(&self) -> bool {
        let frame = self.song_frame();
        self.touch
            .zip(self.shapes_list(&frame))
            .is_some_and(|(press, shapes)| {
                let (x, y) = press.start;
                shapes.covers(x, y)
            })
    }

    /// Scrolls Arrange's list of shapes by `pixels`, down when positive.
    fn scroll_shapes(&mut self, pixels: f32) {
        let frame = self.song_frame();
        let most = self
            .shapes_list(&frame)
            .map_or(0.0, |list| list.max_scroll());
        self.list_scroll = (self.list_scroll + pixels).clamp(0.0, most);
    }

    /// Turns All parts on or off. Its notes are always colored by part, whatever the Colors
    /// chosen for the lanes played, so that choice is left as it is.
    fn set_every(&mut self, every: bool) {
        if let Some(loaded) = &mut self.loaded {
            loaded.set_every(every);
        }
        // A lane of lyrics shows the words only off All parts, so the lyrics row may come or go.
        self.refresh_lyrics();
        self.settle_arranging();
    }

    /// A finger held down at `(x, y)`, in pixels, long enough to be a long press: on a shape in
    /// Arrange's list, on Show every part, on the slim panel's button, and on a part's lane chip
    /// it is the right-click there, and on the Lanes or the All parts button in the title row it
    /// clears or restores panels and All parts (same as Ctrl+Tab).
    /// Whether it acted, so lifting the finger clicks nothing.
    fn long_press(&mut self, (x, y): (f32, f32)) -> bool {
        if self.browsing || self.list_open() || self.loaded.is_none() {
            return false;
        }
        let frame = self.song_frame();
        if let Some(ShapesHit::Pick(index)) = self.shapes_list(&frame).and_then(|l| l.hit(x, y)) {
            self.pick_shape(index);
            return true;
        }
        // A finger held on a row of the parts band soloes its part, as a right-click there does.
        if let Some(part) = self.band_hit(&frame, x, y) {
            self.band_solo(part);
            return true;
        }
        // The panel takes the press where it lies, as a right-click there does, so a press on a
        // part's row never reaches the screen under it.
        if self.keys_page.is_none()
            && self.views_menu.is_none()
            && self.songs.favorites_menu.is_none()
            && let Some(parts) = self.parts_panel(&frame)
            && parts.covers(x, y)
        {
            match parts.hit(x, y) {
                Some(PartsHit::More(part)) => {
                    self.toggle_solo(part);
                    return true;
                }
                Some(PartsHit::Solo(part)) => {
                    self.toggle_solo_family(part);
                    return true;
                }
                Some(PartsHit::Mute(part)) => {
                    self.toggle_muted_family(part);
                    return true;
                }
                Some(PartsHit::Number(part)) => {
                    self.close_lists();
                    let color_was = self.parts_color_open.take().map(|s| s.part);
                    self.open_color_picker(part, color_was);
                    return true;
                }
                // A part's lane chip: the part alone on a new lane, as a right-click does.
                Some(hit @ PartsHit::Lane(_)) => {
                    self.parts_right_click(hit);
                    return true;
                }
                _ => return false,
            }
        }
        if self.keys_page.is_none()
            && self.views_menu.is_none()
            && self.songs.favorites_menu.is_none()
            && let Some(lanes) = self.lanes_panel(&frame)
            && lanes.covers(x, y)
        {
            return lanes
                .hit(x, y)
                .is_some_and(|hit| self.lanes_right_click(hit));
        }
        if self.keys_page.is_none()
            && self.views_menu.is_none()
            && self.songs.favorites_menu.is_none()
            && let Some(side) = self.side_panel(&frame)
            && side.covers(x, y)
        {
            return side.hit(x, y).is_some_and(|hit| self.side_right_click(hit));
        }
        match frame.hit(x, y) {
            Some(hit) => self.frame_right_click(hit),
            None => self.stage_long_press(&frame, (x, y)),
        }
    }

    /// A right-click, or a long press, on the title row's `hit`: on Lanes or on All parts it clears
    /// the screen of panels and All parts, or restores them, as Ctrl+Tab does, so a touch screen
    /// can have the whole Stage and back. Whether it acted.
    fn frame_right_click(&mut self, hit: FrameHit) -> bool {
        if !clears_stage(hit) {
            return false;
        }
        self.finish_lane_naming(true);
        self.clear_stage();
        true
    }

    /// A long press at `(x, y)`, in the window's pixels, on the Stage: on a lane, it opens the
    /// lane's menu, as a right-click does. Whether it acted.
    fn stage_long_press(&mut self, frame: &SongFrame, (x, y): (f32, f32)) -> bool {
        if self.lane_menu.is_some()
            || self.keys_page.is_some()
            || self.views_menu.is_some()
            || self.songs.favorites_menu.is_some()
            || self.menu_open
            || self.arrange.is_some()
            || self.shapes_list(frame).is_some()
            || frame.covers(x, y)
            || self.on_panel(frame, x, y)
            || !pm_display::ui::inside(frame.stage, x, y)
        {
            return false;
        }
        let stage = frame.stage;
        let Some(letter) = self
            .screen
            .lane_area_hit(x - stage.x, y - stage.y)
            .and_then(|lane| Letter::from_index(usize::from(lane)))
        else {
            return false;
        };
        self.finish_lane_naming(true);
        self.open_lane_menu(letter, (x, y));
        true
    }

    /// Mutes or unmutes `part`.
    fn set_muted(&mut self, part: usize, muted: bool) {
        let Some(slot) = self.loaded.as_mut().and_then(|l| l.muted.get_mut(part)) else {
            return;
        };
        *slot = muted;
        self.lanes_changed();
    }

    /// Solos or unsolos `part`.
    fn set_solo(&mut self, part: usize, solo: bool) {
        let Some(slot) = self.loaded.as_mut().and_then(|l| l.solo.get_mut(part)) else {
            return;
        };
        *slot = solo;
        self.lanes_changed();
    }

    fn toggle_solo(&mut self, part: usize) {
        let solo = self.loaded.as_ref().and_then(|l| l.solo.get(part).copied());
        if let Some(solo) = solo {
            self.set_solo(part, !solo);
        }
    }

    fn toggle_solo_family(&mut self, part: usize) {
        if let Some(loaded) = &mut self.loaded {
            loaded.toggle_solo_family(part);
        }
        self.lanes_changed();
    }

    /// Mutes or unmutes every part in `part`'s instrument family. Right-click on its Mute.
    fn toggle_muted_family(&mut self, part: usize) {
        if let Some(loaded) = &mut self.loaded {
            loaded.toggle_muted_family(part);
        }
        self.lanes_changed();
    }

    /// Ctrl+0: every part's own Solo off; a soloed lane stays soloed.
    fn unsolo_all(&mut self) {
        if let Some(loaded) = &mut self.loaded {
            loaded.solo.fill(false);
        }
        self.lanes_changed();
    }

    /// Tells the audio thread which parts are silent: the muted ones and those on a lane the
    /// player plays, and while a part is soloed, every part not soloed and the notes in no part.
    fn sync_mutes(&self) {
        if let (Some(loaded), Some(audio)) = (&self.loaded, &self.audio) {
            // A row of the parts band held down: its part sounds alone, whatever is switched,
            // and nothing of it is kept.
            let held = self
                .band_press
                .filter(|p| p.held && p.part < loaded.parts.parts.len())
                .map(|p| p.part);
            if let Some(part) = held {
                let count = loaded.parts.parts.len();
                let solo: Vec<bool> = (0..count).map(|i| i == part).collect();
                pm_machine_core::audio::set_mutes(
                    &audio.shared().mutes,
                    (&vec![false; count], &solo),
                    |_| true,
                );
            } else {
                set_mutes(&audio.shared().mutes, loaded);
            }
        }
    }

    fn toggle_muted(&mut self, part: usize) {
        let muted = self
            .loaded
            .as_ref()
            .and_then(|l| l.muted.get(part).copied());
        if let Some(muted) = muted {
            self.set_muted(part, !muted);
        }
    }

    /// Mutes or unmutes the drums of `track`, in every part. Left-click on its pad.
    fn toggle_drum_muted(&mut self, track: DrumTrack) {
        if let Some(loaded) = &mut self.loaded {
            loaded.drum_muted[track as usize] ^= true;
        }
        self.sync_mutes();
    }

    /// Solos or unsolos the drums of `track`. Right-click on its pad.
    fn toggle_drum_solo(&mut self, track: DrumTrack) {
        if let Some(loaded) = &mut self.loaded {
            loaded.drum_solo[track as usize] ^= true;
        }
        self.sync_mutes();
    }

    /// The song as the screen lays it out, without what only changes the drawing (lyrics, keys
    /// held): for finding what is where.
    fn layout_shown(&self) -> Option<Shown<'_>> {
        let loaded = self.loaded.as_ref()?;
        Some(loaded.shown(
            &self.practice,
            None,
            (
                self.scheme,
                self.soft_colors,
                self.note_strength,
                self.dim_sounding,
                (self.bends, self.bend_join),
                self.chord_note_colors,
                self.staff_note_colors,
                self.chord_bass,
            ),
            (0, 0),
            // A family's grid is laid out as it draws, from where each box was drawn.
            (self.drums_always, false),
            (
                self.note_names,
                self.repeated_names,
                self.neck_names,
                (self.staff_names, self.staff_durations),
                self.auto_fit,
            ),
        ))
    }

    /// The drum track whose pad is at `x`, `y` in a frame `size`, when a row of drum pads is shown.
    fn pad_hit(&self, size: (f32, f32), x: f32, y: f32) -> Option<DrumTrack> {
        let shown = self.layout_shown()?;
        let (now_us, _) = self.shown_position;
        self.screen.pad_hit(&self.text, size, shown, now_us, (x, y))
    }

    /// Whether removing lane `letter` asks for a second click first: it has parts on it, or it
    /// shows chords or lyrics, whose settings would go with it. An empty lane of notes goes at
    /// once.
    fn lane_remove_asks(&self, letter: Letter) -> bool {
        let Some(loaded) = &self.loaded else {
            return false;
        };
        loaded.lanes.lane(letter).is_some_and(|lane| {
            lane.shows != LaneShows::Notes || !loaded.lanes.parts_on(letter).is_empty()
        })
    }

    /// The lane whose Remove lane waits for the second click that confirms it.
    fn lane_remove_armed(&self) -> Option<Letter> {
        self.lane_remove_asked
            .filter(|(_, at)| at.elapsed() < RESET_CONFIRM_FOR)
            .map(|(letter, _)| letter)
    }

    /// Whether Reset waits for the second click that confirms it.
    fn reset_armed(&self) -> bool {
        self.reset_asked
            .is_some_and(|at| at.elapsed() < RESET_CONFIRM_FOR)
    }

    /// Puts every part back as the song opened (see [`Loaded::reset`]), on the second ask within
    /// [`RESET_CONFIRM_FOR`]; the first only asks for it, lighting the button.
    fn reset_parts(&mut self) {
        if self.loaded.is_none() {
            return;
        }
        if !self.reset_armed() {
            self.reset_asked = Some(Instant::now());
            self.notify(say_hint("parts-reset-confirm", "parts-reset-confirm-touch"));
            return;
        }
        self.reset_asked = None;
        let Some(loaded) = &mut self.loaded else {
            return;
        };
        loaded.reset();
        self.cleared_stage = None;
        self.close_lists();
        self.sync_part_colors();
        self.lanes_changed();
        self.notify(say("parts-reset"));
    }

    /// Opens the song again with its notes grouped as `grouping` says, its curated parts or one
    /// per channel, and carries on where it was: the position, playing or paused, the loop and
    /// the transpose, as a SoundFont change keeps them. Only a song with curated parts switches;
    /// one already grouped so is left playing.
    fn set_grouping(&mut self, grouping: Grouping) {
        let Some(curation) = self.loaded.as_ref().and_then(|l| l.curation.as_ref()) else {
            return;
        };
        if curation.grouping == grouping {
            return;
        }
        let (midi, entry) = (Arc::clone(&curation.midi), Arc::clone(&curation.entry));
        match Loaded::curated(midi, entry, grouping) {
            Ok(loaded) => {
                let (now, playing) = self.position();
                let kept = (
                    self.practice.loop_a,
                    self.practice.loop_b,
                    self.practice.transpose,
                );
                self.show(loaded, self.title.clone(), self.artist.clone());
                self.carry_on(kept, now, playing);
                self.notify(say(match grouping {
                    Grouping::Curated => "parts-curated",
                    Grouping::ByChannel => "parts-by-channel",
                }));
            }
            Err(e) => {
                tracing::warn!(title = self.title, "cannot regroup: {e}");
                self.notify(say_with(
                    "parts-cannot-switch",
                    &[("error", e.to_string().into())],
                ));
            }
        }
    }

    /// Brings a song just shown again to where it was: its loop (`kept.0` to `kept.1`) and
    /// transpose (`kept.2`), at `now_us`, playing on when `playing`.
    fn carry_on(&mut self, kept: (Option<u64>, Option<u64>, i8), now_us: u64, playing: bool) {
        (
            self.practice.loop_a,
            self.practice.loop_b,
            self.practice.transpose,
        ) = kept;
        if self.practice.transpose != 0 {
            self.refit_screen();
        }
        let end = self.loaded.as_ref().map_or(0, |l| l.song.duration_us);
        for command in carry_on_commands(&self.practice, now_us.min(end), playing) {
            self.send(command);
        }
    }

    /// Switches a song with curated parts to the other grouping: see [`App::set_grouping`].
    fn toggle_grouping(&mut self) {
        match self.loaded.as_ref().and_then(Loaded::grouping) {
            Some(Grouping::Curated) => self.set_grouping(Grouping::ByChannel),
            Some(Grouping::ByChannel) => self.set_grouping(Grouping::Curated),
            None => self.notify(say("parts-loose-by-channel")),
        }
    }

    fn unmute_all(&mut self) {
        let count = self.loaded.as_ref().map_or(0, |l| l.muted.len());
        for part in 0..count {
            self.set_muted(part, false);
        }
    }

    /// Position and whether it is playing, for the song shown.
    fn position(&mut self) -> (u64, bool) {
        let Some(audio) = &self.audio else {
            return (self.device.paused_at_us().unwrap_or(0), false);
        };
        let shared = audio.shared();
        if shared.song.load(Ordering::Acquire) != self.song_number {
            return (0, false);
        }
        let playing = shared.playing.load(Ordering::Acquire);
        let reported = shared.position_us.load(Ordering::Acquire);
        // During a count-in the song waits: nothing to carry forward.
        let moving = playing && shared.counting_in.load(Ordering::Acquire) == 0;
        // Stopped at a wait point, the notes run on to it, as heard, and stop there.
        self.clock
            .hold(shared.waiting.load(Ordering::Acquire).then_some(reported));
        // What is shown is what is heard: behind the reports by the lag the audio measures and
        // the person's note timing, which is less than none (ahead) for a picture shown late.
        let heard_lag = shared.heard_lag_us.load(Ordering::Relaxed) as i64;
        let behind = heard_lag + i64::from(self.note_timing_ms) * 1_000;
        // Wait mode allows for a later note timing as for the lag: a player in time strikes then.
        shared.strikes_later_us.store(
            u64::from(self.note_timing_ms.max(0).unsigned_abs()) * 1_000,
            Ordering::Relaxed,
        );
        let now = self
            .clock
            .now_at(reported, moving, self.practice.speed, behind, self.frame_at);
        self.shown_position = (now, playing);
        (now, playing)
    }

    /// Sends an order to the player. While the output is gone, a seek moves where the song waits
    /// and the rest is dropped: the settings are kept here and sent again when it opens.
    fn send(&mut self, command: Command) {
        match (&mut self.audio, command) {
            (Some(audio), command) => {
                audio.send(command);
            }
            (None, Command::Seek(position_us)) => {
                let end = self.loaded.as_ref().map_or(0, |l| l.song.duration_us);
                self.device.seek(position_us.min(end));
            }
            (None, _) => {}
        }
    }

    /// Opens the audio output and brings it to where the app is: the synthesizer from the
    /// SoundFont loaded, the practice aids, and the song shown with its mutes, loop, transpose
    /// and position; with the `midi` feature, MIDI follows the new output.
    fn open_audio(&mut self) -> Result<(), String> {
        #[cfg(not(feature = "midi"))]
        let mut audio = AudioOutput::open().map_err(|e| e.to_string())?;
        // MIDI out keeps the audio output's clock, so it starts with it, and takes the queues of
        // every output opened after.
        #[cfg(feature = "midi")]
        let mut audio = {
            let (audio, queues) = AudioOutput::open_with_midi().map_err(|e| e.to_string())?;
            match &mut self.midi {
                Some(midi) => midi.replace_queues(queues),
                None => {
                    let choices = self.midi_choices.clone();
                    self.midi = Some(midi::MidiState::start(queues, choices));
                }
            }
            audio
        };
        if let Some(soundfont) = &self.soundfont
            && let Err(e) = audio.set_soundfont(soundfont)
        {
            let problem = say_with("bank-refused", &[("error", e.to_string().into())]);
            if !self.problems.contains(&problem) {
                self.problems.push(problem);
            }
        }
        let song = self.loaded.as_ref().map(|loaded| {
            set_mutes(&audio.shared().mutes, loaded);
            SongPlace {
                song: Arc::clone(&loaded.song),
                parts: Arc::clone(&loaded.parts),
                number: self.song_number,
                position_us: self.device.paused_at_us().unwrap_or(0),
            }
        });
        #[cfg(feature = "midi")]
        let to_midi = self.midi.as_ref().is_some_and(midi::MidiState::to_port);
        #[cfg(not(feature = "midi"))]
        let to_midi = false;
        for command in restore_commands(&self.practice, song, to_midi) {
            audio.send(command);
        }
        self.background_audio.set(audio.shared_handle());
        self.audio = Some(audio);
        self.send_wait();
        Ok(())
    }

    /// Opens the audio output again after it was lost; returns whether it opened.
    fn reopen_audio(&mut self) -> bool {
        match self.open_audio() {
            Ok(()) => {
                tracing::info!("audio output open again");
                let notice = self.device.reopened();
                self.notify(notice);
                true
            }
            Err(e) => {
                tracing::warn!("audio output still not open: {e}");
                let notice = self.device.still_lost(&e);
                self.notify(notice);
                false
            }
        }
    }

    /// Drops an output whose stream ended with `reason`, keeping where the song was, and opens
    /// another at once on what is now the default device, playing on if it was playing: a device
    /// that changed (headphones connected or gone) is the new default by the time the old stream
    /// reports it. If none opens, the song waits for the next Play.
    fn lose_audio(&mut self, reason: &str) {
        let (now, playing) = self.position();
        if let Some(mut audio) = self.audio.take() {
            audio.collect_retired();
        }
        // The player that sent the song to a MIDI port is gone; end what it left sounding.
        #[cfg(feature = "midi")]
        if let Some(midi) = &self.midi {
            midi.notes_off();
        }
        let notice = self.device.stopped(reason, now);
        match self.open_audio() {
            Ok(()) => {
                tracing::info!("audio output open again on the default device");
                let notice = self.device.reopened();
                self.notify(notice);
                if playing {
                    self.send(Command::Play);
                }
            }
            Err(e) => {
                tracing::warn!("audio output not open again: {e}");
                self.device.still_lost(&e);
                self.notify(notice);
            }
        }
    }

    /// Whether the song's lyrics are drawn as things stand: as the View panel's switch (**L**)
    /// says, and on the stage whenever a lane of lyrics is shown, which draws them there.
    fn lyrics_on(&self) -> bool {
        self.lyrics_shown
            || self.loaded.as_ref().is_some_and(|l| {
                !l.every()
                    && l.lanes
                        .lyrics_lane()
                        .and_then(|letter| l.lanes.lane(letter))
                        .is_some_and(|lane| !lane.hidden)
            })
    }

    /// The row the screen keeps for the lyrics, after what draws them changed: none while they
    /// sit at the foot of a compact screen ([`App::lyrics_at_foot`]), where the frame keeps a
    /// strip for them instead.
    fn refresh_lyrics(&mut self) {
        let chords = self.lyric_chord_marks().is_some();
        let font = (self.lyrics_on() && !self.lyrics_at_foot()).then_some(&self.lyric_text);
        self.screen.set_lyrics(font, chords, self.lyrics_two_lines);
    }

    /// Whether the lyrics sit at the foot of the screen, over the bar or beside it: on a compact
    /// screen, where the View sheet's *Lyrics at* says the bottom.
    fn lyrics_at_foot(&self) -> bool {
        self.compact() && self.settings.display.lyrics_position() == LyricsPosition::Bottom
    }

    /// The height of the lyrics' strip at the foot of a compact screen, in pixels, when one is
    /// kept: the lyrics at the foot ([`App::lyrics_at_foot`]), on, the song having some, and not
    /// on a lane of their own (`lyrics_have_lane`, which draws them there).
    fn lyrics_foot(&self, lyrics_have_lane: bool) -> Option<f32> {
        let shown = self.lyrics_at_foot()
            && self.lyrics_on()
            && !lyrics_have_lane
            && self.loaded.as_ref().is_some_and(Loaded::has_lyrics);
        shown.then(|| {
            pm_display::lyrics::row_height(
                &self.lyric_text,
                self.lyric_chord_marks().is_some(),
                self.lyrics_two_lines,
            )
        })
    }

    /// Puts the lyrics' strip at the top or the bottom of a compact screen (the View sheet),
    /// remembered.
    fn set_lyrics_position(&mut self, position: LyricsPosition) {
        self.remember(|s| s.display.set_lyrics_position(position));
        self.refresh_lyrics();
        self.notify(say(match position {
            LyricsPosition::Top => "notice-lyrics-top",
            LyricsPosition::Bottom => "notice-lyrics-bottom",
        }));
    }

    /// The chords drawn over the lyrics, by time: the song's chart, or the chords found in its
    /// chord part, as the View panel says; `None` with none to draw.
    fn lyric_chord_marks(&self) -> Option<&[pm_song::ChordMark]> {
        let loaded = self.loaded.as_ref()?;
        let marks = match self.lyric_chords {
            LyricChords::Off => return None,
            LyricChords::Chart => loaded.song.chord_marks.as_slice(),
            LyricChords::Part => self
                .screen
                .part_chord_marks(self.screen.chord_part(loaded.chord_part)?),
        };
        (!marks.is_empty()).then_some(marks)
    }

    /// How lyrics are drawn, if they are.
    fn lyrics_view(&self) -> Option<LyricsView<'_>> {
        self.lyrics_on().then_some(LyricsView {
            font: &self.lyric_text,
            chords: self.lyric_chord_marks(),
            two_lines: self.lyrics_two_lines,
            sheet: self.lyrics_sheet(),
            capo: self.lyrics_capo(),
            written: self.lyric_chords == LyricChords::Chart,
        })
    }

    /// The capo of the lyrics' lane; none with no such lane.
    fn lyrics_capo(&self) -> pm_display::LaneCapo {
        (self.loaded.as_ref())
            .and_then(|l| l.lanes.lane(l.lanes.lyrics_lane()?))
            .map(|lane| lane.capo)
            .unwrap_or_default()
    }

    /// How the lyrics' lane is drawn as a sheet, when it is set to be one.
    fn lyrics_sheet(&self) -> Option<pm_display::SheetView<'_>> {
        let lanes = &self.loaded.as_ref()?.lanes;
        let lane = lanes.lane(lanes.lyrics_lane()?)?;
        (lane.drawn == pm_display::LaneInstrument::Sheet).then(|| pm_display::SheetView {
            look: pm_display::SheetLook {
                from: lane.from,
                capo: lane.capo,
                plain: lane.simplify == pm_display::LaneSimplify::On,
            },
            size: self.sheet_size,
            font: self.sheet_text.get_or_init(|| {
                let pt = TEXT_PT * SHEET_SCALE * self.sheet_size.share();
                pm_display::text::even(pt * self.scale.px)
            }),
        })
    }

    /// Fits the screen's keyboard to the song as transposed now.
    fn refit_screen(&mut self) {
        if let Some(loaded) = &self.loaded {
            self.screen = Screen::for_song(&loaded.song, &loaded.parts, self.practice.transpose);
            self.refresh_lyrics();
        }
    }

    /// The keys held on a MIDI instrument, one bit per key: outside its drum channel, and on it.
    fn held(&self) -> (u128, u128) {
        #[cfg(feature = "midi")]
        if let Some(midi) = &self.midi {
            return midi.held();
        }
        #[cfg(feature = "midi")]
        return self.screenshot_held;
        #[cfg(not(feature = "midi"))]
        (0, 0)
    }

    /// Follows the MIDI ports: falls back to the built-in synthesizer and back, with notices.
    #[cfg(feature = "midi")]
    fn poll_midi(&mut self) {
        let Some(midi) = &mut self.midi else {
            return;
        };
        let changes = midi.poll();
        let input = midi.input_open();
        if let Some(command) = changes.command {
            self.send(command);
        }
        for notice in changes.notices {
            self.notify(notice);
        }
        if input != self.wait_input_was {
            self.wait_input_was = input;
            self.wait_input_changed(input);
        }
    }

    /// The MIDI input came or went: wait mode waits only while one is connected. A song standing
    /// at a wait point when it goes is paused, with a notice, rather than left waiting for keys
    /// that cannot come, or playing on past them.
    #[cfg(feature = "midi")]
    fn wait_input_changed(&mut self, input: bool) {
        let waiting = self.audio.as_ref().is_some_and(|audio| {
            let shared = audio.shared();
            shared.song.load(Ordering::Acquire) == self.song_number
                && shared.waiting.load(Ordering::Acquire)
        });
        if !input && waiting {
            self.send(Command::Pause);
            self.notify(say("notice-wait-input-lost"));
        }
        self.send_wait();
    }

    /// Shows the packages folder in the system's file manager (F10, on either screen), made first
    /// if it is not there, as KaraokeMachine's F10 does. A failure is said where the person looks:
    /// the song list's line, or the song screen's notice.
    ///
    /// On the event loop rather than KaraokeMachine's thread: the opener (`start`, `open`,
    /// `xdg-open`) hands the folder over and returns at once, and audio plays on its own thread.
    fn open_packages_folder(&mut self) {
        let Some(dir) = self.songs.packages_dir.clone() else {
            return self.say_failure(say("folder-none"));
        };
        let opened = std::fs::create_dir_all(&dir).and_then(|()| sm_osopen::open(&dir));
        match opened {
            Ok(()) => tracing::debug!(folder = %dir.display(), "opened the packages folder"),
            Err(error) => {
                tracing::warn!(folder = %dir.display(), %error, "cannot open the packages folder");
                self.say_failure(say_with(
                    "folder-cannot-open",
                    &[
                        ("folder", dir.display().to_string().into()),
                        ("error", error.to_string().into()),
                    ],
                ));
            }
        }
    }

    /// Opens the admin page in the system's browser (F11, on either screen), as KaraokeMachine's
    /// F11 opens its remote, for whoever sits at the computer rather than holding a phone. At the
    /// loopback address, which the listener answers whichever reach is chosen and where the page
    /// asks no code. With *Playing from outside* off there is no page, and the failure line says
    /// so.
    ///
    /// SDL's opener, as the update offer's, rather than `sm-osopen`: it hands the address over and
    /// returns at once on every desktop, so the event loop never waits on a browser starting.
    fn open_admin_page(&mut self) {
        let Some(api) = &self.api else {
            return self.say_failure(say("api-page-off"));
        };
        let address = format!(
            "{}{}",
            pm_api::connect::loopback_url(api.port()),
            pm_api::page::PAGE_PATH
        );
        match sdl3::url::open_url(&address) {
            Ok(()) => tracing::debug!(address, "opened the admin page"),
            Err(error) => {
                tracing::warn!(address, %error, "cannot open the admin page");
                self.say_failure(say_with(
                    "api-page-cannot-open",
                    &[
                        ("address", address.into()),
                        ("error", error.to_string().into()),
                    ],
                ));
            }
        }
    }

    /// The Privacy row's Open: opens the policy in the device's browser, in the app's language.
    fn open_privacy_policy(&mut self) {
        let page = match words::locale() {
            sm_locale::Locale::BrazilianPortuguese => "PRIVACY.pt-BR.md",
            _ => "PRIVACY.md",
        };
        let address = format!("https://github.com/rrgmc/pianomachine/blob/master/docs/{page}");
        if let Err(error) = sdl3::url::open_url(&address) {
            tracing::warn!(address, %error, "cannot open the privacy policy");
            self.say_failure(say_with(
                "api-page-cannot-open",
                &[
                    ("address", address.into()),
                    ("error", error.to_string().into()),
                ],
            ));
        }
    }

    /// Says `why` something asked for failed: on the song list's line, or as the song screen's
    /// notice.
    fn say_failure(&mut self, why: String) {
        if self.browsing {
            self.songs.added = None;
            self.song_problem = Some(why);
        } else {
            self.notify(why);
        }
    }

    /// Shows `text` briefly in the middle of the song's screen.
    fn notify(&mut self, text: impl Into<String>) {
        self.notice = Some((text.into(), Instant::now()));
    }

    /// The list open to pick from, as the screen draws it: the languages over the MIDI ports.
    fn choices(&self) -> Option<pm_display::ChoiceList> {
        if let Some(scanner) = &self.scanner {
            return Some(scanner.view());
        }
        if let Some(card) = &self.api_card {
            return Some(card.clone());
        }
        if let Some(form) = &self.remote_form {
            return Some(form.view());
        }
        if let Some(list) = &self.language_list {
            return Some(list.view());
        }
        if let Some(list) = &self.library_list {
            return Some(list.view());
        }
        if self.songs_lists_shown()
            && let Some(list) = self.songs.choices()
        {
            return Some(list);
        }
        if let Some(menu) = &self.views_menu {
            let changed = self.changed_view().is_some();
            return Some(menu.view(&self.song_views, self.applied_view, changed));
        }
        #[cfg(feature = "midi")]
        if let Some(list) = &self.port_list {
            return Some(list.view());
        }
        None
    }

    /// The mouse wheel turned `steps` (up is positive) on either screen: an open list (the
    /// languages, Views, Settings or the MIDI ports) moves its selection, a line a step, as Up and
    /// Down do. Returns whether a list was open to take it; a view being renamed takes it and
    /// stays put.
    fn choices_wheel(&mut self, steps: isize) -> bool {
        if self.scanner.is_some() || self.api_card.is_some() {
            return true;
        }
        let by = -steps;
        if let Some(list) = &mut self.language_list {
            list.move_by(by);
            return true;
        }
        if self.library_list_wheel(steps) {
            return true;
        }
        if self.songs_lists_shown() && self.songs.choices_wheel(steps) {
            return true;
        }
        if self.views_menu.is_some() {
            let lines = self.view_lines().len();
            if let Some(menu) = &mut self.views_menu
                && !menu.renaming()
            {
                menu.move_by(by, lines);
            }
            return true;
        }
        #[cfg(feature = "midi")]
        if let Some(list) = &mut self.port_list {
            list.move_by(by);
            return true;
        }
        false
    }

    /// Opens the camera to read a share code, in place of the list that asked: or says why not.
    /// A folder's code it reads goes into the favorites folder kept as `into`, if one is named.
    fn open_scanner(&mut self, into: Option<String>) {
        self.views_menu = None;
        self.songs.favorites_menu = None;
        self.scan_into = into;
        match scan::Scanner::open() {
            Ok(scanner) => self.scanner = Some(scanner),
            Err(e) => {
                tracing::warn!("no camera to scan with: {e:?}");
                self.notify(scan::say_error(&e));
            }
        }
    }

    /// Once a frame while the camera is open: a link read is received as an opened one is (see
    /// `share`), and the camera closed.
    fn poll_scanner(&mut self) {
        let Some(scanner) = &mut self.scanner else {
            return;
        };
        match scanner.poll() {
            None => {}
            Some(scan::Ended::Refused) => {
                self.scanner = None;
                self.notify(say("scan-refused"));
            }
            Some(scan::Ended::Read(link)) => {
                self.scanner = None;
                let into = self.scan_into.take();
                if let Some(Some(opened)) = self.songs.take_link_into(&link, into.as_deref()) {
                    self.take_opened(opened);
                }
                self.heed();
            }
        }
    }

    /// A key pressed on either screen while the camera may be open: Esc, Enter or the scan's own
    /// list closing it. Returns whether the key was taken: the open camera takes every key.
    fn scanner_key(&mut self, key: Keycode) -> bool {
        if self.scanner.is_none() {
            return false;
        }
        if matches!(key, Keycode::Escape | Keycode::Return | Keycode::KpEnter) {
            self.scanner = None;
        }
        true
    }

    /// A left click while the camera is open, at `(x, y)` in the window's pixels, with `room` the
    /// song list's ([`App::songs_rect`]): Cancel, or outside, closes it. Returns whether the camera
    /// was open to take it.
    fn scanner_click(&mut self, room: FRect, x: f32, y: f32) -> bool {
        let Some(scanner) = &self.scanner else {
            return false;
        };
        let view = scanner.view();
        if matches!(
            self.choice_hit(&view, room, x, y),
            ChoiceHit::Item(_) | ChoiceHit::Outside
        ) {
            self.scanner = None;
        }
        true
    }

    /// A key pressed on either screen while the API's card may be open: Down selects New code and
    /// Up leaves it, Enter makes a new code while it is selected and else closes the card, as Esc
    /// does. Returns whether the key was taken: the open card takes every key.
    fn api_card_key(&mut self, key: Keycode) -> bool {
        use pm_machine_core::api_card::NEW_CODE;
        let Some(card) = &mut self.api_card else {
            return false;
        };
        match key {
            Keycode::Down => card.selected = NEW_CODE,
            Keycode::Up => card.selected = usize::MAX,
            Keycode::Return | Keycode::KpEnter | Keycode::Select if card.selected == NEW_CODE => {
                self.new_api_code();
            }
            Keycode::Escape | Keycode::Return | Keycode::KpEnter | Keycode::Select => {
                self.api_card = None;
            }
            _ => {}
        }
        true
    }

    /// A left click while the API's card is open, at `(x, y)` in the window's pixels, with `room`
    /// the song list's ([`App::songs_rect`]): outside closes it. Returns whether the card was open
    /// to take it.
    fn api_card_click(&mut self, room: FRect, x: f32, y: f32) -> bool {
        let Some(card) = &self.api_card else {
            return false;
        };
        match self.choice_hit(card, room, x, y) {
            ChoiceHit::Outside => self.api_card = None,
            ChoiceHit::Item(pm_machine_core::api_card::NEW_CODE) => self.new_api_code(),
            ChoiceHit::Item(_) | ChoiceHit::Inside => {}
        }
        true
    }

    /// The address card's New code: a new code made, kept and asked for from now on, a password
    /// the person chose dropped with it, the way back in when it is forgotten. Every browser and
    /// remote is asked again.
    fn new_api_code(&mut self) {
        let (code, _) = self.settings.api.new_code(pm_api::auth::new_code);
        self.settings.save();
        self.api_code = code;
        self.api_chosen = false;
        self.api_code_changed();
        self.notify(say("notice-api-new-code"));
    }

    /// Keeps `password`, chosen on the admin page, as what the home network is asked for: the
    /// page's `POST /admin/password`, whose server already asks for it.
    pub(crate) fn choose_api_password(&mut self, password: &str) {
        self.remember(|s| s.api.choose_password(password));
        self.api_code = password.to_owned();
        self.api_chosen = true;
        self.api_code_changed();
        self.notify(say("notice-api-password"));
    }

    /// After the code changed: the server asks for it, the remote's link carries it or, for a
    /// password, is gone, and an open card shows it.
    fn api_code_changed(&mut self) {
        if let Some(server) = &self.api {
            server.set_code(&self.api_code, self.api_chosen);
            if server.reach() == pm_api::Reach::HomeNetwork {
                (self.api_address, self.api_remote) =
                    home_addresses(server.port(), &self.api_code, self.api_chosen);
            }
        }
        if self.api_card.is_some() {
            self.open_api_card();
        }
    }

    /// What a click at `(x, y)` in the window's pixels hits of `view`, a list drawn over either
    /// screen, with `room` the song list's ([`App::songs_rect`]).
    fn choice_hit(&self, view: &ChoiceList, room: FRect, x: f32, y: f32) -> ChoiceHit {
        if self.browsing {
            let size = ((room.w, room.h), self.scale);
            pm_display::browser_choice_hit(&self.text, size, view, x - room.x, y - room.y)
        } else {
            let overlay = self.overlay();
            let stage = self.stage();
            self.screen
                .choice_hit(
                    &self.text,
                    (stage.w, stage.h),
                    &overlay,
                    x - stage.x,
                    y - stage.y,
                )
                .unwrap_or(ChoiceHit::Outside)
        }
    }

    /// A key pressed on either screen while the language list may be open, or Ctrl+L to open it.
    /// Returns whether the key was taken: the open list takes every key.
    fn language_key(&mut self, key: Keycode, keymod: Mod) -> bool {
        let ctrl = keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD);
        let shift = keymod.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD);
        if self.language_list.is_none() && key == Keycode::L && ctrl && shift {
            self.toggle_instrument_names();
            return true;
        }
        let Some(list) = &mut self.language_list else {
            if key == Keycode::L && ctrl {
                // Over everything: the keys sheet closes, and a port list waits beneath.
                self.keys_page = None;
                self.language_list =
                    Some(language::LanguageList::new(self.settings.locale.as_deref()));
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

    /// Says the General MIDI instrument names in the app's language, or back in their original
    /// English (Ctrl+Shift+L), and remembers it.
    fn toggle_instrument_names(&mut self) {
        let translate = !self.settings.display.translate_instruments;
        words::set_translate_instruments(translate);
        self.remember(|s| s.display.translate_instruments = translate);
        self.notify(say(if translate {
            "notice-instruments-translated"
        } else {
            "notice-instruments-original"
        }));
    }

    /// Starts the API, listening as `listening` says, and says whether it listens: off listens
    /// nowhere, and says no.
    ///
    /// A port in use is another PianoMachine holding it: the app says so and works without the
    /// API, as it does when the API was never asked for.
    fn start_api(&mut self, listening: Listening) -> bool {
        let reach = match listening {
            Listening::Off => return false,
            Listening::ThisDevice => pm_api::Reach::ThisDevice,
            Listening::HomeNetwork => pm_api::Reach::HomeNetwork,
        };
        if self.api.as_ref().is_some_and(|api| api.reach() == reach) {
            return true;
        }
        self.stop_api();
        let (machine, orders) = machine::Machine::new();
        match pm_api::Server::start(
            self.api_port,
            reach,
            &self.api_code,
            Arc::new(machine),
            Arc::clone(&self.live),
        ) {
            Ok(server) => {
                server.set_code(&self.api_code, self.api_chosen);
                (self.api_address, self.api_remote) = match reach {
                    pm_api::Reach::HomeNetwork => {
                        home_addresses(server.port(), &self.api_code, self.api_chosen)
                    }
                    pm_api::Reach::ThisDevice => (None, None),
                };
                // Found by a remote's list on the home network, with no QR code to read.
                if reach == pm_api::Reach::HomeNetwork {
                    self.api_advert =
                        pm_api::discover::Advert::start(&pm_api::discover::Announcement {
                            id: self.api_id.clone(),
                            name: pm_machine_core::device_name::device_name(),
                            version: env!("CARGO_PKG_VERSION").to_owned(),
                            port: server.port(),
                        });
                }
                self.orders = Some(orders);
                self.api = Some(server);
                true
            }
            Err(e) => {
                tracing::warn!(port = self.api_port, "the API is off: {e}");
                self.notify(say_with(
                    "notice-api-port-busy",
                    &[("port", self.api_port.into())],
                ));
                false
            }
        }
    }

    /// Stops listening, and forgets what was still to be asked of the main loop.
    fn stop_api(&mut self) {
        self.api_advert = None;
        self.api = None;
        self.orders = None;
        self.api_address = None;
        self.api_remote = None;
        self.api_card = None;
    }

    /// Who the API listens to now.
    fn listening(&self) -> Listening {
        match self.api.as_ref().map(pm_api::Server::reach) {
            None => Listening::Off,
            Some(pm_api::Reach::ThisDevice) => Listening::ThisDevice,
            Some(pm_api::Reach::HomeNetwork) => Listening::HomeNetwork,
        }
    }

    /// *Playing from outside* in Settings: listens as `listening` says, and remembers how it was
    /// left.
    ///
    /// A port in use leaves the setting off, so the choice shows what is true rather than what was
    /// asked for; `start_api` has already said why.
    fn choose_listening(&mut self, listening: Listening) {
        if listening == self.listening() {
            return;
        }
        let was_on = self.api.is_some();
        self.stop_api();
        let now = if self.start_api(listening) {
            listening
        } else {
            Listening::Off
        };
        self.remember(|s| s.api.choose(now));
        match now {
            Listening::ThisDevice => {
                self.notify(say_with(
                    "notice-api-this-device",
                    &[("port", self.api_port.into())],
                ));
            }
            Listening::HomeNetwork => {
                let address = self.api_address.clone().unwrap_or_default();
                self.notify(say_with(
                    "notice-api-home-network",
                    &[("address", address.into())],
                ));
            }
            Listening::Off if was_on => self.notify(say("notice-api-off")),
            Listening::Off => {}
        }
    }

    /// A television's From a phone: the card for the page, the API first turned to the home
    /// network where it is not, since the page is how a television is set up.
    fn open_page_card(&mut self) {
        if self.api_address.is_none() {
            self.choose_listening(Listening::HomeNetwork);
        }
        self.open_api_card();
    }

    /// Opens the card with the page's address, its QR code and the code, while the home network
    /// is listened to.
    fn open_api_card(&mut self) {
        self.api_card = self.api_address.as_deref().map(|address| {
            let remote = self.api_remote.as_ref();
            pm_machine_core::api_card::card(address, &self.api_code, self.api_chosen, remote)
        });
    }

    /// A left click while the language list is open, at `(x, y)` in the window's pixels, with
    /// `room` the song list's ([`App::songs_rect`]): a line chooses, outside closes it. Returns
    /// whether the list was open to take it.
    fn language_click(&mut self, room: FRect, x: f32, y: f32) -> bool {
        let Some(list) = &self.language_list else {
            return false;
        };
        let view = list.view();
        let hit = if self.browsing {
            let size = ((room.w, room.h), self.scale);
            pm_display::browser_choice_hit(&self.text, size, &view, x - room.x, y - room.y)
        } else {
            let overlay = self.overlay();
            let stage = self.stage();
            self.screen
                .choice_hit(
                    &self.text,
                    (stage.w, stage.h),
                    &overlay,
                    x - stage.x,
                    y - stage.y,
                )
                .unwrap_or(ChoiceHit::Outside)
        };
        match hit {
            ChoiceHit::Item(line) => self.pick_language(line),
            ChoiceHit::Outside => self.language_list = None,
            ChoiceHit::Inside => {}
        }
        true
    }

    /// Chooses line `line` of the language list, remembers it and closes the list. The app speaks
    /// it from the next frame, and says so in it.
    fn pick_language(&mut self, line: usize) {
        self.language_list = None;
        let Some(choice) = language::LanguageList::choice(line) else {
            return;
        };
        let tag = choice.map(|locale| locale.tag().to_owned());
        words::set_locale(words::chosen_or_system(tag.as_deref()));
        self.remember(|s| s.locale = tag);
        self.notify(say("language-chosen"));
    }

    /// Takes what a look for a newer release found: the song list offers it, and Check now's
    /// answer is a notice.
    fn poll_updates(&mut self) {
        let Some(found) = (self.updates.as_mut())
            .and_then(|updates| updates.poll(Instant::now(), &mut self.settings))
        else {
            return;
        };
        if let Some(text) = pm_machine_core::updates::take(found, &mut self.songs, self.browsing) {
            self.notify(text);
        }
    }

    /// Remembers a switch the person changed: `change` sets it in the settings, which are written.
    fn remember(&mut self, change: impl FnOnce(&mut Settings)) {
        change(&mut self.settings);
        self.settings.save();
    }

    /// Remembers where the window was left, so it opens there next time. Nothing is written when
    /// the rect has not changed.
    fn remember_window_rect(&mut self, rect: WindowRect) {
        if self.settings.display.window_rect() == rect {
            return;
        }
        tracing::info!(?rect, "remembering where the window was left");
        self.remember(|s| s.display.set_window_rect(rect));
    }

    /// Every problem to show: sound, packages, the last song that did not open.
    fn messages(&self) -> Vec<String> {
        let mut messages = self.problems.clone();
        messages.extend(self.banks.notice.iter().cloned());
        messages.extend(self.device.problem());
        messages.extend(self.song_problem.clone());
        messages
    }

    fn overlay(&self) -> Overlay {
        let (now, _) = self.shown_position;
        let parts = self
            .loaded
            .as_ref()
            .map_or_else(Vec::new, |loaded| loaded.part_lines(now, self.soft_colors));
        // The cursor's lane is framed while the Lanes or the Parts panel shows the cursor.
        let parts_cursor = self
            .loaded
            .as_ref()
            .filter(|_| matches!(self.panel, Some(PanelId::Parts | PanelId::Lanes)))
            .map(Loaded::focus);
        Overlay {
            help: self.keys_page.map(keys_sheet),
            color_guide: self.color_guide.then_some(ColorGuide {
                scheme: self.scheme,
                soft: self.soft_colors,
                locale: words::locale(),
            }),
            parts,
            parts_cursor,
            lyrics_cursor: false,
            chart_cursor: None,
            choices: self.choices(),
            locale: words::locale(),
            lane_names: self.lane_names_shown(),
            lane_naming: self
                .lane_naming
                .as_ref()
                .map(|(letter, _)| letter.index() as u8),
            lane_wait: self.lane_waits(),
            scale: self.scale,
        }
    }

    /// The notices over the song, top first, each with what its buttons do.
    fn notices(&self) -> Vec<(Notice, Vec<NoticeAction>)> {
        let mut notices: Vec<(Notice, Vec<NoticeAction>)> = self
            .problems
            .iter()
            .map(|problem| {
                (
                    Notice {
                        text: problem.clone(),
                        actions: Vec::new(),
                        problem: true,
                    },
                    Vec::new(),
                )
            })
            .collect();
        if let Some(problem) = self.device.problem() {
            notices.push((
                Notice {
                    text: problem,
                    actions: vec![say("notice-try-again")],
                    problem: true,
                },
                vec![NoticeAction::ReopenAudio],
            ));
        }
        let counting_in = self
            .audio
            .as_ref()
            .map_or(0, |a| a.shared().counting_in.load(Ordering::Acquire));
        if counting_in > 0 {
            notices.push((
                Notice {
                    text: say_with("status-count-in", &[("beat", counting_in.into())]),
                    ..Notice::default()
                },
                Vec::new(),
            ));
        }
        if let Some((notice, at)) = &self.notice
            && at.elapsed() < NOTICE_FOR
        {
            notices.push((
                Notice {
                    text: notice.clone(),
                    ..Notice::default()
                },
                Vec::new(),
            ));
        }
        notices
    }

    /// The MIDI ports' tags for the title row, each with whether a click on it lists ports, and
    /// whether a port is open.
    fn midi_tags(&self) -> (Vec<(String, bool)>, bool) {
        #[cfg(feature = "midi")]
        if let Some(midi) = &self.midi {
            let tags = midi
                .tags()
                .into_iter()
                .map(|(tag, direction)| (tag, direction.is_some()))
                .collect();
            return (tags, midi.to_port());
        }
        (Vec::new(), false)
    }

    /// The song screen's frame in the window as last seen: the title row, the bottom bar, the
    /// notices, and the stage between them.
    /// Takes the window's size and safe area from `canvas`, and lays the app out compact or whole
    /// as they now say ([`Fit::of`]): a window dragged across the line changes the layout while a
    /// song plays, keeping the song, the lanes and the time.
    fn set_frame(&mut self, canvas: &WindowCanvas) {
        let (w, h) = canvas.output_size().unwrap_or((1280, 720));
        self.frame_size = (w as f32, h as f32);
        self.safe = pm_machine_core::window::safe_area_pixels(canvas, self.faked_safe_area);
        let room = self.room();
        // A television is never compact: its window is always the whole layout's.
        let fit = if pm_machine_core::tv::is_tv() {
            Fit::Whole
        } else {
            Fit::of(&self.text, (room.w, room.h), self.scale)
        };
        if fit != self.fit {
            self.fit = fit;
            self.fit_changed();
        }
    }

    /// The window less its safe area, in pixels, where a compact screen lays out.
    fn room(&self) -> FRect {
        self.safe.room(self.frame_size)
    }

    /// Whether the app is laid out compact ([`Fit::Compact`]).
    fn compact(&self) -> bool {
        self.fit.is_compact()
    }

    /// The layout turned compact or whole: what is open over the notes closes but the panel,
    /// which becomes a sheet or a side panel; a compact screen has no Parts panel, so it shows
    /// the Lanes sheet, and no arranging. The lanes take the new cap ([`Lanes::set_max`]).
    fn fit_changed(&mut self) {
        self.menu_open = false;
        self.close_lists();
        self.parts_color_open = None;
        self.panel_scroll = 0.0;
        if self.compact() {
            self.end_arranging();
            if self.panel == Some(PanelId::Parts) {
                self.panel = Some(PanelId::Lanes);
            }
        } else {
            self.shapes_open = false;
        }
        let max = self.lane_max();
        if let Some(loaded) = &mut self.loaded {
            loaded.lanes.set_max(max);
        }
        self.unfold_compact_lanes();
        self.sync_layout();
        // The lyrics at the foot are the compact screen's: a larger window keeps them on top.
        self.refresh_lyrics();
    }

    /// On a compact screen, every lane's card in the Lanes sheet unfolded at first: a
    /// phone shows a lane's parts and settings without a tap more; its header folds it.
    fn unfold_compact_lanes(&mut self) {
        if !self.compact() {
            return;
        }
        if let Some(loaded) = &self.loaded {
            self.lanes_opened = loaded.lanes.iter().map(|(letter, _)| letter).collect();
        }
    }

    /// How many lanes the layout takes: three compact, six whole.
    fn lane_max(&self) -> usize {
        if self.compact() {
            COMPACT_LANES
        } else {
            Letter::COUNT
        }
    }

    /// The folding menu, laid out over `frame`, on a compact screen; `None` on a whole one.
    fn menu_layer(&self, frame: &SongFrame) -> Option<Layer<MenuHit>> {
        let button = frame.menu_button?;
        let every = self.loaded.as_ref().is_some_and(Loaded::every);
        let view = MenuView {
            open: self.menu_open,
            current: [
                Some(if every {
                    MenuItem::All
                } else {
                    MenuItem::Stage
                }),
                self.menu_panel(),
            ],
            title: &self.title,
            artist: self.artist.as_deref(),
            button,
            window: self.frame_size,
            safe: (self.safe.left, self.safe.top, self.safe.bottom),
            scale: self.scale,
            locale: words::locale(),
            page: self.api_address.is_some(),
            updates: self.updates.is_some(),
            about: true,
        };
        Some(menu::lay_out(&self.text, &view))
    }

    /// The menu's item for the panel open, lit in the menu.
    fn menu_panel(&self) -> Option<MenuItem> {
        match self.panel? {
            PanelId::Lanes | PanelId::Parts => Some(MenuItem::Lanes),
            _ => self.shown_sheet().map(MenuItem::Sheet),
        }
    }

    /// The menu's panel shown over the notes on a compact screen: the one picked in the menu, else
    /// the first of the panel open ([`sheet_panel`]); `None` with Lanes or none open.
    fn shown_sheet(&self) -> Option<Sheet> {
        let panel = self.panel?;
        if let Some(sheet) = self.sheet.filter(|&sheet| sheet_panel(sheet) == panel) {
            return Some(sheet);
        }
        match panel {
            PanelId::Practice => Some(Sheet::SpeedLoop),
            PanelId::View => Some(Sheet::View),
            PanelId::Settings => Some(Sheet::Sound),
            PanelId::Lanes | PanelId::Parts => None,
        }
    }

    /// A click on the folding menu's `hit`.
    fn menu_click(&mut self, hit: MenuHit) {
        match hit {
            MenuHit::Toggle => self.menu_open = !self.menu_open,
            MenuHit::Beside => self.menu_open = false,
            MenuHit::Inside => {}
            MenuHit::Item(item) => self.menu_item(item),
        }
    }

    /// A menu item chosen: it folds, and does what the title row's button would.
    fn menu_item(&mut self, item: MenuItem) {
        self.menu_open = false;
        match item {
            MenuItem::Songs => self.back_to_browser(),
            MenuItem::All => self.set_every(true),
            MenuItem::Stage => self.set_every(false),
            MenuItem::Lanes => self.toggle_panel(PanelId::Lanes),
            MenuItem::Page => self.open_api_card(),
            MenuItem::Sheet(sheet) => {
                let id = sheet_panel(sheet);
                if self.panel == Some(id) && self.shown_sheet() == Some(sheet) {
                    self.toggle_panel(id);
                } else {
                    if self.panel != Some(id) {
                        self.toggle_panel(id);
                    }
                    self.sheet = Some(sheet);
                    self.panel_scroll = 0.0;
                }
            }
        }
    }

    /// The frame laid out as the last frame drew it.
    fn song_frame(&self) -> SongFrame {
        self.song_frame_with(self.screen.lyrics_had_lane())
    }

    /// The frame laid out, the lyrics being on a lane of their own or not (`lyrics_have_lane`),
    /// which decides whether a compact screen keeps them a strip at its foot.
    fn song_frame_with(&self, lyrics_have_lane: bool) -> SongFrame {
        let (tags, connected) = self.midi_tags();
        let notices: Vec<Notice> = self.notices().into_iter().map(|(n, _)| n).collect();
        let (now_us, playing) = self.shown_position;
        let seek_timeline = self
            .seek_timeline
            .then(|| {
                let bins = SongFrame::seek_timeline_bins(self.frame_size.0, self.scale);
                self.loaded.as_ref().map(|l| {
                    self.screen
                        .combined_timeline(&l.song, &l.derived.played, bins)
                })
            })
            .flatten();
        let view = FrameView {
            title: &self.title,
            artist: self.artist.as_deref(),
            favorite: self
                .song_key
                .as_ref()
                .map(|key| self.songs.browser.is_favorite(key)),
            midi: &tags,
            midi_connected: connected,
            panel: self.panel,
            views: pm_machine_core::tv::is_tv(),
            page: self.api_address.is_some(),
            every: self.loaded.as_ref().is_some_and(Loaded::every),
            every_edge: true,
            band: self.band_wanted(),
            transport: Transport {
                playing,
                now_us,
                duration_us: self.loaded.as_ref().map_or(0, |l| l.song.duration_us),
                loop_a: self.practice.loop_a,
                loop_b: self.practice.loop_b,
                speed: self.practice.speed,
            },
            notices: &notices,
            locale: words::locale(),
            scale: self.scale,
            side: if self.compact() {
                None
            } else {
                self.side_width()
            },
            battery: self.battery.0,
            seek_timeline: seek_timeline.as_deref(),
            compact: self.compact().then(|| self.room()),
            lyrics_foot: self.lyrics_foot(lyrics_have_lane),
            parts_band: self.parts_band_rows(),
        };
        SongFrame::new(&self.text, &view, self.frame_size)
    }

    /// Where the notes fall in the window, in pixels: the stage of [`App::song_frame`].
    fn stage(&self) -> FRect {
        self.song_frame().stage
    }

    /// The stage's size, the size every hit test of the screen takes.
    fn stage_size(&self) -> (f32, f32) {
        let stage = self.stage();
        (stage.w, stage.h)
    }

    /// A click on the frame: the title row, the bottom bar or a notice's button, at `x` in the
    /// window's pixels.
    fn frame_click(&mut self, hit: FrameHit, frame: &SongFrame, x: f32) {
        match hit {
            FrameHit::Back => self.back_to_browser(),
            FrameHit::Panel(id) => self.toggle_panel(id),
            FrameHit::Views => self.open_views(),
            FrameHit::Page => self.open_api_card(),
            FrameHit::Every(on) => self.set_every(on),
            FrameHit::Band => self.band_click(),
            FrameHit::Midi(index) => self.midi_tag_click(index),
            FrameHit::Favorite => self.toggle_song_favorite(),
            FrameHit::Restart => self.control(ControlHit::Stop),
            FrameHit::PlayPause => self.control(ControlHit::PlayPause),
            FrameHit::Seek => self.control(ControlHit::Seek(frame.seek_at(x))),
            FrameHit::Loop => self.loop_button(),
            FrameHit::Speed => self.panel = Some(PanelId::Practice),
            FrameHit::Notice(notice, action) => {
                let actions = self.notices().into_iter().nth(notice).map(|(_, a)| a);
                if let Some(action) = actions.and_then(|a| a.into_iter().nth(action)) {
                    match action {
                        NoticeAction::ReopenAudio => {
                            self.reopen_audio();
                        }
                    }
                }
            }
        }
    }

    /// Marks the loop's start ([`ControlHit::LoopA`]) or its end where the song is: on the beat,
    /// or where the song stands with `exact`.
    fn mark_loop(&mut self, end: ControlHit, exact: bool) {
        let (now, playing) = self.position();
        let song = (self.loaded.as_ref())
            .filter(|_| !exact)
            .map(|l| Arc::clone(&l.song));
        if end == ControlHit::LoopA {
            let command = match song {
                Some(song) => self.practice.press_a(&song, now, playing),
                None => self.practice.set_a(now),
            };
            self.send(command);
            let a = self.practice.loop_a.unwrap_or(now);
            self.notify(say_hint_with(
                "notice-loop-a",
                "notice-loop-a-touch",
                &[("at", clock_time(a).into())],
            ));
            return;
        }
        let set = match song {
            Some(song) => self.practice.press_b(&song, now, playing),
            None => self.practice.set_b(now),
        };
        match set {
            LoopSet::Set(commands) => {
                for command in commands {
                    self.send(command);
                }
            }
            LoopSet::Refused(why) => self.notify(say(why)),
        }
    }

    /// The loop button: with no loop, it starts one here; with its start set, it ends it here;
    /// with a loop, it takes it away.
    fn loop_button(&mut self) {
        match (self.practice.loop_a, self.practice.loop_b) {
            (None, _) => self.control(ControlHit::LoopA),
            (Some(_), None) => self.control(ControlHit::LoopB),
            (Some(_), Some(_)) => self.control(ControlHit::ClearLoop),
        }
    }

    /// Opens panel `id` at the side, or closes it when it is open; one panel is open at a time.
    /// Parts opens scrolled to the part in focus, slim or whole as it was last.
    fn toggle_panel(&mut self, id: PanelId) {
        // A compact screen has no Parts panel: the Lanes sheet lists the parts.
        let id = if self.compact() && id == PanelId::Parts {
            PanelId::Lanes
        } else {
            id
        };
        let open = self.panel == Some(id);
        self.panel = if open { None } else { Some(id) };
        self.panel_scroll = 0.0;
        self.close_lists();
        if matches!(self.panel, Some(PanelId::Parts | PanelId::Lanes))
            && let Some(part) = self.loaded.as_ref().map(Loaded::focus)
        {
            self.show_part(part);
        }
    }

    /// Ctrl+Tab: clears everything except the lanes (any open side panel and All parts), saving
    /// what was closed so the next Ctrl+Tab restores it. When nothing is open, restores what the
    /// previous Ctrl+Tab closed; if none, opens the Lanes panel, as Tab does.
    fn clear_stage(&mut self) {
        let every = self.loaded.as_ref().is_some_and(Loaded::every);
        match ClearedStage::step(&mut self.cleared_stage, self.panel, every) {
            StageToggle::Clear => {
                self.panel = None;
                self.panel_scroll = 0.0;
                self.close_lists();
                self.parts_color_open = None;
                if every {
                    self.set_every(false);
                }
            }
            StageToggle::Restore(prev) => {
                if let Some(id) = prev.panel {
                    self.toggle_panel(id);
                }
                if prev.every {
                    self.set_every(true);
                }
            }
            StageToggle::OpenLanes => self.toggle_panel(PanelId::Lanes),
        }
    }

    /// The width of the panel open at the side, in a window as last seen.
    fn side_width(&self) -> Option<f32> {
        if self.side_open() {
            return Some(SidePanelLayout::width(self.scale, self.frame_size.0));
        }
        if self.panel == Some(PanelId::Lanes) && self.loaded.is_some() {
            return Some(LanesLayout::width(
                self.scale,
                self.lanes_slim,
                self.frame_size.0,
            ));
        }
        if self.panel != Some(PanelId::Parts) || self.loaded.is_none() {
            return None;
        }
        let lines = self.parts_lines();
        let lanes = self.lane_choices();
        let chord_part = self.chord_part_choice();
        let body_h =
            self.frame_size.1 - SongFrame::title_h(self.scale) - SongFrame::bar_h(self.scale);
        let width = PartsLayout::width_for(
            self.scale,
            (self.frame_size.0, body_h),
            &self.parts_view(&lines, &lanes, chord_part.as_ref()),
        );
        Some(width)
    }

    /// Whether Practice, View or Settings is open at the side.
    fn side_open(&self) -> bool {
        matches!(
            self.panel,
            Some(PanelId::Practice | PanelId::View | PanelId::Settings)
        )
    }

    /// What the panels show.
    fn panel_state(&self) -> PanelState {
        let (now_us, playing) = self.shown_position;
        let controls = self
            .loaded
            .as_ref()
            .map_or_else(Controls::default, |loaded| Controls {
                chord_name_colors: self.chord_name_colors,
                part_timelines: self.timelines,
                wait_input: self.wait_input(),
                ..controls(
                    &self.practice,
                    (
                        self.lyrics_shown,
                        self.note_names,
                        self.repeated_names,
                        self.neck_names,
                        (self.staff_names, self.staff_durations),
                        self.auto_fit,
                    ),
                    (self.lyric_chords, self.roll_chords, self.beat_lines),
                    self.drums_always,
                    (
                        self.scheme,
                        self.soft_colors,
                        self.note_strength,
                        self.dim_sounding,
                        (self.bends, self.bend_join),
                        self.chord_note_colors,
                        self.staff_note_colors,
                        self.chord_bass,
                    ),
                    (now_us, playing),
                    loaded,
                )
            });
        #[cfg(feature = "midi")]
        let midi = Some(
            self.midi
                .as_ref()
                .map(midi::MidiState::panel_settings)
                .unwrap_or_default(),
        );
        #[cfg(not(feature = "midi"))]
        let midi = None;
        PanelState {
            controls,
            has_chord_part: self
                .loaded
                .as_ref()
                .is_some_and(|l| self.screen.chord_part(l.chord_part).is_some()),
            color_guide: true,
            by_channel: self
                .loaded
                .as_ref()
                .and_then(Loaded::grouping)
                .map(|g| g == Grouping::ByChannel),
            click_volume: self.practice.click_volume,
            lyrics_two_lines: self.lyrics_two_lines,
            sheet_size: self.sheet_size,
            lyrics_position: self
                .compact()
                .then(|| self.settings.display.lyrics_position()),
            last_chord: self.last_chord,
            hit_line: self.hit_line,
            staff_line: self.staff_line,
            every_grid: self.every_grid,
            grid_speed: self.grid_speed,
            grid_drums: self.grid_drums,
            seek_timeline: self.seek_timeline,
            played_chord: self.played_chord_setting(),
            input_keyboard: self.input_keyboard_setting(),
            screen_on: SCREEN_ON_CHOICE.then_some(self.screen_on),
            bank: self.banks.name.clone(),
            note_timing_ms: self.note_timing_ms,
            bank_status: self.banks.status(),
            bank_choices: self.bank_choices(),
            midi,
            language: words::locale().endonym().to_owned(),
            translate_instruments: self.settings.display.translate_instruments,
            views_folder: self.views_folder().map(|f| views::short_path(&f)),
            views_folder_choice: VIEWS_FOLDER_CHOICE,
            api: Some(ApiRows {
                listening: self.listening(),
                address: self.api_address.clone(),
            }),
            song_library: (self.settings.library.as_ref()).map(|library| library.name.clone()),
            updates: (self.updates.as_ref()).map(|updates| pm_display::UpdateRows {
                auto: self.settings.updates.auto,
                status: pm_machine_core::updates::status(updates),
            }),
            privacy: self.updates.is_none(),
            samples: self.songs.samples_installed(),
            folded: self.settings.display.folded_sections(),
            wait_lanes: self.lane_waits(),
            both_hands: (self.loaded.as_ref()).is_some_and(|l| l.lanes.both_hands()),
            second_wait: (self.loaded.as_ref()).and_then(|l| l.lanes.second_wait()),
        }
    }

    /// The side panel open, laid out in `frame`; `None` with none open.
    fn side_panel(&self, frame: &SongFrame) -> Option<SidePanelLayout> {
        let id = self.panel.filter(|_| self.side_open())?;
        if self.compact() {
            let sheet = self.shown_sheet()?;
            let title = MenuItem::Sheet(sheet).words(words::locale());
            return Some(SidePanelLayout::sheet(
                &self.text,
                (self.scale, words::locale()),
                frame.body,
                (sheet, &title),
                &self.panel_state(),
                self.panel_scroll,
            ));
        }
        Some(SidePanelLayout::new(
            &self.text,
            (self.scale, words::locale()),
            frame.body,
            id,
            &self.panel_state(),
            self.panel_scroll,
        ))
    }

    /// Scrolls the panel open at the side down by `pixels`, held to its rows.
    fn scroll_panel(&mut self, pixels: f32) {
        let frame = self.song_frame();
        let most = if let Some(side) = self.side_panel(&frame) {
            side.max_scroll()
        } else if let Some(parts) = self.parts_panel(&frame) {
            parts.max_scroll()
        } else if let Some(lanes) = self.lanes_panel(&frame) {
            lanes.max_scroll()
        } else {
            0.0
        };
        self.panel_scroll = (self.panel_scroll + pixels).clamp(0.0, most);
    }

    /// Whether `(x, y)`, in the window's pixels, is on the panel open at the side.
    fn on_panel(&self, frame: &SongFrame, x: f32, y: f32) -> bool {
        self.side_panel(frame).is_some_and(|p| p.covers(x, y))
            || self.parts_panel(frame).is_some_and(|p| p.covers(x, y))
            || self.lanes_panel(frame).is_some_and(|p| p.covers(x, y))
    }

    /// The Parts panel's view of the parts as they are at `now_us`.
    fn parts_lines(&self) -> Vec<PartLine> {
        let (now, _) = self.shown_position;
        let mut lines = self
            .loaded
            .as_ref()
            .map_or_else(Vec::new, |loaded| loaded.part_lines(now, self.soft_colors));
        // A part whose notes fall somewhere other than its lane has its chip struck.
        let off: Vec<bool> = (0..lines.len())
            .map(|part| self.screen.off_lane(&lines, part))
            .collect();
        for (line, off) in lines.iter_mut().zip(off) {
            line.off_lane = off;
        }
        if let Some(line) = self
            .marked_chord_part()
            .and_then(|part| lines.get_mut(part))
        {
            line.chords = true;
        }
        lines
    }

    /// The chord part the Parts panel marks: while the lyrics, the lanes or a lane of chords take
    /// its chords, or the player chose it; otherwise a mark would say nothing that is on the
    /// screen.
    fn marked_chord_part(&self) -> Option<usize> {
        let loaded = self.loaded.as_ref()?;
        let used = loaded.chord_part.is_some()
            || self.lyric_chords == LyricChords::Part
            || self.roll_chords == RollChords::Part
            || loaded
                .derived
                .by_letter
                .types
                .contains(&LaneType::ChordPart);
        used.then(|| self.screen.chord_part(loaded.chord_part))
            .flatten()
    }

    /// The lanes as the Lanes panel shows them, a lane being named showing what is typed.
    fn lane_lines(&self) -> Vec<LaneLine> {
        let Some(loaded) = &self.loaded else {
            return Vec::new();
        };
        loaded
            .lanes
            .iter()
            .map(|(letter, lane)| {
                let naming = self.lane_naming.as_ref().filter(|(l, _)| *l == letter);
                LaneLine {
                    letter,
                    name: naming.map_or_else(|| lane.name.clone(), |(_, text)| text.clone()),
                    default_name: loaded.lane_default_name(letter),
                    naming: naming.is_some(),
                    shows: lane.shows,
                    // A sheet of a song with no chart has its chords detected instead.
                    from: if lane.shows == LaneShows::Lyrics && lane.from == ChordsFrom::Chart {
                        loaded.chords_from()
                    } else {
                        lane.from
                    },
                    drawn: lane.drawn,
                    bass: lane.bass,
                    clef: lane.clef,
                    capo: lane.capo,
                    drums: lane.drums,
                    simplify: lane.simplify,
                    wait: (self.practice.wait && loaded.lanes.can_wait(letter))
                        .then(|| loaded.lanes.is_wait(letter)),
                    i_play: lane.i_play,
                    solo: lane.solo,
                    hidden: lane.hidden,
                    parts: loaded.lanes.parts_on(letter),
                }
            })
            .collect()
    }

    /// The lanes as the Parts panel's lane chips list them.
    fn lane_choices(&self) -> Vec<LaneChoice> {
        let locale = words::locale();
        self.lane_lines()
            .iter()
            .map(|lane| lane.choice(locale))
            .collect()
    }

    /// The song's chord part as the Parts panel offers it: Auto and the part it finds, then every
    /// part that names chords (and the part chosen, if it names none); `None` for a song with no
    /// part that names chords and none chosen.
    fn chord_part_choice(&self) -> Option<ChordPartChoice> {
        let loaded = self.loaded.as_ref()?;
        let label = self.chord_part_label()?;
        let name = |part: usize| {
            loaded
                .parts
                .parts
                .get(part)
                .map(|p| format!("{} {}", part + 1, words::instrument_name(&p.name)))
        };
        let mut parts = self.screen.chord_parts();
        if let Some(chosen) = loaded.chord_part
            && !parts.contains(&chosen)
        {
            parts.push(chosen);
            parts.sort_unstable();
        }
        let auto = match self.screen.chord_part(None).and_then(name) {
            Some(part) => say_with("settings-chord-part-auto", &[("part", part.into())]),
            None => say("settings-chord-part-none"),
        };
        let mut choices = vec![(None, auto)];
        choices.extend(
            parts
                .into_iter()
                .filter_map(|part| Some((Some(part), name(part)?))),
        );
        Some(ChordPartChoice {
            label,
            choices,
            chosen: loaded.chord_part,
        })
    }

    /// The Parts panel's view of `lines`, its lane chips listing `lanes` and its chord part
    /// row offering `chord_part`.
    fn parts_view<'a>(
        &'a self,
        lines: &'a [PartLine],
        lanes: &'a [LaneChoice],
        chord_part: Option<&'a ChordPartChoice>,
    ) -> PartsView<'a> {
        let loaded = self.loaded.as_ref();
        PartsView {
            parts: lines,
            lanes,
            free: loaded.and_then(|l| l.lanes.free()),
            cursor: loaded.map(Loaded::focus),
            reset_armed: self.reset_armed(),
            chord_part,
            list: self.parts_list,
            list_scroll: self.list_scroll,
            color_open: self.parts_color_open.and_then(|state| {
                let loaded = loaded?;
                let color = *loaded.part_colors().get(state.part)?;
                let custom = loaded
                    .part_color
                    .get(state.part)
                    .copied()
                    .flatten()
                    .is_some();
                Some(ColorOpen {
                    part: state.part,
                    hue: state.hue,
                    sat: state.sat,
                    val: state.val,
                    color,
                    custom,
                })
            }),
            timelines: self.timelines.then(|| {
                let (now, _) = self.shown_position;
                (self.screen.timelines(), self.screen.progress(now))
            }),
            slim: self.parts_slim,
            scheme: self.scheme,
        }
    }

    /// The Parts panel laid out in `frame`, when it is open.
    fn parts_panel(&self, frame: &SongFrame) -> Option<PartsLayout> {
        if self.panel != Some(PanelId::Parts) || self.loaded.is_none() || self.compact() {
            return None;
        }
        let lines = self.parts_lines();
        let lanes = self.lane_choices();
        let chord_part = self.chord_part_choice();
        Some(PartsLayout::new(
            &self.text,
            (self.scale, words::locale()),
            frame.body,
            &self.parts_view(&lines, &lanes, chord_part.as_ref()),
            self.panel_scroll,
        ))
    }

    /// Opens `list` over the Parts panel, or closes it when it was the one open (`was`).
    fn open_parts_list(&mut self, list: PartsList, was: Option<PartsList>) {
        self.shapes_open = false;
        self.list_scroll = 0.0;
        self.parts_list = (was != Some(list)).then_some(list);
    }

    /// Opens `list` over the Lanes panel, or closes it when it was the one open (`was`).
    fn open_lanes_list(&mut self, list: LanesList, was: Option<LanesList>) {
        self.shapes_open = false;
        self.list_scroll = 0.0;
        self.lanes_list = (was != Some(list)).then_some(list);
    }

    /// A click on the Parts panel's `hit`, at window pixels `(wx, wy)` inside `parts`.
    fn parts_click(&mut self, hit: PartsHit, parts: &PartsLayout, (wx, wy): (f32, f32)) {
        // A list asks one question and takes one answer, so every click closes it, its own
        // items included; the button that opened it opens it again only when it was closed.
        let list_was = self.parts_list.take();
        // The color picker stays open while dragging the field/hue bar or clicking presets/Default
        // so the player sees the color change live; any other click closes it.
        if !matches!(
            hit,
            PartsHit::ColorField(_) | PartsHit::ColorHue(_) | PartsHit::ColorPick { .. }
        ) {
            self.parts_color_open = None;
        }
        match hit {
            PartsHit::Close => self.panel = None,
            PartsHit::ColorsOpen => self.open_parts_list(PartsList::Colors, list_was),
            PartsHit::Scheme(scheme) => self.control(ControlHit::Scheme(scheme)),
            PartsHit::Slim => {
                self.parts_slim = !self.parts_slim;
                let slim = self.parts_slim;
                self.remember(|s| s.display.parts_slim = slim);
            }
            PartsHit::Solo(part) => self.toggle_solo(part),
            PartsHit::Mute(part) => self.toggle_muted(part),
            PartsHit::More(part) => self.open_parts_list(PartsList::More(part), list_was),
            PartsHit::Lane(part) => self.open_parts_list(PartsList::PartLane(part), list_was),
            PartsHit::PutPart { part, on } => {
                self.put_part(part, on);
                if let Some(loaded) = &mut self.loaded {
                    loaded.pick(part);
                }
            }
            PartsHit::ChordPartOpen => self.open_parts_list(PartsList::ChordPart, list_was),
            PartsHit::ChordPart(part) => self.set_chord_part(part),
            PartsHit::ListClose | PartsHit::ColorClose => {}
            PartsHit::Number(part) => {
                self.spotlight = Some((Spotlit::part(part), Instant::now()));
                if let Some(loaded) = &mut self.loaded {
                    loaded.pick(part);
                }
            }
            PartsHit::ColorField(part) => {
                if let Some((sat, val)) = parts.color_field_at(wx, wy) {
                    self.pick_color_field(part, sat, val, true);
                }
            }
            PartsHit::ColorHue(part) => {
                if let Some(hue) = parts.color_hue_at(wx) {
                    self.pick_color_hue(part, hue, true);
                }
            }
            PartsHit::ColorPick { part, color } => self.set_part_color(part, color),
            PartsHit::Select(part) => {
                if let Some(loaded) = &mut self.loaded {
                    loaded.pick(part);
                }
            }
            PartsHit::Reset => self.reset_parts(),
        }
    }

    /// A right-click on the Parts panel's `hit`: on a part's lane chip, puts it alone on a new
    /// lane; on a part's number, opens its color picker; on a part's Solo or Mute button, solos
    /// or unsolos, or mutes or unmutes, every part in the same instrument family; on the slim
    /// panel's button, toggles Solo.
    fn parts_right_click(&mut self, hit: PartsHit) {
        self.close_lists();
        let color_was = self.parts_color_open.take().map(|s| s.part);
        if self.loaded.is_none() {
            return;
        }
        match hit {
            PartsHit::Lane(part) => self.put_on_new_lane(part),
            PartsHit::Number(part) => self.open_color_picker(part, color_was),
            // The "⋯" a row of the slim panel ends in: Solo is otherwise two clicks away, behind
            // the list it opens.
            PartsHit::More(part) => self.toggle_solo(part),
            PartsHit::Solo(part) => self.toggle_solo_family(part),
            PartsHit::Mute(part) => self.toggle_muted_family(part),
            _ => {}
        }
    }

    /// The Lanes panel laid out in `frame`, when it is open.
    fn lanes_panel(&self, frame: &SongFrame) -> Option<LanesLayout> {
        if self.panel != Some(PanelId::Lanes) {
            return None;
        }
        self.with_lanes_view(|view| self.lay_lanes_panel(frame, view))
    }

    /// `f` given the Lanes panel's view of the song's lanes and parts; `None` with no song.
    fn with_lanes_view<R>(&self, f: impl FnOnce(&LanesView) -> R) -> Option<R> {
        let loaded = self.loaded.as_ref()?;
        let lines = self.parts_lines();
        let lanes = self.lane_lines();
        let chord_part = self.chord_part_choice();
        let view = LanesView {
            lanes: &lanes,
            parts: &lines,
            cursor: Some(loaded.focus()),
            opened: &self.lanes_opened,
            slim: self.lanes_slim,
            list: self.lanes_list,
            list_scroll: self.list_scroll,
            free: loaded.lanes.free(),
            has_chart: loaded.has_chart(),
            has_lyrics: loaded.has_lyrics(),
            lyrics_taken: loaded.lanes.lyrics_lane(),
            arranging: self.arrange.is_some(),
            remove_armed: self.lane_remove_armed(),
            // The parts' timelines, shown or hidden with the Parts panel's (G).
            timelines: self.timelines.then(|| {
                let (now, _) = self.shown_position;
                (self.screen.timelines(), self.screen.progress(now))
            }),
            editing: self.lanes_editing,
            key: self.screen.key(&loaded.song),
            chord_part: chord_part.as_ref(),
        };
        Some(f(&view))
    }

    /// The Lanes panel laid out in `frame` over `view`: its compact sheet on a compact screen.
    fn lay_lanes_panel(&self, frame: &SongFrame, view: &LanesView) -> LanesLayout {
        if self.compact() {
            // The compact sheet: no cursor, every card at its full width, no timelines and no chord
            // part, which a compact screen leaves out.
            let view = LanesView {
                cursor: None,
                slim: false,
                arranging: false,
                timelines: None,
                chord_part: None,
                ..*view
            };
            let shape = (view.lanes.len() >= 2)
                .then(|| self.compact_layout())
                .flatten()
                .map(|layout| layout.picture());
            let sheet = LanesSheet {
                shape,
                shapes_open: self.shapes_open,
            };
            return LanesLayout::sheet(
                &self.text,
                (self.scale, words::locale()),
                frame.body,
                &view,
                &sheet,
                self.panel_scroll,
            );
        }
        LanesLayout::new(
            &self.text,
            (self.scale, words::locale()),
            frame.body,
            view,
            self.panel_scroll,
        )
    }

    /// Unfolds lane `letter` in the Lanes panel.
    fn unfold_lane(&mut self, letter: Letter) {
        if !self.lanes_opened.contains(&letter) {
            self.lanes_opened.push(letter);
        }
    }

    /// Makes a lane showing `shows` (chords from the chart when the song has one, else detected),
    /// unfolded, saying so when six lanes leave no room.
    fn add_lane(&mut self, shows: LaneShows) {
        let Some(from) = self.loaded.as_ref().map(Loaded::chords_from) else {
            return;
        };
        let made = self.edit_lanes(|lanes| {
            let letter = lanes.add(shows)?;
            // The song's chords, and those a sheet of the lyrics would write.
            if shows != LaneShows::Notes {
                lanes.edit(letter, |lane| lane.from = from);
            }
            Some(letter)
        });
        match made {
            Some(Some(letter)) => self.unfold_lane(letter),
            Some(None) => self.notify(say_with(
                "lanes-at-most",
                &[("count", self.lane_max().into())],
            )),
            None => {}
        }
    }

    /// A click on the Lanes panel's `hit`.
    fn lanes_click(&mut self, hit: LanesHit) {
        // A list asks one question and takes one answer, so every click closes it, its own
        // items included; the button that opened it opens it again only when it was closed.
        let list_was = self.lanes_list.take();
        match hit {
            LanesHit::Close => self.panel = None,
            LanesHit::Views => self.open_views(),
            LanesHit::Arrange => self.toggle_arranging(),
            LanesHit::Slim => {
                self.lanes_slim = !self.lanes_slim;
                let slim = self.lanes_slim;
                self.remember(|s| s.display.lanes_slim = slim);
            }
            LanesHit::Edit => {
                self.lanes_editing = !self.lanes_editing;
                let editing = self.lanes_editing;
                // A list hung from what goes away goes with it.
                self.lanes_list = None;
                self.remember(|s| s.display.lanes_editing = editing);
            }
            LanesHit::OpenEvery => {
                let notes: Vec<Letter> = self.loaded.as_ref().map_or_else(Vec::new, |l| {
                    l.lanes
                        .iter()
                        .filter(|(_, lane)| lane.shows == LaneShows::Notes)
                        .map(|(letter, _)| letter)
                        .collect()
                });
                let every =
                    !notes.is_empty() && notes.iter().all(|l| self.lanes_opened.contains(l));
                self.lanes_opened = if every { Vec::new() } else { notes };
            }
            LanesHit::ToggleOpen(letter) => {
                if let Some(at) = self.lanes_opened.iter().position(|&l| l == letter) {
                    self.lanes_opened.remove(at);
                } else {
                    self.lanes_opened.push(letter);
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
                let from = self.loaded.as_ref().map(Loaded::chords_from);
                self.edit_lanes(|lanes| {
                    if lanes.set_shows(letter, shows)
                        && shows == LaneShows::Chords
                        && let Some(from) = from
                    {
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
            LanesHit::Capo(letter, capo) => {
                self.edit_lanes(|lanes| lanes.edit(letter, |lane| lane.capo = capo));
            }
            LanesHit::Drums(letter, drums) => {
                self.edit_lanes(|lanes| lanes.edit(letter, |lane| lane.drums = drums));
            }
            LanesHit::Simplify(letter, simplify) => {
                self.edit_lanes(|lanes| lanes.edit(letter, |lane| lane.simplify = simplify));
            }
            LanesHit::Wait(letter) => self.set_wait_lane(letter, false),
            LanesHit::Rename(letter) => self.start_lane_naming(letter),
            LanesHit::Remove(letter) => {
                if self.lane_remove_asks(letter) && self.lane_remove_armed() != Some(letter) {
                    // Asked once: the list stays open on its row, which now asks "Sure?".
                    self.lane_remove_asked = Some((letter, Instant::now()));
                    self.lanes_list = list_was;
                    self.notify(say_hint_with(
                        "lanes-remove-confirm",
                        "lanes-remove-confirm-touch",
                        &[("letter", letter.to_string().into())],
                    ));
                } else {
                    self.lane_remove_asked = None;
                    self.edit_lanes(|lanes| lanes.remove(letter));
                    self.lanes_opened.retain(|&l| l != letter);
                }
            }
            LanesHit::AddPart(letter) => {
                self.open_lanes_list(LanesList::AddPart(letter), list_was);
            }
            LanesHit::Letter(letter) => {
                self.open_lanes_list(LanesList::Letter(letter), list_was);
            }
            LanesHit::SwapLetters(a, b) => {
                // A name being typed is kept on the lane it was typed for.
                self.finish_lane_naming(true);
                if self.edit_lanes(|lanes| lanes.swap(a, b)) == Some(true) {
                    // Unfolded stays with the lane, as its settings do.
                    for opened in &mut self.lanes_opened {
                        if *opened == a {
                            *opened = b;
                        } else if *opened == b {
                            *opened = a;
                        }
                    }
                }
            }
            LanesHit::NewLane => self.open_lanes_list(LanesList::NewLane, list_was),
            LanesHit::NewLaneWith(NewLaneOf::Part(part)) => {
                self.put_on_new_lane(part);
                if let Some(letter) = self.loaded.as_ref().and_then(|l| l.lanes.part_lane(part)) {
                    self.unfold_lane(letter);
                }
            }
            LanesHit::NewLaneWith(NewLaneOf::Chords) => self.add_lane(LaneShows::Chords),
            LanesHit::NewLaneWith(NewLaneOf::Lyrics) => self.add_lane(LaneShows::Lyrics),
            LanesHit::PartLane(part) => {
                self.open_lanes_list(LanesList::PartLane(part), list_was);
            }
            LanesHit::ChordPart(part) => self.set_chord_part(part),
            LanesHit::PutPart { part, on } => {
                self.put_part(part, on);
                if let Some(loaded) = &mut self.loaded {
                    loaded.pick(part);
                }
                if let Some(letter) = self.loaded.as_ref().and_then(|l| l.lanes.part_lane(part)) {
                    self.unfold_lane(letter);
                }
            }
            LanesHit::ListClose => {}
            LanesHit::PartNumber(part) => {
                self.spotlight = Some((Spotlit::part(part), Instant::now()));
                if let Some(loaded) = &mut self.loaded {
                    loaded.pick(part);
                }
            }
            LanesHit::PartSelect(part) => {
                if let Some(loaded) = &mut self.loaded {
                    loaded.pick(part);
                }
            }
        }
    }

    /// The menu of a lane on the Stage, laid out in `frame` hung from where it was opened; `None`
    /// while none is open, or its lane has gone.
    fn lane_menu_popup(&self, frame: &SongFrame) -> Option<ListPopup<LanesHit>> {
        let (list, (x, y)) = self.lane_menu?;
        let anchor = FRect::new(x, y, 0.0, 0.0);
        // A compact screen names no lanes.
        let rename = !self.compact();
        self.with_lanes_view(|view| {
            pm_display::lane_menu(
                &self.text,
                (self.scale, words::locale()),
                view,
                list,
                (anchor, frame.stage),
                rename,
            )
        })
        .flatten()
    }

    /// Opens lane `letter`'s menu hung from `at`, in the window's pixels: a click on the lane's
    /// "⋯", or a right-click or a long press on the lane on the Stage.
    fn open_lane_menu(&mut self, letter: Letter, at: (f32, f32)) {
        self.close_lists();
        self.shapes_open = false;
        self.parts_color_open = None;
        self.lane_menu = Some((LanesList::Settings(letter), at));
    }

    /// A click on the menu of a lane on the Stage, `hit`: answered as on the Lanes panel, a row
    /// with a "›" opening its values in the menu's place, and anything else closing it.
    fn lane_menu_click(&mut self, hit: LanesHit) {
        let Some((list, at)) = self.lane_menu.take() else {
            return;
        };
        match hit {
            LanesHit::Setting(letter, setting) => {
                self.list_scroll = 0.0;
                self.lane_menu = Some((LanesList::Setting(letter, setting), at));
            }
            LanesHit::ListClose => {}
            LanesHit::Remove(letter) => {
                self.lanes_click(hit);
                // Asked once: the menu stays open on its row, which now asks "Sure?".
                if self.lane_remove_armed() == Some(letter) {
                    self.lane_menu = Some((list, at));
                }
            }
            hit => self.lanes_click(hit),
        }
    }

    /// Whether the finger down came down on a lane's menu on the Stage.
    fn pressed_on_lane_menu(&self) -> bool {
        let frame = self.song_frame();
        self.touch
            .zip(self.lane_menu_popup(&frame))
            .is_some_and(|(press, menu)| {
                let (x, y) = press.start;
                menu.covers(x, y)
            })
    }

    /// Scrolls the menu of a lane on the Stage by `pixels`, down when positive.
    fn scroll_lane_menu(&mut self, pixels: f32) {
        let frame = self.song_frame();
        let most = self
            .lane_menu_popup(&frame)
            .map_or(0.0, |menu| menu.max_scroll());
        self.list_scroll = (self.list_scroll + pixels).clamp(0.0, most);
    }

    /// A right-click (or a long press) on the Lanes panel's `hit`: on a part's lane chip, puts
    /// the part alone on a new lane. Says whether it acted.
    fn lanes_right_click(&mut self, hit: LanesHit) -> bool {
        match hit {
            LanesHit::PartLane(part) => {
                self.close_lists();
                self.put_on_new_lane(part);
                if let Some(letter) = self.loaded.as_ref().and_then(|l| l.lanes.part_lane(part)) {
                    self.unfold_lane(letter);
                }
                true
            }
            _ => false,
        }
    }

    /// A right-click (or long press on a touch screen) on the side panel's `hit`: in Practice,
    /// steps the speed by [`practice::SPEED_BIG_STEP`] (10%) instead of 5%. Returns whether it
    /// acted.
    fn side_right_click(&mut self, hit: SideHit) -> bool {
        match hit {
            SideHit::Control(ControlHit::Slower | ControlHit::Faster) => {
                let up = hit == SideHit::Control(ControlHit::Faster);
                if let Some(command) = self.practice.step_speed_by(up, practice::SPEED_BIG_STEP) {
                    self.send(command);
                }
                true
            }
            _ => false,
        }
    }

    /// A click on the side panel's `hit`.
    fn side_click(&mut self, hit: SideHit) {
        match hit {
            SideHit::Close => self.panel = None,
            SideHit::Fold(section) => self.toggle_section(section),
            SideHit::FoldAll(fold) => self.fold_sections(fold),
            SideHit::Control(control) => self.control(control),
            SideHit::ClickVolume(up) => self.step_click_volume(up),
            SideHit::WaitOctaves(octaves) => self.set_wait_octaves(octaves),
            SideHit::WaitChord(chord) => self.set_wait_chord(chord),
            SideHit::WaitDoubles(doubles) => self.set_wait_doubles(doubles),
            SideHit::WaitLane(letter) => self.set_wait_lane(letter, true),
            SideHit::BothHands => self.toggle_both_hands(),
            SideHit::SecondWaitLane(letter) => self.set_second_wait_lane(letter),
            SideHit::LyricsTwoLines => self.toggle_lyrics_two_lines(),
            SideHit::LyricsPosition(position) => self.set_lyrics_position(position),
            SideHit::LastChord => self.toggle_last_chord(),
            SideHit::HitLine => self.toggle_hit_line(),
            SideHit::StaffLine(line) => self.set_staff_line(line),
            SideHit::SheetSize(size) => self.set_sheet_size(size),
            SideHit::EveryGrid => self.toggle_every_grid(),
            SideHit::GridSpeed => self.toggle_grid_speed(),
            SideHit::GridDrums => self.toggle_grid_drums(),
            SideHit::SeekTimeline => self.toggle_seek_timeline(),
            SideHit::PlayedChord => self.toggle_played_chord(),
            SideHit::InputKeyboard => self.toggle_input_keyboard(),
            SideHit::InputSize(larger) => self.step_input_size(larger),
            SideHit::ChordSplit(up) => self.step_chord_split(up),
            SideHit::NoteTiming(later) => self.step_note_timing(later),
            SideHit::ScreenOn(choice) => self.choose_screen_on(choice),
            SideHit::LyricChords(chords) => self.choose_lyric_chords(chords),
            SideHit::ColorGuide => self.color_guide = true,
            SideHit::RollChords(choice) => {
                if choice != self.roll_chords {
                    // Stepped to from the one before, so it is remembered and said.
                    self.roll_chords = choice.step(false);
                    self.step_roll_chords(true);
                }
            }
            #[cfg(feature = "midi")]
            SideHit::MidiOut => self.open_port_list(pm_midi::Direction::Out),
            #[cfg(feature = "midi")]
            SideHit::MidiIn => self.open_port_list(pm_midi::Direction::In),
            #[cfg(feature = "midi")]
            SideHit::MidiOutLine(line) => self.choose_port(pm_midi::Direction::Out, line),
            #[cfg(feature = "midi")]
            SideHit::MidiInLine(line) => self.choose_port(pm_midi::Direction::In, line),
            #[cfg(feature = "midi")]
            SideHit::Thru => {
                if let Some(notice) = self.midi.as_mut().map(midi::MidiState::toggle_thru) {
                    self.notify(notice);
                }
            }
            #[cfg(feature = "midi")]
            SideHit::Thin => {
                if let Some(notice) = self.midi.as_mut().map(midi::MidiState::toggle_thin) {
                    self.notify(notice);
                }
            }
            #[cfg(feature = "midi")]
            SideHit::MidiLevel(up) => self.step_midi_level(up),
            #[cfg(not(feature = "midi"))]
            SideHit::MidiOut
            | SideHit::MidiIn
            | SideHit::MidiOutLine(_)
            | SideHit::MidiInLine(_)
            | SideHit::Thru
            | SideHit::Thin
            | SideHit::MidiLevel(_) => {}
            SideHit::Language => {
                self.language_list =
                    Some(language::LanguageList::new(self.settings.locale.as_deref()));
            }
            SideHit::SetLanguage(locale) => {
                let line = (locale
                    .and_then(|l| sm_locale::Locale::ALL.iter().position(|a| *a == l)))
                .map_or(0, |at| at + 1);
                self.pick_language(line);
            }
            SideHit::InstrumentNames(translated) => {
                if translated != self.settings.display.translate_instruments {
                    self.toggle_instrument_names();
                }
            }
            SideHit::ViewsFolder => self.want_folder(FolderFor::Choose),
            SideHit::Listening(listening) => self.choose_listening(listening),
            SideHit::ApiCard => self.open_api_card(),
            SideHit::SongLibrary => self.open_library_list(),
            SideHit::UpdatesAuto => self.remember(|s| s.updates.auto = !s.updates.auto),
            SideHit::CheckUpdates => {
                if let Some(updates) = &mut self.updates {
                    updates.check_now(&self.settings);
                }
            }
            SideHit::Licenses => self.open_licenses(),
            SideHit::PrivacyPolicy => self.open_privacy_policy(),
            SideHit::RemoveSamples => {
                let _said = self.songs.remove_samples(&self.settings);
            }
            SideHit::Bluetooth => {
                #[cfg(feature = "midi")]
                if let Some(midi) = &mut self.midi {
                    midi.begin_pairing();
                }
                ioscfg::show_bluetooth_pairing();
            }
            SideHit::DownloadBank => self.start_download(),
            SideHit::ChooseBank => self.want_bank_file(),
            SideHit::DefaultBank => self.default_bank(),
        }
    }

    /// A click on the MIDI ports' tag `index` in the title row: lists the ports of its direction.
    #[cfg_attr(not(feature = "midi"), allow(clippy::unused_self))]
    fn midi_tag_click(&mut self, index: usize) {
        #[cfg(feature = "midi")]
        if let Some(direction) = self
            .midi
            .as_ref()
            .and_then(|midi| midi.tags().into_iter().nth(index))
            .and_then(|(_, direction)| direction)
        {
            self.open_port_list(direction);
        }
        #[cfg(not(feature = "midi"))]
        let _ = index;
    }

    /// Draws the song's screen at `now_us` into `canvas`: the stage, the frame around it, the
    /// notices, and any list or the keys sheet over all of it.
    /// Hides a television's highlight, on either screen: a mouse moved or a touch, which point
    /// at what they press.
    fn hide_highlights(&mut self) {
        if self.highlight.is_some() || self.songs_highlight.is_some() {
            tracing::debug!("a pointer hid the highlight");
        }
        self.highlight = None;
        self.songs_highlight = None;
    }

    /// Does what a television's remote asked on the song screen ([`remote::song_key`]).
    fn remote_act(&mut self, act: remote::SongAct) {
        use remote::{Highlight, SongAct};
        match act {
            SongAct::PlayPause => self.control(ControlHit::PlayPause),
            SongAct::SeekBy(by) => {
                let (now, _) = self.position();
                self.send(Command::Seek(now.saturating_add_signed(by)));
            }
            SongAct::Show => self.highlight = Some(Highlight::SHOWN),
            SongAct::LetGo => self.highlight = Some(Highlight::Frame(FrameHit::Seek)),
            SongAct::Nothing => {}
            SongAct::Move(direction) => self.move_highlight(direction),
            SongAct::Press => self.press_highlight(),
        }
    }

    /// Moves the song screen's highlight one step `direction`: along the title row and the bottom
    /// bar, or through Practice, which keeps it. Down past the bottom bar hides it.
    fn move_highlight(&mut self, direction: pm_display::ui::Direction) {
        use pm_display::highlight::step;
        use remote::Highlight;
        let frame = self.song_frame();
        match self.highlight {
            Some(Highlight::Frame(from)) => {
                match step(
                    &[&frame.layer],
                    None,
                    from,
                    direction,
                    remote::reaches_frame,
                ) {
                    Some(to) => self.highlight = Some(Highlight::Frame(to)),
                    None if direction == pm_display::ui::Direction::Down => self.highlight = None,
                    None => {}
                }
            }
            Some(Highlight::Practice(from)) => {
                if let Some(side) = self.side_panel(&frame)
                    && let Some(to) =
                        step(&[&side.chrome, &side.rows], None, from, direction, |_| true)
                {
                    self.highlight = Some(Highlight::Practice(to));
                }
            }
            Some(Highlight::Seeking) | None => {}
        }
    }

    /// Presses what the song screen's highlight is on, as a click would: the seek bar is taken,
    /// Practice and the speed open Practice with the highlight in it, and a press that closes
    /// Practice gives the highlight back to its tab.
    fn press_highlight(&mut self) {
        use remote::Highlight;
        match self.highlight {
            Some(Highlight::Frame(FrameHit::Seek)) => self.highlight = Some(Highlight::Seeking),
            Some(Highlight::Frame(FrameHit::Panel(PanelId::Practice) | FrameHit::Speed)) => {
                if self.panel != Some(PanelId::Practice) {
                    self.toggle_panel(PanelId::Practice);
                }
                self.highlight = Some(Highlight::Practice(SideHit::Control(ControlHit::Slower)));
            }
            Some(Highlight::Frame(FrameHit::Back)) => self.back_to_browser(),
            Some(Highlight::Frame(hit)) => {
                let frame = self.song_frame();
                self.frame_click(hit, &frame, 0.0);
            }
            Some(Highlight::Practice(hit)) => {
                self.side_click(hit);
                if self.panel != Some(PanelId::Practice) {
                    self.highlight = Some(Highlight::PRACTICE_TAB);
                }
            }
            Some(Highlight::Seeking) | None => {}
        }
    }

    /// Keeps the song screen's highlight on a button that is there, `frame` laid out as drawn:
    /// back on Practice's tab once Practice has closed, else on the button nearest where it was
    /// when its own has gone (the loop's Start becoming End). Returns where it lies, to ring it.
    fn settle_highlight(&mut self, frame: &SongFrame) -> Option<FRect> {
        use pm_display::highlight::{nearest, rect_of};
        use remote::Highlight;
        if matches!(self.highlight, Some(Highlight::Practice(_)))
            && self.panel != Some(PanelId::Practice)
        {
            self.highlight = Some(Highlight::PRACTICE_TAB);
        }
        let rect = match self.highlight? {
            Highlight::Frame(hit) => rect_of(&[&frame.layer], hit).or_else(|| {
                let to = nearest(&[&frame.layer], self.highlight_at, remote::reaches_frame)?;
                self.highlight = Some(Highlight::Frame(to));
                rect_of(&[&frame.layer], to)
            }),
            Highlight::Seeking => rect_of(&[&frame.layer], FrameHit::Seek),
            Highlight::Practice(hit) => {
                let side = self.side_panel(frame)?;
                let layers = [&side.chrome, &side.rows];
                rect_of(&layers, hit).or_else(|| {
                    let to = nearest(&layers, self.highlight_at, |_| true)?;
                    self.highlight = Some(Highlight::Practice(to));
                    rect_of(&layers, to)
                })
            }
        };
        match rect {
            Some(r) => self.highlight_at = (r.x + r.w / 2.0, r.y + r.h / 2.0),
            None => self.highlight = None,
        }
        rect
    }

    fn draw_song(&mut self, canvas: &mut WindowCanvas, now_us: u64) -> Result<(), sdl3::Error> {
        // A view put back, Reset or a key may have left nothing to arrange.
        self.settle_arranging();
        let ahead = self.compact_lookahead().unwrap_or(Screen::LOOKAHEAD_US);
        self.screen.set_lookahead(ahead);
        let overlay = self.overlay();
        let held = self.held();
        self.name_played_chord(held.0);
        let (r, g, b) = pm_display::ui::theme::STAGE;
        canvas.set_draw_color(sdl3::pixels::Color::RGB(r, g, b));
        canvas.clear();
        let spotlight = self.spotlight.and_then(|(lit, since)| {
            pm_display::view::spotlight_strength(since.elapsed()).map(|strength| (lit, strength))
        });
        let family_grid = self.family_grid();
        if spotlight.is_none() {
            self.spotlight = None;
        }
        let shown = self.loaded.as_ref().map(|l| Shown {
            spotlight,
            roll_chords: self.roll_chords,
            lyric_chords: self.lyric_chord_marks(),
            beat_lines: self.beat_lines,
            hit_line: self.hit_line,
            staff_line: self.staff_line,
            every_grid: self.every_grid,
            grid_speed: self.grid_speed,
            grid_drums: self.grid_drums,
            last_chord: self.last_chord,
            chord_name_colors: self.chord_name_colors,
            played_chords: self.played_chord.then_some(PlayedChords {
                left: self.played_chord_names.0.as_deref(),
                right: self.played_chord_names.1.as_deref(),
            }),
            input_keys: self.input_range(),
            arrange: self.arrange,
            awaited: self.awaited(),
            ..l.shown(
                &self.practice,
                self.lyrics_view(),
                (
                    self.scheme,
                    self.soft_colors,
                    self.note_strength,
                    self.dim_sounding,
                    (self.bends, self.bend_join),
                    self.chord_note_colors,
                    self.staff_note_colors,
                    self.chord_bass,
                ),
                held,
                (self.drums_always, family_grid),
                (
                    self.note_names,
                    self.repeated_names,
                    self.neck_names,
                    (self.staff_names, self.staff_durations),
                    self.auto_fit,
                ),
            )
        });
        let compact_layout = self.compact_layout();
        // A family alone on All parts that is not its grid is one lane.
        let lane = self
            .loaded
            .as_ref()
            .and_then(Loaded::family_shown)
            .is_some()
            && !family_grid;
        let shown = shown.map(|shown| Shown {
            // A family alone on one lane stands in no layout of the lanes'.
            layout: if lane {
                None
            } else {
                compact_layout.as_ref().or(shown.layout)
            },
            // A compact screen's All parts is one lane, never the grid; nor is a family alone
            // on its lane.
            every_grid: shown.every_grid && !self.compact() && !lane,
            grid_speed: shown.grid_speed && !lane,
            ..shown
        });
        let frame = self.song_frame_with(
            shown
                .as_ref()
                .is_some_and(|s| self.screen.lyrics_have_lane(s)),
        );
        self.screen
            .draw(canvas, &self.text, shown, now_us, &overlay, frame.stage)?;
        if let (Some((rect, shape)), Some(loaded)) = (frame.parts_band, &self.loaded) {
            canvas.set_viewport(None);
            let view = BandView {
                song: &loaded.song,
                note_part: &loaded.parts.note_part,
                parts: &overlay.parts,
                cursor: overlay.parts_cursor,
                held: self.band_press.filter(|p| p.held).map(|p| p.part),
                spotlight,
                now_us,
                scale: self.scale,
            };
            loaded.band.draw(canvas, &self.text, &view, rect, shape)?;
        }
        frame.draw(canvas, &self.text, self.pointer.at())?;
        if let (Some(strip), Some(view), Some(loaded)) =
            (frame.lyrics, self.lyrics_view(), &self.loaded)
        {
            canvas.set_viewport(None);
            pm_display::lyrics::draw_lyrics(canvas, view, &loaded.song, now_us, strip)?;
        }
        frame.draw_notices(canvas, &self.text, self.pointer.at())?;
        if let Some(side) = self.side_panel(&frame) {
            side.draw(canvas, &self.text, self.pointer.at())?;
        }
        if let Some(parts) = self.parts_panel(&frame) {
            parts.draw(canvas, &self.text, self.pointer.at())?;
        }
        if let Some(lanes) = self.lanes_panel(&frame) {
            lanes.draw(canvas, &self.text, self.pointer.at())?;
        }
        if let Some(shapes) = self.shapes_list(&frame) {
            shapes.draw(canvas, &self.text, self.pointer.at())?;
        }
        if let Some(list) = self.band_lane_list(&frame) {
            list.draw(canvas, &self.text, self.pointer.at())?;
        }
        if let Some(menu) = self.lane_menu_popup(&frame) {
            menu.draw(canvas, &self.text, self.pointer.at())?;
        }
        // A television's highlight, over the frame and the panel it is on.
        if let Some(rect) = self.settle_highlight(&frame) {
            let taken = self.highlight == Some(remote::Highlight::Seeking);
            pm_display::highlight::draw(canvas, rect, self.scale, taken)?;
        }
        self.screen
            .draw_over(canvas, &self.text, &overlay, frame.stage)?;
        if let Some(menu) = self.menu_layer(&frame) {
            let pointer = self.pointer.at();
            menu::draw(
                canvas,
                &self.text,
                (&menu, self.menu_open, self.frame_size),
                pointer,
            )?;
        }
        Ok(())
    }

    /// Whether the family All parts shows alone is drawn as the grid of its parts, a box each:
    /// the grid is on, the screen is not compact, and the family is not the drums and has two
    /// parts or more with melodic notes. Otherwise it is one lane of its parts.
    fn family_grid(&self) -> bool {
        self.every_grid
            && !self.compact()
            && self.loaded.as_ref().is_some_and(|loaded| {
                loaded
                    .family_shown()
                    .is_some_and(|kind| kind != pm_display::PartKind::Drums)
                    && self.screen.grid_parts_of(&loaded.family_played) >= 2
            })
    }

    /// The lanes' names as the screen draws them, by letter: what each is called, its name or its
    /// parts' family, and the one being typed as typed so far.
    fn lane_names_shown(&self) -> Vec<String> {
        if let Some(kind) = self.loaded.as_ref().and_then(Loaded::family_shown) {
            return vec![family_word(kind)];
        }
        let mut names = self.loaded.as_ref().map_or_else(Vec::new, |loaded| {
            Letter::ALL
                .into_iter()
                .map(|letter| loaded.lane_called(letter))
                .collect()
        });
        if let Some((letter, typed)) = &self.lane_naming
            && let Some(name) = names.get_mut(letter.index())
        {
            name.clone_from(typed);
        }
        names
    }

    /// Starts typing the name of lane `letter`, from the name it has; nothing for a lane there is
    /// not.
    fn start_lane_naming(&mut self, letter: Letter) {
        let Some(lane) = self.loaded.as_ref().and_then(|l| l.lanes.lane(letter)) else {
            return;
        };
        self.lane_naming = Some((letter, lane.name.clone()));
        self.notify(say_hint_with(
            "lanes-naming",
            "lanes-naming-touch",
            &[("lane", letter.to_string().into())],
        ));
    }

    /// Ends typing a lane's name: with `keep`, the text typed is its name, and empty takes its
    /// name away.
    fn finish_lane_naming(&mut self, keep: bool) {
        let Some((letter, typed)) = self.lane_naming.take() else {
            return;
        };
        if keep {
            self.edit_lanes(|lanes| lanes.edit(letter, |lane| lane.name = typed.trim().to_owned()));
        }
    }

    /// A key pressed while a lane's name is typed, with `keymod` held: it takes every key.
    fn lane_naming_key(&mut self, key: Keycode, keymod: Mod) {
        match key {
            Keycode::Return | Keycode::KpEnter => self.finish_lane_naming(true),
            Keycode::Escape => self.finish_lane_naming(false),
            Keycode::Backspace => {
                if let Some((_, typed)) = &mut self.lane_naming {
                    typing::backspace(typed, typing::erases_all(keymod));
                }
            }
            _ => {}
        }
    }

    /// Text typed on the song's screen: into a lane's name being typed, else a view's.
    fn type_text(&mut self, text: &str) {
        if let Some((_, typed)) = &mut self.lane_naming {
            // Long enough for a name, short enough that it never runs on.
            if typed.chars().count() < LANE_NAME_MAX {
                typed.extend(text.chars().take(LANE_NAME_MAX - typed.chars().count()));
            }
        } else {
            self.type_view_name(text);
        }
    }

    /// Moves the cursor by `delta` parts, from the part in focus, showing it in the panel (see
    /// [`Self::show_part`]).
    fn move_part_cursor(&mut self, delta: isize) {
        let Some(loaded) = &mut self.loaded else {
            return;
        };
        let count = loaded.parts.parts.len();
        let Some(last) = count.checked_sub(1) else {
            return;
        };
        // The cursor starts from the part in focus, which it shows from the start.
        let cursor = loaded.focus().saturating_add_signed(delta).min(last);
        self.show_part(cursor);
    }

    /// Puts the cursor on `part` and shows it: with the Lanes panel open the part is selected
    /// there and its lane unfolded, and the panel stays; otherwise the Parts panel opens on it.
    /// Either panel scrolls to keep it in view. Page Up and Page Down, and a part picked on the
    /// stage. The cursor is the one both panels share.
    fn show_part(&mut self, cursor: usize) {
        let Some(loaded) = &mut self.loaded else {
            return;
        };
        if cursor >= loaded.parts.parts.len() {
            return;
        }
        loaded.cursor = Some(cursor);
        if self.panel == Some(PanelId::Lanes) {
            if let Some(letter) = loaded.lanes.part_lane(cursor) {
                self.unfold_lane(letter);
            }
            let frame = self.song_frame();
            if let Some(lanes) = self.lanes_panel(&frame) {
                self.panel_scroll = lanes.scroll_to(cursor, self.panel_scroll);
            }
            return;
        }
        if self.panel != Some(PanelId::Parts) {
            self.panel = Some(PanelId::Parts);
            self.panel_scroll = 0.0;
        }
        let frame = self.song_frame();
        if let Some(parts) = self.parts_panel(&frame) {
            self.panel_scroll = parts.scroll_to(cursor, self.panel_scroll);
        }
    }

    /// Puts the cursor on `part`, picked on the stage (one of its notes, its picture in a lane's
    /// label, or a click in its lane): see [`Self::show_part`].
    fn pick_from_stage(&mut self, part: usize) {
        self.show_part(part);
    }

    /// Whether typed text is wanted now. Always on a desktop, where typing searches the browser
    /// at once. On a tablet, turning text input on shows the on-screen keyboard over half the
    /// screen, so only while the search box has been tapped or a name is being typed.
    fn wants_text(&self) -> bool {
        !ON_SCREEN_KEYBOARD
            || self.remote_wants_text()
            || self.lane_naming.is_some()
            || self.views_menu.as_ref().is_some_and(Menu::renaming)
            || self.songs.naming_folder()
            || (self.browsing
                && self.songs.search_typing
                && self.language_list.is_none()
                && self.library_list.is_none()
                && !self.songs.picking())
    }

    /// A key pressed with a song shown in a frame `size` (width, height). `scancode` is where
    /// the key is on the keyboard, whatever the layout says it is.
    fn song_key(
        &mut self,
        key: Keycode,
        scancode: Option<Scancode>,
        keymod: Mod,
        _window: (f32, f32),
    ) {
        let size = self.stage_size();
        let shift = keymod.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD);
        let ctrl = keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD);
        let alt = keymod.intersects(Mod::LALTMOD | Mod::RALTMOD);
        if self.lane_naming.is_some() {
            self.lane_naming_key(key, keymod);
            return;
        }
        if self.keys_page.is_some() {
            self.keys_sheet_key(key, size);
            return;
        }
        // The color guide closes on Esc or H, as the keys sheet does, and takes no other key.
        if self.color_guide {
            if matches!(key, Keycode::Escape | Keycode::H) {
                self.color_guide = false;
            }
            return;
        }
        if self.views_menu.is_some() {
            self.views_key(key, keymod);
            return;
        }
        if let Some(up) = click_volume_key(key, scancode) {
            if alt {
                return;
            }
            #[cfg(feature = "midi")]
            if shift {
                return self.step_midi_level(up);
            }
            return self.step_click_volume(up);
        }
        #[cfg(feature = "midi")]
        if self.port_list.is_some() {
            self.port_list_key(key);
            return;
        }
        // A television's remote: OK, the arrows and the highlight ([`remote`]).
        if pm_machine_core::tv::is_tv()
            && let Some(act) = remote::song_key(self.highlight, key)
        {
            self.remote_act(act);
            return;
        }
        let (now, _) = self.position();
        match key {
            Keycode::H if shift => self.color_guide = true,
            Keycode::H | Keycode::Slash | Keycode::Question => self.keys_page = Some(0),
            Keycode::Comma if ctrl => self.toggle_panel(PanelId::Settings),
            // Shift+Esc leaves the song; Esc alone only closes the panel at the right, so a press
            // meant for a panel never drops the song. A phone's or a tablet's BACK arrives as Esc,
            // and with nothing open it still goes back, as there is no Shift to hold.
            Keycode::Escape if shift => self.back_to_browser(),
            // The menu unfolded folds first, as a tap beside it does.
            Keycode::Escape if self.menu_open => self.menu_open = false,
            // A list open over a panel closes first, as any other popup does.
            Keycode::Escape
                if self.lanes_list.is_some()
                    || self.parts_list.is_some()
                    || self.lane_menu.is_some() =>
            {
                self.close_lists();
            }
            // Arrange's list of shapes closes next, and then Arrange ends, before any panel.
            Keycode::Escape if self.shapes_open => self.shapes_open = false,
            Keycode::Escape if self.arrange.is_some() => self.end_arranging(),
            // Then one level a press ([`remote::back`]): on a television the seek bar taken lets
            // go and Practice closes, giving the highlight back to its tab; then any panel
            // closes, one the remote does not reach included; then the highlight hides, before
            // the song is left.
            Keycode::Escape => {
                let leaves = ON_SCREEN_KEYBOARD || pm_machine_core::tv::is_tv();
                match remote::back(self.highlight, self.panel, leaves) {
                    remote::Back::LetGo => {
                        self.highlight = Some(remote::Highlight::Frame(FrameHit::Seek));
                    }
                    remote::Back::ClosePractice => {
                        self.panel = None;
                        self.highlight = Some(remote::Highlight::PRACTICE_TAB);
                    }
                    remote::Back::ClosePanel => {
                        if let Some(id) = self.panel {
                            self.toggle_panel(id);
                        }
                    }
                    remote::Back::Hide => self.highlight = None,
                    remote::Back::Leave => self.back_to_browser(),
                    remote::Back::Nothing => {}
                }
            }
            Keycode::Space => self.control(ControlHit::PlayPause),
            Keycode::Left => self.send(Command::Seek(now.saturating_sub(SEEK_STEP_US))),
            Keycode::Right => self.send(Command::Seek(now + SEEK_STEP_US)),
            Keycode::Home => self.send(Command::Seek(self.practice.home())),
            Keycode::A if shift => self.toggle_every_grid(),
            // With Alt, at the exact moment rather than on the beat.
            Keycode::A if alt => self.mark_loop(ControlHit::LoopA, true),
            Keycode::B if alt => self.mark_loop(ControlHit::LoopB, true),
            Keycode::A => self.control(ControlHit::LoopA),
            Keycode::B => self.control(ControlHit::LoopB),
            #[cfg(feature = "midi")]
            Keycode::O if shift => self.open_port_list(pm_midi::Direction::Out),
            #[cfg(feature = "midi")]
            Keycode::I if shift => self.open_port_list(pm_midi::Direction::In),
            #[cfg(feature = "midi")]
            Keycode::O => {
                if let Some(notice) = self.midi.as_mut().and_then(midi::MidiState::next_output) {
                    self.notify(notice);
                }
            }
            #[cfg(feature = "midi")]
            Keycode::I => {
                if let Some(notice) = self.midi.as_mut().and_then(midi::MidiState::next_input) {
                    self.notify(notice);
                }
            }
            #[cfg(feature = "midi")]
            Keycode::T => {
                if let Some(notice) = self.midi.as_mut().map(midi::MidiState::toggle_thru) {
                    self.notify(notice);
                }
            }
            #[cfg(feature = "midi")]
            Keycode::W if shift => self.control(ControlHit::Wait),
            #[cfg(feature = "midi")]
            Keycode::W => {
                if let Some(notice) = self.midi.as_mut().map(midi::MidiState::toggle_thin) {
                    self.notify(notice);
                }
            }
            // Shift and F1 to F4 color the notes; F1 to F7 alone are the title row's, left to
            // right: the parts band, All parts, then each panel, Lanes first.
            Keycode::F1 if shift => self.control(ControlHit::Scheme(Scheme::PitchClass)),
            Keycode::F2 if shift => self.control(ControlHit::Scheme(Scheme::Part)),
            Keycode::F3 if shift => self.control(ControlHit::SoftColors),
            Keycode::F4 if shift => self.control(ControlHit::Scheme(Scheme::Octave)),
            Keycode::F2 => {
                let every = self.loaded.as_ref().is_some_and(Loaded::every);
                self.set_every(!every);
            }
            Keycode::F1 => self.band_click(),
            Keycode::F3 => self.toggle_panel(PanelId::Lanes),
            Keycode::F4 => self.toggle_panel(PanelId::Parts),
            Keycode::F5 => self.toggle_panel(PanelId::Practice),
            Keycode::F6 => self.toggle_panel(PanelId::View),
            Keycode::F7 => self.toggle_panel(PanelId::Settings),
            Keycode::R => self.reset_parts(),
            Keycode::F => self.cycle_family(),
            Keycode::C if shift => self.toggle_chord_part(),
            Keycode::C => self.toggle_grouping(),
            Keycode::V => self.control(ControlHit::Views),
            Keycode::L => self.control(ControlHit::Lyrics),
            Keycode::K if shift => self.control(ControlHit::Repeats),
            Keycode::K => self.control(ControlHit::Names),
            Keycode::Z => self.control(ControlHit::AutoFit),
            Keycode::M if shift => self.control(ControlHit::CountIn),
            Keycode::M => self.control(ControlHit::Metronome),
            Keycode::Up => self.control(ControlHit::TransposeUp),
            Keycode::Down => self.control(ControlHit::TransposeDown),
            Keycode::Backspace => self.control(ControlHit::ClearLoop),
            Keycode::_0 | Keycode::Kp0 if alt => {}
            Keycode::_0 | Keycode::Kp0 if ctrl => self.unsolo_all(),
            Keycode::_0 | Keycode::Kp0 if shift => self.unmute_all(),
            Keycode::_0 | Keycode::Kp0 => self.clear_lanes(),
            Keycode::Tab if ctrl => self.clear_stage(),
            // A compact screen has no title row: Tab folds and unfolds its menu.
            Keycode::Tab if self.compact() => self.menu_open = !self.menu_open,
            Keycode::Tab => self.toggle_panel(PanelId::Lanes),
            Keycode::PageUp => self.move_part_cursor(-1),
            Keycode::PageDown => self.move_part_cursor(1),
            Keycode::Return | Keycode::KpEnter => {
                if let Some(part) = self.cursor_part() {
                    self.part_action(part, PartAction::of(shift, ctrl, alt));
                }
            }
            Keycode::N if alt => {
                let lane = self
                    .loaded
                    .as_ref()
                    .and_then(|l| l.lanes.part_lane(l.focus()));
                if let Some(letter) = lane {
                    self.start_lane_naming(letter);
                }
            }
            Keycode::G => self.toggle_timelines(),
            Keycode::D if shift => self.toggle_grid_drums(),
            Keycode::D => self.toggle_drums_always(),
            Keycode::Minus | Keycode::KpMinus => self.control(ControlHit::Slower),
            Keycode::Equals | Keycode::Plus | Keycode::KpPlus => self.control(ControlHit::Faster),
            key => {
                if let Some(part) = part_key(key) {
                    self.part_action(part, PartAction::of(shift, ctrl, alt));
                }
            }
        }
    }

    /// Shows the next part family alone on All parts, and says which: on the Stage, or with one
    /// family in the song, nothing.
    fn cycle_family(&mut self) {
        let Some(loaded) = self.loaded.as_mut().filter(|l| l.every()) else {
            return;
        };
        let Some(family) = loaded.next_family() else {
            return;
        };
        let name = match family {
            Some(kind) => family_word(kind),
            None => pm_display::words::messages(words::locale())
                .msg("screen-every-lane")
                .into_owned(),
        };
        self.notify(name);
    }

    /// Pauses the song, if it plays.
    fn pause(&mut self) {
        if self.position().1 {
            self.send(Command::Pause);
        }
    }

    /// A practice aid changed, by its key or by its row in a panel.
    fn control(&mut self, hit: ControlHit) {
        let (_, playing) = self.position();
        match hit {
            ControlHit::PlayPause if playing => self.send(Command::Pause),
            ControlHit::PlayPause => {
                // A lost output is opened again on the next play.
                if !self.device.is_lost() || self.reopen_audio() {
                    self.send(Command::Play);
                }
            }
            ControlHit::Stop => {
                if playing {
                    self.send(Command::Pause);
                }
                self.send(Command::Seek(self.practice.home()));
            }
            ControlHit::ByChannel => self.toggle_grouping(),
            ControlHit::Views => self.open_views(),
            ControlHit::Settings => self.toggle_panel(PanelId::Settings),
            // Lanes are lettered and stand where their letters say: nothing rotates them.
            ControlHit::RotateLanes => {}
            ControlHit::Chords => self.toggle_chords(),
            ControlHit::RollChords => self.step_roll_chords(true),
            ControlHit::SoftColors => self.toggle_soft_colors(),
            ControlHit::NoteStrength => self.toggle_note_strength(),
            ControlHit::DimSounding => self.toggle_dim_sounding(),
            ControlHit::Bends => self.toggle_bends(),
            ControlHit::BendJoin => self.toggle_bend_join(),
            ControlHit::ChordNoteColors => self.toggle_chord_note_colors(),
            ControlHit::StaffNoteColors => self.toggle_staff_note_colors(),
            ControlHit::NeckNames => self.toggle_neck_names(),
            ControlHit::StaffNames => self.toggle_staff_names(),
            ControlHit::StaffDurations => self.toggle_staff_durations(),
            ControlHit::ChordBass => self.toggle_chord_bass(),
            ControlHit::ChordNameColors => self.toggle_chord_name_colors(),
            ControlHit::BeatLines => self.toggle_beat_lines(),
            ControlHit::DrumTracks => self.toggle_drums_always(),
            ControlHit::PartTimelines => self.toggle_timelines(),
            #[cfg(feature = "midi")]
            ControlHit::MidiIn => self.open_port_list(pm_midi::Direction::In),
            #[cfg(feature = "midi")]
            ControlHit::MidiOut => self.open_port_list(pm_midi::Direction::Out),
            // Without MIDI the strip has no such buttons.
            #[cfg(not(feature = "midi"))]
            ControlHit::MidiIn | ControlHit::MidiOut => {}
            ControlHit::Slower | ControlHit::Faster => {
                if let Some(command) = self.practice.step_speed(hit == ControlHit::Faster) {
                    self.send(command);
                }
            }
            ControlHit::TransposeDown | ControlHit::TransposeUp => {
                if let Some(command) = self.practice.step_transpose(hit == ControlHit::TransposeUp)
                {
                    self.send(command);
                    self.refit_screen();
                }
            }
            ControlHit::LoopA | ControlHit::LoopB => self.mark_loop(hit, false),
            ControlHit::ClearLoop => {
                let command = self.practice.clear_loop();
                self.send(command);
            }
            ControlHit::Wait => self.toggle_wait(),
            ControlHit::Metronome => {
                let command = self.practice.toggle_metronome();
                self.send(command);
                let on = self.practice.metronome;
                self.remember(|s| s.practice.metronome = on);
                self.notify(say(if on {
                    "notice-metronome-on"
                } else {
                    "notice-metronome-off"
                }));
            }
            ControlHit::CountIn => {
                let command = self.practice.toggle_count_in();
                self.send(command);
                let on = self.practice.count_in;
                self.remember(|s| s.practice.count_in = on);
                self.notify(say(if on {
                    "notice-count-in-on"
                } else {
                    "notice-count-in-off"
                }));
            }
            ControlHit::Lyrics => {
                self.lyrics_shown = !self.lyrics_shown;
                let on = self.lyrics_shown;
                self.remember(|s| s.display.lyrics = on);
                self.refresh_lyrics();
                let has_lyrics = self
                    .loaded
                    .as_ref()
                    .is_some_and(|l| !l.song.lyrics.is_empty());
                match (self.lyrics_shown, has_lyrics) {
                    (true, false) => self.notify(say("notice-no-lyrics")),
                    (true, true) => self.notify(say("notice-lyrics-on")),
                    (false, _) => self.notify(say("notice-lyrics-off")),
                }
            }
            ControlHit::Names => {
                self.note_names = !self.note_names;
                let on = self.note_names;
                self.remember(|s| s.display.note_names = on);
                self.notify(say(if self.note_names {
                    "notice-note-names-on"
                } else {
                    "notice-note-names-off"
                }));
            }
            ControlHit::Repeats => {
                self.repeated_names = !self.repeated_names;
                let on = self.repeated_names;
                self.remember(|s| s.display.repeated_names = on);
                self.notify(if self.repeated_names {
                    say("notice-repeated-named")
                } else {
                    say("notice-first-named")
                });
            }
            ControlHit::AutoFit => {
                self.auto_fit = !self.auto_fit;
                let on = self.auto_fit;
                self.remember(|s| s.display.auto_fit = on);
                self.notify(if self.auto_fit {
                    say("notice-fit-section")
                } else {
                    say("notice-fit-song")
                });
            }
            ControlHit::Scheme(scheme) => {
                self.scheme = scheme;
                self.remember(|s| s.display.set_scheme(scheme));
                let name = scheme.name(pm_display::words::messages(words::locale()));
                self.notify(say_with("notice-colors", &[("scheme", name.into())]));
            }
            ControlHit::Seek(position_us) => {
                self.send(Command::Seek(position_us));
                self.dragging = Some(position_us);
            }
        }
    }

    /// A key pressed while the keys sheet is open in a frame `size`: it takes every key. The
    /// arrows and the page keys turn its pages, round from the last to the first; H, ? and Esc
    /// close it.
    fn keys_sheet_key(&mut self, key: Keycode, size: (f32, f32)) {
        let Some(page) = self.keys_page else {
            return;
        };
        let overlay = self.overlay();
        let pages = self.screen.help_pages(&self.text, size, &overlay).max(1);
        let page = page.min(pages - 1);
        match key {
            Keycode::Escape | Keycode::H => self.keys_page = None,
            Keycode::Slash | Keycode::Question => self.keys_page = None,
            Keycode::Right | Keycode::Down | Keycode::PageDown | Keycode::Space => {
                self.keys_page = Some((page + 1) % pages);
            }
            Keycode::Left | Keycode::Up | Keycode::PageUp => {
                self.keys_page = Some((page + pages - 1) % pages);
            }
            Keycode::Home => self.keys_page = Some(0),
            Keycode::End => self.keys_page = Some(pages - 1),
            _ => {}
        }
    }

    /// Opens the list of the MIDI ports of `direction`, read afresh.
    #[cfg(feature = "midi")]
    fn open_port_list(&mut self, direction: pm_midi::Direction) {
        self.port_list = self.midi.as_ref().map(|midi| midi.port_list(direction));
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
        if let Some(notice) = self.midi.as_mut().and_then(|midi| midi.pick(&list, line)) {
            self.notify(notice);
        }
    }

    /// A key pressed while the port list is open: it takes every key.
    #[cfg(feature = "midi")]
    fn port_list_key(&mut self, key: Keycode) {
        let Some(list) = &mut self.port_list else {
            return;
        };
        match key {
            Keycode::Up => list.move_by(-1),
            Keycode::Down => list.move_by(1),
            Keycode::PageUp | Keycode::Home => list.move_by(isize::MIN / 2),
            Keycode::PageDown | Keycode::End => list.move_by(isize::MAX / 2),
            Keycode::Return | Keycode::KpEnter => {
                let line = list.selected();
                self.pick_port(line);
            }
            Keycode::Escape => self.port_list = None,
            _ => {}
        }
    }

    /// A right-click on the song screen at `x`, `y`: on a drum pad, toggles that drum's solo; on
    /// a view in the Views list, deletes it; on a part's Play button, makes it the only part
    /// played on its lane; on a part's View button or lane chip, puts it alone on a new
    /// lane, or on the last if no part is played there; in Practice, steps the speed by 10%.
    fn song_right_click(&mut self, _window: (f32, f32), x: f32, y: f32) {
        self.finish_lane_naming(true);
        // The unfolded menu covers the screen: nothing under it is pressed.
        if self.songs.favorites_menu.is_some() || self.menu_open {
            return;
        }
        let frame = self.song_frame();
        // A lane's menu takes a right-click on it; one off it closes it, and goes on to open
        // another where it lands, as a context menu does.
        if let Some(menu) = self.lane_menu_popup(&frame)
            && menu.covers(x, y)
        {
            return;
        }
        self.lane_menu = None;
        let (wx, wy) = (x, y);
        // Arrange's list of shapes: a right-click on a shape stands the lanes in it and is done,
        // closing the list and ending arranging; anywhere else on the list it does nothing.
        if let Some(shapes) = self.shapes_list(&frame)
            && shapes.covers(x, y)
        {
            if let Some(ShapesHit::Pick(index)) = shapes.hit(x, y) {
                self.pick_shape(index);
            }
            return;
        }
        if self.keys_page.is_none()
            && self.views_menu.is_none()
            && let Some(parts) = self.parts_panel(&frame)
            && parts.covers(x, y)
        {
            if let Some(hit) = parts.hit(x, y) {
                self.parts_right_click(hit);
            }
            return;
        }
        if self.keys_page.is_none()
            && self.views_menu.is_none()
            && let Some(lanes) = self.lanes_panel(&frame)
            && lanes.covers(x, y)
        {
            if let Some(hit) = lanes.hit(x, y) {
                self.lanes_right_click(hit);
            }
            return;
        }
        // A row of the parts band: its part soloed, alone, or unsoloed.
        if let Some(part) = self.band_hit(&frame, x, y) {
            self.band_solo(part);
            return;
        }
        if frame.covers(x, y) {
            if self.keys_page.is_none()
                && self.views_menu.is_none()
                && let Some(hit) = frame.hit(x, y)
            {
                self.frame_right_click(hit);
            }
            return;
        }
        if self.keys_page.is_none()
            && self.views_menu.is_none()
            && let Some(side) = self.side_panel(&frame)
            && side.covers(x, y)
        {
            if let Some(hit) = side.hit(x, y) {
                self.side_right_click(hit);
            }
            return;
        }
        if self.on_panel(&frame, x, y) {
            return;
        }
        let stage = frame.stage;
        let (size, x, y) = ((stage.w, stage.h), x - stage.x, y - stage.y);
        if self.keys_page.is_some() {
            return;
        }
        if self.views_menu.is_some() {
            let overlay = self.overlay();
            if let Some(ChoiceHit::Item(line)) =
                self.screen.choice_hit(&self.text, size, &overlay, x, y)
                && line < self.song_views.views.len()
                && matches!(self.views_menu, Some(Menu::List { .. }))
            {
                self.delete_view(line);
            }
            return;
        }
        #[cfg(feature = "midi")]
        if self.port_list.is_some() {
            return;
        }
        if self.arrange.is_some() {
            return;
        }
        // A part's picture in a lane's label solos the part, or unsolos it.
        if let Some(part) = self.screen.icon_hit(x, y) {
            self.toggle_solo(part);
            return;
        }
        if let Some(track) = self.pad_hit(size, x, y) {
            self.toggle_drum_solo(track);
            return;
        }
        // Anywhere else on a lane opens its menu: its switches and settings.
        if let Some(letter) = self
            .screen
            .lane_area_hit(x, y)
            .and_then(|lane| Letter::from_index(usize::from(lane)))
        {
            self.open_lane_menu(letter, (wx, wy));
        }
    }

    /// A click on the song's screen at `(x, y)`, in the window's pixels.
    fn song_click(&mut self, _window: (f32, f32), x: f32, y: f32) {
        // What a finger came down on, before anything else can leave it behind.
        let pressed = self.pressed_note.take();
        // A click anywhere keeps a lane's name being typed; on a lane's label it names that
        // lane.
        self.finish_lane_naming(true);
        let frame = self.song_frame();
        let (wx, wy) = (x, y);
        let stage = frame.stage;
        let (size, x, y) = ((stage.w, stage.h), x - stage.x, y - stage.y);
        // The color guide: a click anywhere closes it.
        if self.color_guide {
            self.color_guide = false;
            return;
        }
        let overlay = self.overlay();
        // The keys sheet: a click on it turns the page, anywhere else closes it.
        if let Some(inside) = self.screen.help_hit(&self.text, size, &overlay, x, y) {
            let pages = self.screen.help_pages(&self.text, size, &overlay).max(1);
            self.keys_page = match (inside, self.keys_page) {
                (true, Some(page)) => Some((page.min(pages - 1) + 1) % pages),
                _ => None,
            };
            return;
        }
        match self.screen.choice_hit(&self.text, size, &overlay, x, y) {
            Some(ChoiceHit::Item(line)) if self.views_menu.is_some() => {
                return self.views_click(line);
            }
            #[cfg(feature = "midi")]
            Some(ChoiceHit::Item(line)) => return self.pick_port(line),
            Some(ChoiceHit::Outside) => {
                self.close_views();
                #[cfg(feature = "midi")]
                {
                    self.port_list = None;
                }
                return;
            }
            Some(_) => return,
            None => {}
        }
        // The folding menu, on a compact screen: unfolded, it takes every click.
        if let Some(hit) = self
            .menu_layer(&frame)
            .and_then(|menu| menu::hit(&menu, wx, wy))
            // Folded, its button takes a press anywhere in the bar under it.
            .or_else(|| {
                (!self.menu_open
                    && frame
                        .menu_reach
                        .is_some_and(|reach| pm_display::ui::inside(reach, wx, wy)))
                .then_some(MenuHit::Toggle)
            })
        {
            return self.menu_click(hit);
        }
        // Arrange's list of shapes takes the click wherever it lands: on a shape, it tries it and
        // stays open for the next; off it, it closes.
        if let Some(shapes) = self.shapes_list(&frame) {
            match shapes.hit(wx, wy) {
                Some(ShapesHit::Pick(index)) => self.try_shape(index),
                Some(ShapesHit::Close) => self.shapes_open = false,
                None => {}
            }
            return;
        }
        // The list of lanes hung from a lane box of the parts band takes the click wherever it
        // lands, and closes.
        if let Some(list) = self.band_lane_list(&frame) {
            self.band_lane = None;
            if let Some(LanesHit::PutPart { part, on }) = list.hit(wx, wy) {
                self.put_part(part, on);
            }
            return;
        }
        // A lane's menu takes the click wherever it lands: off it, it only closes.
        if let Some(menu) = self.lane_menu_popup(&frame) {
            if let Some(hit) = menu.hit(wx, wy) {
                self.lane_menu_click(hit);
            }
            return;
        }
        if let Some(hit) = frame.hit(wx, wy) {
            return self.frame_click(hit, &frame, wx);
        }
        if let Some(side) = self.side_panel(&frame)
            && side.covers(wx, wy)
        {
            if let Some(hit) = side.hit(wx, wy) {
                self.side_click(hit);
            }
            return;
        }
        if let Some(parts) = self.parts_panel(&frame) {
            if parts.covers(wx, wy) {
                if let Some(hit) = parts.hit(wx, wy) {
                    self.parts_click(hit, &parts, (wx, wy));
                }
                return;
            }
            // A click off the panel closes any open list or picker, as a click off it inside
            // does.
            self.close_lists();
            self.parts_color_open = None;
        }
        if let Some(lanes) = self.lanes_panel(&frame) {
            if lanes.covers(wx, wy) {
                if let Some(hit) = lanes.hit(wx, wy) {
                    self.lanes_click(hit);
                }
                return;
            }
            self.close_lists();
        }
        // A lane box of the parts band: the list of lanes to put its part on.
        if frame.parts_band.is_some()
            && let Some(hit) = self.loaded.as_ref().and_then(|l| l.band.box_hit(wx, wy))
        {
            self.band_lane = Some(hit);
            return;
        }
        // A row of the parts band: let go, the click picks its part; held, it sounds alone.
        if let Some(part) = self.band_hit(&frame, wx, wy) {
            self.band_press = Some(BandPress {
                part,
                at: Instant::now(),
                held: false,
            });
            return;
        }
        if frame.covers(wx, wy) {
            return;
        }
        // On a compact screen a tap on All parts' notes shows the next part family alone: a
        // finger picks no part there.
        if self.compact() && self.loaded.as_ref().is_some_and(Loaded::every) {
            self.cycle_family();
            return;
        }
        // While arranging the Stage is Arrange's; else a press by a divider drags it.
        if self.stage_press(x, y) {
            return;
        }
        // A lane's "⋯" opens its menu, as a right-click or a long press on the lane does: the
        // menu at a tap, for a touch screen.
        if let Some(letter) = self
            .screen
            .lane_more_hit(x, y)
            .and_then(|lane| Letter::from_index(usize::from(lane)))
        {
            self.open_lane_menu(letter, (wx, wy));
            return;
        }
        // A lane's dim hourglass makes it the lane wait mode waits on.
        if let Some(letter) = self
            .screen
            .lane_wait_hit(x, y)
            .and_then(|lane| Letter::from_index(usize::from(lane)))
        {
            self.set_wait_lane(letter, false);
            return;
        }
        // A part's picture in a lane's label picks the part, as its notes do; the rest of the
        // label names the lane.
        if let Some(part) = self.screen.icon_hit(x, y) {
            self.pick_from_stage(part);
            return;
        }
        if let Some(letter) = self
            .screen
            .lane_label_hit(x, y)
            .and_then(|lane| Letter::from_index(usize::from(lane)))
        {
            self.start_lane_naming(letter);
            return;
        }
        if let Some(track) = self.pad_hit(size, x, y) {
            self.toggle_drum_muted(track);
            return;
        }
        // A tap lands when the finger lifts: the part it picks is the one whose note the finger
        // came down on, not whatever has fallen under it since.
        let pressed = pressed
            .filter(|&(at, _)| at == (x, y))
            .map(|(_, part)| part);
        if let Some(part) = pressed.or_else(|| self.screen.lane_note_hit(x, y)) {
            self.pick_from_stage(part);
            return;
        }
        // Off a note, in a box of the grid or anywhere in a lane, each click picks the next
        // part falling there, round again.
        if let Some(parts) = self
            .screen
            .grid_box_hit(x, y)
            .or_else(|| self.screen.lane_box_hit(x, y))
        {
            let focus = self.loaded.as_ref().map(Loaded::focus);
            if let Some(part) = next_in_box(&parts, focus) {
                self.pick_from_stage(part);
            }
        }
    }

    /// The mouse wheel turned `steps` (up is positive) at `(x, y)` on the song's screen, in the
    /// window's pixels: over a list open over a panel, it scrolls the list; over the panel open at
    /// the side, it scrolls the panel.
    fn song_wheel(&mut self, _window: (f32, f32), (x, y): (f32, f32), steps: isize) {
        if self.menu_open {
            return;
        }
        let frame = self.song_frame();
        if self
            .shapes_list(&frame)
            .is_some_and(|shapes| shapes.covers(x, y))
        {
            let line = self.text.small().line_height() * 3.0;
            return self.scroll_shapes(-(steps as f32) * line);
        }
        let list = self
            .lane_menu_popup(&frame)
            .or_else(|| self.lanes_panel(&frame).and_then(|lanes| lanes.list))
            .map(|list| (list.covers(x, y), list.max_scroll()))
            .or_else(|| {
                self.parts_panel(&frame)
                    .and_then(|parts| parts.list)
                    .map(|list| (list.covers(x, y), list.max_scroll()))
            });
        if let Some((true, most)) = list {
            let line = self.text.small().line_height() * 3.0;
            self.list_scroll = (self.list_scroll - steps as f32 * line).clamp(0.0, most);
            return;
        }
        if self.on_panel(&frame, x, y) {
            let line = self.text.small().line_height() * 3.0;
            self.scroll_panel(-(steps as f32) * line);
            return;
        }
        if let (Some((band, shape)), Some(loaded)) = (frame.parts_band, &self.loaded)
            && pm_display::ui::inside(band, x, y)
        {
            loaded.band.scroll_by(-steps, shape);
        }
    }

    /// Drops any touch press, fling or drag in progress: called when the system takes a touch away
    /// (an edge swipe, the app switcher, a notification shade) or the window loses focus.
    fn cancel_touch(&mut self) {
        if self.band_press.take().is_some_and(|p| p.held) {
            self.sync_mutes();
        }
        self.touch = None;
        self.edge_touch = false;
        self.fingers.clear();
        self.fling = None;
        self.dragging = None;
        self.end_stage_drag();
        self.songs.scroll_grab = None;
        if let Some(state) = &mut self.parts_color_open {
            state.drag = None;
        }
        self.pointer.left();
    }

    /// Whether a touch press at `at` (pixels of a frame `size`) waits to be a drag or a tap: over
    /// the song list, an open list, and the song screen, but not the seek bar, which a finger drags
    /// as it is.
    fn touch_waits(&mut self, _window: (f32, f32), (x, y): (f32, f32)) -> bool {
        self.pressed_note = None;
        if self.browsing || self.list_open() {
            return true;
        }
        let frame = self.song_frame();
        // A finger on Arrange's list of shapes scrolls it, as one on a panel scrolls the panel.
        let on_shapes = self
            .shapes_list(&frame)
            .is_some_and(|shapes| shapes.covers(x, y));
        let on_menu = self
            .lane_menu_popup(&frame)
            .is_some_and(|menu| menu.covers(x, y));
        self.drag_on_panel = self.on_panel(&frame, x, y) || on_shapes || on_menu;
        let on_color_drag = self
            .parts_panel(&frame)
            .and_then(|parts| parts.hit(x, y))
            .is_some_and(|hit| matches!(hit, PartsHit::ColorField(_) | PartsHit::ColorHue(_)));
        // A divider, and while arranging a lane, follows the finger from the moment it lands.
        let stage = frame.stage;
        let on_stage = !self.drag_on_panel
            && frame.hit(x, y).is_none()
            && !frame.covers(x, y)
            && pm_display::ui::inside(stage, x, y);
        let grabs = on_stage && self.stage_grabs(x - stage.x, y - stage.y);
        let waits = frame.hit(x, y) != Some(FrameHit::Seek) && !on_color_drag && !grabs;
        if waits {
            let stage = frame.stage;
            let at = (x - stage.x, y - stage.y);
            self.pressed_note = self
                .screen
                .lane_note_hit_near(at.0, at.1, self.scale.pt(TOUCH_NOTE_SLOP_POINTS))
                .map(|part| (at, part));
        }
        waits
    }

    /// Whether a list is open over the screen: the language, views, Settings or port list.
    fn list_open(&self) -> bool {
        #[cfg(feature = "midi")]
        if self.port_list.is_some() {
            return true;
        }
        self.licenses.is_some()
            || self.scanner.is_some()
            || self.api_card.is_some()
            || self.language_list.is_some()
            || self.library_list.is_some()
            || (self.songs_lists_shown() && self.songs.list_open())
            || self.views_menu.is_some()
    }

    /// Whether the song list's own lists show on the screen in front: all of them over the song
    /// list, and over a song only the favorites folders' list, which answers clicks there too. The
    /// rest wait for the song list, which alone answers them: a newer release's offer, found while
    /// a song is open, drawn over the song would take no click.
    fn songs_lists_shown(&self) -> bool {
        self.browsing || self.songs.favorites_menu.is_some()
    }

    /// The pixels a dragging finger moves for one line of what it scrolls.
    /// The song list's line and a panel's are a pixel, so they follow the finger rather than
    /// jumping a line at a time.
    fn drag_line(&self) -> f32 {
        if self.licenses.is_some() || ((self.browsing || self.drag_on_panel) && !self.list_open()) {
            1.0
        } else {
            self.text.line_height() + 8.0
        }
    }

    /// A finger dragged `lines` lines, down when positive: moves the open list's line with the
    /// finger, or scrolls the song list (laid out as `layout`) or the panel open at the side,
    /// when the finger pressed on it, a pixel a line. A wheel turned up is a drag down, so a
    /// list's line, which a wheel moves the other way from the finger, takes it turned the other
    /// way.
    fn drag_scroll(&mut self, _window: (f32, f32), layout: &BrowserLayout, lines: isize) {
        if self.scroll_licenses(-(lines as f32)) {
            // The Licenses page took it.
        } else if self.choices_wheel(-lines) {
            // An open list took it.
        } else if self.browsing {
            let grid = Grid {
                cols: layout.cols,
                rows: layout.rows,
            };
            let row = layout.row_height().max(1.0);
            self.songs.browser.scroll_by(-(lines as f32) / row, grid);
        } else if self.drag_on_panel && self.pressed_on_shapes() {
            self.scroll_shapes(-(lines as f32));
        } else if self.drag_on_panel && self.pressed_on_lane_menu() {
            self.scroll_lane_menu(-(lines as f32));
        } else if self.drag_on_panel {
            self.scroll_panel(-(lines as f32));
        }
    }

    /// The seek bar dragged to `x` (pixels of a frame `size`): seeks there once it has moved far
    /// enough from the last place sought.
    fn drag_seek(&mut self, _window: (f32, f32), x: f32) {
        let Some(last) = self.dragging else {
            return;
        };
        let at = self.song_frame().seek_at(x);
        if at.abs_diff(last) >= DRAG_SEEK_US {
            self.send(Command::Seek(at));
            self.dragging = Some(at);
        }
    }
}

/// What a notice's button does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NoticeAction {
    /// Opens the audio output again.
    ReopenAudio,
}

/// The switches the panels show, used less often than the practice aids.
impl App {
    /// The next source of the chords on the lanes, `forward` or back (the View
    /// panel), remembered.
    fn step_roll_chords(&mut self, forward: bool) {
        self.roll_chords = self.roll_chords.step(forward);
        let choice = self.roll_chords;
        self.remember(|s| s.display.roll_chords = choice.name().to_owned());
        let no_chart = choice == RollChords::Chart
            && self
                .loaded
                .as_ref()
                .is_some_and(|l| l.song.chord_marks.is_empty());
        self.notify(if no_chart {
            say("notice-no-chords")
        } else {
            say_with(
                "notice-roll-chords",
                &[("value", say(roll_chords_key(choice)).into())],
            )
        });
    }

    /// The chord that last reached the keyboard named in each lane's corner, or not (the View
    /// panel), remembered.
    fn toggle_last_chord(&mut self) {
        self.last_chord = !self.last_chord;
        let on = self.last_chord;
        self.remember(|s| s.display.last_chord = on);
        self.notify(say(if on {
            "notice-last-chord-on"
        } else {
            "notice-last-chord-off"
        }));
    }

    /// The chord held on the MIDI instrument named above the keys, or not (the View
    /// panel), remembered.
    fn toggle_played_chord(&mut self) {
        self.played_chord = !self.played_chord;
        let on = self.played_chord;
        self.remember(|s| s.display.played_chord = on);
        if !on {
            self.played_chord_names = (None, None);
        }
        self.notify(say(if on {
            "notice-played-chord-on"
        } else {
            "notice-played-chord-off"
        }));
    }

    /// Moves the split that says which keys are the left hand a semitone, `up` or down, within
    /// the keys an instrument has; remembered.
    fn step_chord_split(&mut self, up: bool) {
        let (first, last) = settings::CHORD_SPLIT_RANGE.into_inner();
        let key = if up {
            self.chord_split.saturating_add(1).min(last)
        } else {
            self.chord_split.saturating_sub(1).max(first)
        };
        if key == self.chord_split {
            return;
        }
        self.chord_split = key;
        self.remember(|s| s.display.chord_split = key);
        self.notify(say_with(
            "notice-chord-split",
            &[("key", split_name(key).into())],
        ));
    }

    /// The falling notes a step later against the sound, or earlier (the Settings panel),
    /// remembered.
    fn step_note_timing(&mut self, later: bool) {
        let (first, last) = settings::NOTE_TIMING_RANGE.into_inner();
        let step = if later {
            settings::NOTE_TIMING_STEP
        } else {
            -settings::NOTE_TIMING_STEP
        };
        let ms = self.note_timing_ms.saturating_add(step).clamp(first, last);
        self.note_timing_ms = ms;
        self.remember(|s| s.display.note_timing_ms = ms);
        self.notify(say_with(
            "notice-note-timing",
            &[("ms", pm_display::signed_ms(ms).into())],
        ));
    }

    /// Names the chords held on either side of the split on the MIDI instrument, from `held`, one
    /// bit per key: the keys below the split (left hand) and the keys at or above it (right hand),
    /// as [`pm_song::name_held`] names them. Nothing while the setting is off, and nothing where a
    /// side's keys spell no chord.
    fn name_played_chord(&mut self, held: u128) {
        let names = if self.played_chord {
            split_played_chords(held, self.chord_split)
        } else {
            (None, None)
        };
        if names != self.played_chord_names {
            self.played_chord_names = names;
        }
    }

    /// The band of the player's own keyboard across the foot of the screen, or not (the View
    /// panel), remembered.
    fn toggle_input_keyboard(&mut self) {
        self.input_keyboard = !self.input_keyboard;
        let on = self.input_keyboard;
        self.remember(|s| s.display.input_keyboard = on);
        self.notify(say(if on {
            "notice-input-keyboard-on"
        } else {
            "notice-input-keyboard-off"
        }));
    }

    /// Takes the player's keyboard to the next of [the usual sizes](settings::INPUT_SIZES),
    /// `larger` or smaller; remembered. A range of its own, set in the settings file or with
    /// `--input-keys`, steps to the nearest size by how many keys it has.
    fn step_input_size(&mut self, larger: bool) {
        let keys = u16::from(self.input_last) - u16::from(self.input_first) + 1;
        let at = settings::INPUT_SIZES
            .iter()
            .position(|(size, first)| u16::from(*size) == keys && *first == self.input_first);
        let next = match at {
            Some(at) if larger => (at + 1).min(settings::INPUT_SIZES.len() - 1),
            Some(at) => at.saturating_sub(1),
            // Not one of the sizes: the nearest by how many keys it has, then a step from there.
            None => {
                let near = settings::INPUT_SIZES
                    .iter()
                    .position(|(size, _)| u16::from(*size) >= keys)
                    .unwrap_or(settings::INPUT_SIZES.len() - 1);
                if larger { near } else { near.saturating_sub(1) }
            }
        };
        let (size, first) = settings::INPUT_SIZES[next];
        let last = first.saturating_add(size - 1).min(127);
        if (first, last) == (self.input_first, self.input_last) {
            return;
        }
        (self.input_first, self.input_last) = (first, last);
        self.remember(|s| {
            s.display.input_first = first;
            s.display.input_last = last;
        });
        self.notify(say_with(
            "notice-input-size",
            &[("size", input_size_name(first, last).into())],
        ));
    }

    /// The keys of the player's own instrument, for [the band across the foot of the
    /// screen](pm_display::screen::Shown::input_keys): `None` while the setting is off, in a
    /// build without MIDI, and while no input is connected, since then there is nothing to show.
    /// A screenshot, which has no MIDI thread, draws it for the keys `--held` gives it.
    fn input_range(&self) -> Option<pm_display::keyboard::KeyRange> {
        #[cfg(feature = "midi")]
        {
            let reading = match &self.midi {
                Some(midi) => midi.input_open(),
                // A screenshot has no MIDI thread: its keys come from `--held`.
                None => self.screenshot_held.0 != 0,
            };
            (self.input_keyboard && reading).then_some(pm_display::keyboard::KeyRange {
                first: self.input_first,
                last: self.input_last,
            })
        }
        #[cfg(not(feature = "midi"))]
        return None;
    }

    /// What the View panel shows for the player's own keyboard: whether its band is drawn, and
    /// what it is set to, said in full. `None` without MIDI, where the player has no instrument.
    fn input_keyboard_setting(&self) -> Option<(bool, String)> {
        #[cfg(feature = "midi")]
        return Some((
            self.input_keyboard,
            input_size_name(self.input_first, self.input_last),
        ));
        #[cfg(not(feature = "midi"))]
        return None;
    }

    /// What the Settings panel shows for the chord played: whether it is named, and the split by
    /// its key's name. `None` without MIDI, where no instrument can be played.
    fn played_chord_setting(&self) -> Option<(bool, String)> {
        #[cfg(feature = "midi")]
        return Some((self.played_chord, split_name(self.chord_split)));
        #[cfg(not(feature = "midi"))]
        return None;
    }

    /// The note colors softened, or at full brightness (Shift+F3, or the View panel's Softer colors),
    /// remembered. Every scheme is softened alike, and so are the drum tracks, the keys the notes
    /// light and the Parts panel's colors, so the screen stays of a piece.
    /// Turns the falling notes' strength on or off, and remembers it.
    fn toggle_note_strength(&mut self) {
        self.note_strength = !self.note_strength;
        let on = self.note_strength;
        self.remember(|s| s.display.note_strength = on);
        self.notify(say(if on {
            "notice-note-strength-on"
        } else {
            "notice-note-strength-off"
        }));
    }

    /// Turns the bent-to notes on or off, and remembers it.
    fn toggle_bends(&mut self) {
        self.bends = !self.bends;
        let on = self.bends;
        self.remember(|s| s.display.bends = on);
        self.notify(say(if on {
            "notice-bends-on"
        } else {
            "notice-bends-off"
        }));
    }

    /// Turns the joining of a note and the key it bends to on or off, and remembers it.
    fn toggle_bend_join(&mut self) {
        self.bend_join = !self.bend_join;
        let on = self.bend_join;
        self.remember(|s| s.display.bend_join = on);
        self.notify(say(if on {
            "notice-bend-join-on"
        } else {
            "notice-bend-join-off"
        }));
    }

    /// Turns the darkening of sounding notes on or off, and remembers it.
    fn toggle_dim_sounding(&mut self) {
        self.dim_sounding = !self.dim_sounding;
        let on = self.dim_sounding;
        self.remember(|s| s.display.dim_sounding = on);
        self.notify(say(if on {
            "notice-dim-sounding-on"
        } else {
            "notice-dim-sounding-off"
        }));
    }

    /// Shows or hides a slash chord's bass on the lanes of chords that do not say, and
    /// remembers it.
    fn toggle_chord_bass(&mut self) {
        self.chord_bass = !self.chord_bass;
        let on = self.chord_bass;
        self.remember(|s| s.display.chord_bass = on);
        self.notify(say(if on {
            "notice-chord-bass-on"
        } else {
            "notice-chord-bass-off"
        }));
    }

    /// Turns a lane of chords' keys between the notes' colors and blue, and remembers it.
    fn toggle_chord_note_colors(&mut self) {
        self.chord_note_colors = !self.chord_note_colors;
        let on = self.chord_note_colors;
        self.remember(|s| s.display.chord_note_colors = on);
        self.notify(say(if on {
            "notice-chord-note-colors-on"
        } else {
            "notice-chord-note-colors-off"
        }));
    }

    /// Turns a staff chord lane's noteheads between the notes' colors and blue, and remembers it.
    fn toggle_staff_note_colors(&mut self) {
        self.staff_note_colors = !self.staff_note_colors;
        let on = self.staff_note_colors;
        self.remember(|s| s.display.staff_note_colors = on);
        self.notify(say(if on {
            "notice-staff-note-colors-on"
        } else {
            "notice-staff-note-colors-off"
        }));
    }

    /// Letters a fretted lane's neck with its notes, or not, and remembers it.
    fn toggle_neck_names(&mut self) {
        self.neck_names = !self.neck_names;
        let on = self.neck_names;
        self.remember(|s| s.display.neck_names = on);
        self.notify(say(if on {
            "notice-neck-names-on"
        } else {
            "notice-neck-names-off"
        }));
    }

    /// Shows or hides note letters beside a staff chord lane's noteheads, and remembers it.
    fn toggle_staff_names(&mut self) {
        self.staff_names = !self.staff_names;
        let on = self.staff_names;
        self.remember(|s| s.display.staff_names = on);
        self.notify(say(if on {
            "notice-staff-names-on"
        } else {
            "notice-staff-names-off"
        }));
    }

    /// Writes a staff lane's note lengths as note values or as lines, and remembers it.
    fn toggle_staff_durations(&mut self) {
        self.staff_durations = !self.staff_durations;
        let on = self.staff_durations;
        self.remember(|s| s.display.staff_durations = on);
        self.notify(say(if on {
            "notice-staff-durations-on"
        } else {
            "notice-staff-durations-off"
        }));
    }

    fn toggle_soft_colors(&mut self) {
        self.soft_colors = !self.soft_colors;
        let on = self.soft_colors;
        self.remember(|s| s.display.soft_colors = on);
        self.notify(say(if on {
            "notice-soft-colors-on"
        } else {
            "notice-soft-colors-off"
        }));
    }

    /// A line across the lanes at every beat, or not (the View panel), remembered.
    /// Notes played as they cross a line above the keys, or as they reach the keys (the View
    /// panel), remembered.
    fn toggle_hit_line(&mut self) {
        self.hit_line = !self.hit_line;
        let on = self.hit_line;
        self.remember(|s| s.display.hit_line = on);
        self.notify(say(if on {
            "notice-hit-line-on"
        } else {
            "notice-hit-line-off"
        }));
    }

    /// How large the letters of a chord sheet are (the View panel), remembered. The sheet's font is
    /// loaded at the new size when it is next drawn.
    fn set_sheet_size(&mut self, size: SheetSize) {
        self.sheet_size = size;
        self.sheet_text = std::cell::OnceCell::new();
        self.remember(|s| s.display.set_sheet_size(size));
        self.notify(say(match size {
            SheetSize::Small => "notice-sheet-size-small",
            SheetSize::Medium => "notice-sheet-size-medium",
            SheetSize::Large => "notice-sheet-size-large",
        }));
    }

    /// Where the play line stands on a staff lane (the View panel), remembered.
    fn set_staff_line(&mut self, line: StaffLine) {
        self.staff_line = line;
        self.remember(|s| s.display.set_staff_line(line));
        self.notify(say(match line {
            StaffLine::Quarter => "notice-staff-line-quarter",
            StaffLine::Third => "notice-staff-line-third",
            StaffLine::Half => "notice-staff-line-half",
        }));
    }

    /// All parts as a grid of a box per kind of instrument or as one lane (the View
    /// panel, Shift+A), remembered.
    fn toggle_every_grid(&mut self) {
        self.every_grid = !self.every_grid;
        let on = self.every_grid;
        self.remember(|s| s.display.every_grid = on);
        self.notify(say(if on {
            "notice-every-grid-on"
        } else {
            "notice-every-grid-off"
        }));
    }

    /// Opens the color picker under `part`'s number, over the rows; `was` closes it again where
    /// the same number is right-clicked twice.
    fn open_color_picker(&mut self, part: usize, was: Option<usize>) {
        if was == Some(part) {
            return;
        }
        let Some(color) = self
            .loaded
            .as_ref()
            .and_then(|l| l.part_colors().get(part).copied())
        else {
            return;
        };
        let (hue, sat, val) = pm_display::color::rgb_to_hsv(color);
        self.parts_color_open = Some(ColorPickerState {
            part,
            hue,
            sat,
            val,
            drag: None,
        });
    }

    /// Updates the open color picker's saturation and value (starting or continuing a drag when
    /// `drag` is `true`) and applies the resulting RGB color live.
    fn pick_color_field(&mut self, part: usize, sat: f32, val: f32, drag: bool) {
        let Some(state) = &mut self.parts_color_open else {
            return;
        };
        if state.part != part {
            return;
        }
        state.sat = sat;
        state.val = val;
        if drag {
            state.drag = Some(ColorDrag::Field);
        }
        let rgb = pm_display::color::hsv_to_rgb(state.hue, state.sat, state.val);
        if let Some(loaded) = &mut self.loaded {
            loaded.set_part_color(part, Some(rgb));
        }
        self.sync_part_colors();
    }

    /// Updates the open color picker's hue (starting or continuing a drag when `drag` is `true`)
    /// and applies the resulting RGB color live.
    fn pick_color_hue(&mut self, part: usize, hue: f32, drag: bool) {
        let Some(state) = &mut self.parts_color_open else {
            return;
        };
        if state.part != part {
            return;
        }
        state.hue = hue;
        if drag {
            state.drag = Some(ColorDrag::Hue);
        }
        let rgb = pm_display::color::hsv_to_rgb(state.hue, state.sat, state.val);
        if let Some(loaded) = &mut self.loaded {
            loaded.set_part_color(part, Some(rgb));
        }
        self.sync_part_colors();
    }

    /// Continues an active drag on the color picker's SV field or hue bar at window pixels `(x, y)`.
    fn drag_color(&mut self, x: f32, y: f32) {
        let Some(state) = self.parts_color_open else {
            return;
        };
        let Some(drag) = state.drag else {
            return;
        };
        let frame = self.song_frame();
        let Some(parts) = self.parts_panel(&frame) else {
            return;
        };
        match drag {
            ColorDrag::Field => {
                if let Some((sat, val)) = parts.color_field_at(x, y) {
                    self.pick_color_field(state.part, sat, val, false);
                }
            }
            ColorDrag::Hue => {
                if let Some(hue) = parts.color_hue_at(x) {
                    self.pick_color_hue(state.part, hue, false);
                }
            }
        }
    }

    /// Sets `part`'s color override (`None` returns to its automatic kind shade), updates the
    /// open picker's HSV coordinates to match, and updates the screen's note colors.
    fn set_part_color(&mut self, part: usize, color: Option<pm_display::color::Rgb>) {
        if let Some(loaded) = &mut self.loaded {
            loaded.set_part_color(part, color);
            if let Some(state) = &mut self.parts_color_open
                && state.part == part
                && let Some(&effective) = loaded.part_colors().get(part)
            {
                let (hue, sat, val) = pm_display::color::rgb_to_hsv(effective);
                state.hue = hue;
                state.sat = sat;
                state.val = val;
            }
        }
        self.sync_part_colors();
    }

    /// Gives the screen the loaded song's effective per-part colors.
    fn sync_part_colors(&mut self) {
        if let Some(loaded) = &self.loaded {
            self.screen.set_part_colors(loaded.part_colors());
        }
    }

    /// The grid's boxes falling as fast as the whole stage, or each at the whole lookahead (the
    /// View panel), remembered.
    fn toggle_grid_speed(&mut self) {
        self.grid_speed = !self.grid_speed;
        let on = self.grid_speed;
        self.remember(|s| s.display.grid_speed = on);
        self.notify(say(if on {
            "notice-grid-speed-on"
        } else {
            "notice-grid-speed-off"
        }));
    }

    /// The drums in the grid as a box of their own, their hits falling, or as a row of pads (the
    /// View panel, Shift+D), remembered.
    fn toggle_grid_drums(&mut self) {
        self.grid_drums = !self.grid_drums;
        let on = self.grid_drums;
        self.remember(|s| s.display.grid_drums = on);
        self.notify(say(if on {
            "notice-grid-drums-on"
        } else {
            "notice-grid-drums-off"
        }));
    }

    /// Combined timeline of the parts on the lanes under the seek bar, or not (the View panel),
    /// remembered.
    fn toggle_seek_timeline(&mut self) {
        self.seek_timeline = !self.seek_timeline;
        let on = self.seek_timeline;
        self.remember(|s| s.display.seek_timeline = on);
        self.notify(say(if on {
            "notice-seek-timeline-on"
        } else {
            "notice-seek-timeline-off"
        }));
    }

    /// The parts band's button (F1): on All parts, back to the Stage with the band shown; else
    /// the band shown or hidden. With lanes that is remembered; with none, for this song only.
    fn band_click(&mut self) {
        let Some(loaded) = &self.loaded else {
            return;
        };
        // From All parts the button shows the band: the Stage, with the band over it.
        let every = loaded.every();
        self.set_band(every || !self.band_wanted());
        if every {
            self.set_every(false);
        }
    }

    /// Shows the parts band over the Stage (`on`) or hides it: with lanes remembered, with none
    /// for this song only (the button, F1 and the API's `PUT /stage/band`).
    fn set_band(&mut self, on: bool) {
        let Some(loaded) = &self.loaded else {
            return;
        };
        if loaded.derived.on.contains(&true) {
            if self.parts_band != on {
                self.parts_band = on;
                self.remember(|s| s.display.parts_band = on);
            }
        } else {
            self.band_hidden = !on;
        }
        self.notify(say(if on {
            "notice-parts-band-on"
        } else {
            "notice-parts-band-off"
        }));
    }

    /// Whether the parts band is wanted over the Stage: while it has lanes, as [its switch]
    /// (App::parts_band) says; with none, unless hidden for this song.
    fn band_wanted(&self) -> bool {
        let Some(loaded) = &self.loaded else {
            return false;
        };
        if loaded.derived.on.contains(&true) {
            self.parts_band
        } else {
            !self.band_hidden
        }
    }

    /// How many rows the parts band has, where it shows: on the Stage, not on a compact screen,
    /// [while wanted](App::band_wanted). `None` where it does not show.
    fn parts_band_rows(&self) -> Option<usize> {
        let loaded = self.loaded.as_ref()?;
        if self.compact() || loaded.every() || !self.band_wanted() {
            return None;
        }
        Some(loaded.band.count())
    }

    /// The list of lanes hung from the parts band's lane box that was clicked, while it is open
    /// and the band shows: *No lane*, the lanes and *New lane*, the part's own lane checked.
    fn band_lane_list(&self, frame: &SongFrame) -> Option<ListPopup<LanesHit>> {
        let (part, anchor) = self.band_lane?;
        let (band, _) = frame.parts_band?;
        let loaded = self.loaded.as_ref()?;
        let lines = self.parts_lines();
        let lanes = self.lane_lines();
        let view = LanesView {
            lanes: &lanes,
            parts: &lines,
            cursor: None,
            opened: &self.lanes_opened,
            slim: self.lanes_slim,
            list: None,
            list_scroll: 0.0,
            free: loaded.lanes.free(),
            has_chart: loaded.has_chart(),
            has_lyrics: loaded.has_lyrics(),
            lyrics_taken: loaded.lanes.lyrics_lane(),
            arranging: false,
            remove_armed: None,
            timelines: None,
            editing: false,
            key: None,
            chord_part: None,
        };
        let items = pm_display::part_lane_items(words::locale(), &view, part);
        let within = FRect::new(
            band.x,
            band.y,
            frame.stage.w,
            frame.stage.y + frame.stage.h - band.y,
        );
        Some(ListPopup::new(
            &self.text,
            self.scale,
            anchor,
            within,
            &items,
            LanesHit::ListClose,
            0.0,
        ))
    }

    /// Solos `part` alone, from the parts band (a right-click, or a long press on a touch
    /// screen): every other part's Solo off; on one already soloed, its Solo off.
    fn band_solo(&mut self, part: usize) {
        let Some(loaded) = &mut self.loaded else {
            return;
        };
        let Some(was) = loaded.solo.get(part).copied() else {
            return;
        };
        loaded.solo.fill(false);
        loaded.solo[part] = !was;
        self.lanes_changed();
    }

    /// The part whose row of the parts band `frame` shows at `(x, y)`, in the window's pixels.
    fn band_hit(&self, frame: &SongFrame, x: f32, y: f32) -> Option<usize> {
        frame.parts_band?;
        self.loaded.as_ref()?.band.hit(x, y)
    }

    /// A press held on a row of the parts band long enough, at `now`: its part sounds alone.
    fn band_hold(&mut self, now: Instant) {
        if let Some(press) = &mut self.band_press
            && !press.held
            && now.duration_since(press.at) >= BAND_HOLD
        {
            press.held = true;
            self.sync_mutes();
        }
    }

    /// A press on the parts band let go: held, its part goes back to sounding as switched; a
    /// click picks it.
    fn end_band_press(&mut self) {
        let Some(press) = self.band_press.take() else {
            return;
        };
        if press.held {
            self.sync_mutes();
        } else {
            self.pick_from_stage(press.part);
        }
    }

    /// Folds a section of the View or Settings panel to its heading, or unfolds it, remembered.
    fn toggle_section(&mut self, section: PanelSection) {
        let mut folded = self.settings.display.folded_sections();
        if let Some(at) = folded.iter().position(|&s| s == section) {
            folded.remove(at);
        } else {
            folded.push(section);
        }
        self.remember(|s| s.display.set_folded_sections(&folded));
    }

    /// Folds every section of the panel open (`fold`), or unfolds them all, remembered.
    fn fold_sections(&mut self, fold: bool) {
        let Some(panel) = self.panel else {
            return;
        };
        let mut folded = self.settings.display.folded_sections();
        folded.retain(|s| s.panel() != panel);
        if fold {
            folded.extend(PanelSection::ALL.into_iter().filter(|s| s.panel() == panel));
        }
        self.panel_scroll = 0.0;
        self.remember(|s| s.display.set_folded_sections(&folded));
    }

    fn toggle_beat_lines(&mut self) {
        self.beat_lines = !self.beat_lines;
        let on = self.beat_lines;
        self.remember(|s| s.display.beat_lines = on);
        self.notify(say(if on {
            "notice-beat-lines-on"
        } else {
            "notice-beat-lines-off"
        }));
    }

    /// The lyrics above the notes on two stacked lines or one line side by side (the View panel),
    /// remembered.
    fn toggle_lyrics_two_lines(&mut self) {
        self.lyrics_two_lines = !self.lyrics_two_lines;
        let on = self.lyrics_two_lines;
        self.remember(|s| s.display.lyrics_two_lines = on);
        self.refresh_lyrics();
        self.notify(say(if on {
            "notice-lyrics-two-lines-on"
        } else {
            "notice-lyrics-two-lines-off"
        }));
    }

    /// Chords over the lyrics on, from the source chosen last, or off (the Settings list's
    /// line), remembered.
    fn toggle_chords(&mut self) {
        let chords = if self.lyric_chords == LyricChords::Off {
            match LyricChords::from_name(&self.settings.display.chords_source) {
                Some(LyricChords::Part) => LyricChords::Part,
                _ => LyricChords::Chart,
            }
        } else {
            LyricChords::Off
        };
        self.choose_lyric_chords(chords);
    }

    /// Which chords are drawn over the lyrics (the View panel): none, the song's chart, or the
    /// chords found in its chord part; remembered.
    fn choose_lyric_chords(&mut self, chords: LyricChords) {
        self.lyric_chords = chords;
        self.remember(|s| s.display.set_lyric_chords(chords));
        self.refresh_lyrics();
        let any = self.loaded.is_none() || self.lyric_chord_marks().is_some();
        self.notify(say(match (chords, any) {
            (LyricChords::Off, _) => "notice-chords-off",
            (LyricChords::Chart, true) => "notice-chords-on",
            (LyricChords::Chart, false) => "notice-no-chords",
            (LyricChords::Part, true) => "notice-chords-part",
            (LyricChords::Part, false) => "notice-no-chord-part",
        }));
    }

    /// The song's chord part as the Parts panel's button says it: the part's name, or Auto and
    /// the part it finds; `None` for a song with no part that names chords and none chosen.
    fn chord_part_label(&self) -> Option<String> {
        let loaded = self.loaded.as_ref()?;
        let name = |part: usize| {
            loaded
                .parts
                .parts
                .get(part)
                .map(|p| format!("{} {}", part + 1, words::instrument_name(&p.name)))
        };
        Some(match loaded.chord_part {
            Some(part) => name(part)?,
            None => match self.screen.chord_part(None).and_then(name) {
                Some(part) => say_with("settings-chord-part-auto", &[("part", part.into())]),
                None => say("settings-chord-part-none"),
            },
        })
    }

    /// The part the parts list's cursor is on as the song's chord part, or back to Auto when it
    /// already is (Shift+C).
    fn toggle_chord_part(&mut self) {
        let Some(loaded) = &self.loaded else {
            return;
        };
        let part = loaded.focus();
        let next = (loaded.chord_part != Some(part)).then_some(part);
        self.set_chord_part(next);
    }

    /// Makes `part` the song's chord part, or leaves it to the song with `None`: kept with the
    /// song's switches, so a view saves it, and said.
    fn set_chord_part(&mut self, part: Option<usize>) {
        let Some(loaded) = &mut self.loaded else {
            return;
        };
        loaded.chord_part = part;
        self.refresh_lyrics();
        let label = self.chord_part_label().unwrap_or_default();
        self.notify(say_with("notice-chord-part", &[("part", label.into())]));
    }

    /// A lane of chord names writing each in its root's pitch color, or in blue (the View
    /// panel), remembered.
    fn toggle_chord_name_colors(&mut self) {
        self.chord_name_colors = !self.chord_name_colors;
        let on = self.chord_name_colors;
        self.remember(|s| s.display.chord_name_colors = on);
        self.notify(say(if on {
            "notice-chord-name-colors-on"
        } else {
            "notice-chord-name-colors-off"
        }));
    }

    /// When the screen is kept from sleeping (Settings), remembered.
    fn choose_screen_on(&mut self, choice: ScreenOn) {
        if !SCREEN_ON_CHOICE || choice == self.screen_on {
            return;
        }
        self.screen_on = choice;
        self.remember(|s| choice.name().clone_into(&mut s.display.screen_on));
        self.notify(say(match choice {
            ScreenOn::Never => "notice-screen-on-never",
            ScreenOn::Playing => "notice-screen-on-playing",
            ScreenOn::Always => "notice-screen-on-always",
        }));
    }

    /// Each part's timeline in the Parts panel under its name, or none (G), remembered.
    fn toggle_timelines(&mut self) {
        self.timelines = !self.timelines;
        let on = self.timelines;
        self.remember(|s| s.display.part_timelines_under_names = on);
        self.notify(say(if on {
            "notice-part-timelines-on"
        } else {
            "notice-part-timelines-off"
        }));
    }

    /// The row of drum pads shown across the foot of the screen always, or only under the
    /// all-parts grid (D), remembered.
    fn toggle_drums_always(&mut self) {
        self.drums_always = !self.drums_always;
        let on = self.drums_always;
        self.remember(|s| s.display.drums_always = on);
        self.notify(say(if on {
            "notice-drums-always"
        } else {
            "notice-drums-with-part"
        }));
    }

    /// In which octaves wait mode takes a note (the Practice panel's Octaves), remembered: it is
    /// the player's keyboard's, not the song's.
    fn set_wait_octaves(&mut self, octaves: pm_display::WaitOctaves) {
        if let Some(command) = self.practice.set_wait_octaves(octaves) {
            self.send(command);
            self.remember(|s| s.practice.set_wait_octaves(octaves));
        }
        self.notify(say(match octaves {
            pm_display::WaitOctaves::Exact => "notice-wait-octaves-exact",
            pm_display::WaitOctaves::Near => "notice-wait-octaves-near",
            pm_display::WaitOctaves::Any => "notice-wait-octaves-any",
        }));
    }

    /// How long apart wait mode takes a chord's keys (the Practice panel's Chord time),
    /// remembered: it is how far along the player is, not the song's.
    fn set_wait_chord(&mut self, chord: pm_display::WaitChord) {
        if let Some(command) = self.practice.set_wait_chord(chord) {
            self.send(command);
            self.remember(|s| s.practice.set_wait_chord(chord));
        }
        self.notify(say(match chord {
            pm_display::WaitChord::Quick => "notice-wait-chord-quick",
            pm_display::WaitChord::Steady => "notice-wait-chord-steady",
            pm_display::WaitChord::Slow => "notice-wait-chord-slow",
        }));
    }

    /// Which keys of a note doubled in a chord wait mode goes on without (the Practice panel's
    /// Doubled notes), remembered: it is how far along the player is, not the song's.
    fn set_wait_doubles(&mut self, doubles: pm_display::WaitDoubles) {
        if let Some(command) = self.practice.set_wait_doubles(doubles) {
            self.send(command);
            self.remember(|s| s.practice.set_wait_doubles(doubles));
        }
        self.notify(say(match doubles {
            pm_display::WaitDoubles::All => "notice-wait-doubles-all",
            pm_display::WaitDoubles::NoBass => "notice-wait-doubles-no-bass",
            pm_display::WaitDoubles::One => "notice-wait-doubles-one",
        }));
    }

    /// The click a step louder or quieter (`]` and `[`), remembered.
    fn step_click_volume(&mut self, up: bool) {
        if let Some(command) = self.practice.step_click_volume(up) {
            self.send(command);
            let volume = self.practice.click_volume;
            self.remember(|s| s.practice.click_volume = volume);
        }
        self.notify(say_with(
            "notice-click-volume",
            &[("percent", self.practice.click_volume.into())],
        ));
    }

    /// Sends the song one step quieter or louder to the MIDI output, for an instrument that
    /// plays it louder than the person playing along on it. Remembered, since the instrument at
    /// the other end is the same from one run to the next.
    #[cfg(feature = "midi")]
    fn step_midi_level(&mut self, up: bool) {
        let Some(midi) = self.midi.as_mut() else {
            return;
        };
        let (notice, percent) = (midi.step_level(up), midi.level());
        self.remember(|s| s.midi.level = percent);
        self.notify(notice);
    }
}

/// The song list: [`SongList`] in `pm-machine-core`. What it tells is done
/// here, in [`App::heed`].
impl App {
    /// Does what the song list told since it was last asked: notices, problems, a song to open.
    fn heed(&mut self) {
        for told in self.songs.take_told() {
            match told {
                Told::Notice(text) => self.notify(text),
                Told::Problem(why) => self.song_problem = Some(why),
                Told::Fine => self.song_problem = None,
                Told::Problems(problems) => self.problems.extend(problems),
                Told::Browse => {
                    self.browsing = true;
                    self.songs.reload_lists();
                }
                Told::Back => self.browsing = false,
                Told::Open => self.open_selected(),
                Told::Load(path) => self.load(&path),
                Told::Scan(folder) => self.open_scanner(Some(folder)),
                Told::Page => self.open_page_card(),
                Told::Remote => self.open_remote_form(),
            }
        }
    }

    /// The song list's room in `canvas`, in pixels: the window's safe area, in whole pixels, as
    /// SDL's viewport takes it. On a tablet or a phone drawn edge to edge (Android from API 35)
    /// that keeps the list clear of the status and navigation bars and of a camera cutout; on a
    /// computer it is the whole window. Read from the window each time, so a
    /// turn of the device or a change of its bars lays the list out again at the next frame.
    fn songs_rect(&self, canvas: &WindowCanvas) -> FRect {
        let (w, h) = canvas.output_size().unwrap_or((1280, 720));
        pm_machine_core::window::safe_area_pixels(canvas, self.faked_safe_area)
            .room((w as f32, h as f32))
    }

    /// A point in `canvas`'s pixels, as the song list's layout reads it: from its room's top left
    /// ([`App::songs_rect`]).
    fn in_songs(&self, canvas: &WindowCanvas, (x, y): (f32, f32)) -> (f32, f32) {
        let room = self.songs_rect(canvas);
        (x - room.x, y - room.y)
    }

    /// A right-click, or a long press, at `at` in `canvas`'s pixels on the song list: a
    /// favorites folder's chip opens the folder's list. Whether it acted.
    fn browser_right_click(&mut self, canvas: &WindowCanvas, at: (f32, f32)) -> bool {
        let layout = self.browser_layout(canvas);
        let at = self.in_songs(canvas, at);
        let acted = self.songs.right_click(&layout, at);
        self.heed();
        acted
    }

    /// The song list's layout in its room of `canvas` ([`App::songs_rect`]), from the room's top
    /// left.
    fn browser_layout(&self, canvas: &WindowCanvas) -> BrowserLayout {
        let room = self.songs_rect(canvas);
        self.songs.layout(
            &self.text,
            (room.w, room.h),
            self.scale,
            self.settings.display.song_table,
            self.loaded.is_some(),
            pm_machine_core::tv::is_tv() || self.api_address.is_some(),
        )
    }

    /// The songs in view of the song list in a frame of `canvas`.
    fn grid(&self, canvas: &WindowCanvas) -> Grid {
        let layout = self.browser_layout(canvas);
        Grid {
            cols: layout.cols,
            rows: layout.rows,
        }
    }

    fn draw_browser(&self, canvas: &mut WindowCanvas) -> Result<(), sdl3::Error> {
        let layout = self.browser_layout(canvas);
        let notice = self
            .notice
            .as_ref()
            .filter(|(_, at)| at.elapsed() < NOTICE_FOR)
            .map(|(notice, _)| notice.as_str());
        let shown = song_list::Shown {
            product: "PianoMachine",
            scale: self.scale,
            back: self.loaded.is_some(),
            typing: self.wants_text()
                && self.language_list.is_none()
                && self.library_list.is_none()
                && !self.songs.picking(),
            messages: self.messages(),
            notice,
            choices: self.choices(),
            pointer: self.pointer.at().map(|at| self.in_songs(canvas, at)),
            battery: self.battery.0,
        };
        // Drawn in its room; the clear still fills the whole window, so the safe area's edges are
        // the list's background.
        let room = self.songs_rect(canvas);
        // A television's highlight above the songs, while no list is open over them.
        let highlight = self
            .songs_highlight
            .filter(|_| self.choices().is_none())
            .and_then(|hit| pm_display::highlight::rect_of(&[layout.chrome()], hit));
        pm_machine_core::window::draw_in(canvas, room, |canvas| {
            self.songs.draw(canvas, &self.text, &layout, shown)?;
            match highlight {
                Some(rect) => pm_display::highlight::draw(canvas, rect, self.scale, false),
                None => Ok(()),
            }
        })
    }

    /// A click on the song list at `(x, y)`, laid out as `layout`.
    fn browser_click(&mut self, layout: &BrowserLayout, x: f32, y: f32) {
        self.songs
            .click(&self.text, layout, (x, y), &mut self.settings);
        self.heed();
    }

    /// A key pressed in the song list, with `keymod` held. Returns `false` to quit.
    fn browser_key(
        &mut self,
        key: Keycode,
        keymod: Mod,
        grid: Grid,
        canvas: &WindowCanvas,
    ) -> bool {
        if pm_machine_core::tv::is_tv() && !self.songs.list_open() {
            // BACK takes the highlight back to the songs first, then clears a search.
            if key == Keycode::Escape && self.songs_highlight.is_some() {
                self.songs_highlight = None;
                return true;
            }
            if self.songs_remote_key(key, grid, canvas) {
                return true;
            }
        }
        let back = self.loaded.is_some();
        let going = self.songs.key(key, keymod, grid, back, &mut self.settings);
        self.heed();
        going
    }

    /// A television's remote on the song list ([`remote::songs_key`]): Up from the first line
    /// reaches the search and the filters, the arrows move over them, OK presses one as a click
    /// does, and Down from them gives the highlight back to the songs. Returns whether it took
    /// `key`.
    fn songs_remote_key(&mut self, key: Keycode, grid: Grid, canvas: &WindowCanvas) -> bool {
        use pm_display::highlight::{rect_of, step};
        use remote::SongsAct;
        let first_line = self.songs.browser.selected < grid.cols.max(1);
        let Some(act) = remote::songs_key(self.songs_highlight, first_line, key) else {
            return false;
        };
        let layout = self.browser_layout(canvas);
        let chrome = [layout.chrome()];
        match (act, self.songs_highlight) {
            (SongsAct::Up, _) => {
                // On the filter shown, else the search.
                let filter = BrowserHit::Filter(self.songs.browser.filter);
                self.songs_highlight = Some(if rect_of(&chrome, filter).is_some() {
                    filter
                } else {
                    BrowserHit::Search
                });
            }
            (SongsAct::Move(direction), Some(from)) => {
                match step(&chrome, None, from, direction, remote::reaches_songs) {
                    Some(to) => self.songs_highlight = Some(to),
                    None if direction == pm_display::ui::Direction::Down => {
                        self.songs_highlight = None;
                    }
                    None => {}
                }
            }
            (SongsAct::Press, Some(hit)) => {
                if let Some(r) = rect_of(&chrome, hit) {
                    self.browser_click(&layout, r.x + r.w / 2.0, r.y + r.h / 2.0);
                }
                if hit == BrowserHit::Back {
                    self.songs_highlight = None;
                }
            }
            (SongsAct::Move(_) | SongsAct::Press, None) => return false,
        }
        true
    }

    /// Adds the package at `path` to the song list, and shows it.
    fn add_package(&mut self, path: &Path) {
        // What it said is shown by `heed`, from the song list.
        let _said = self.songs.add_package(path, &self.settings);
        self.heed();
    }

    /// A song's star, or Ctrl+D, for song `index` of the catalog.
    fn toggle_favorite(&mut self, index: usize) {
        self.songs.toggle_favorite(index);
        self.heed();
    }

    /// A key pressed on either screen while the favorites folders' list may be open. Returns
    /// whether the key was taken: the open list takes every key.
    fn favorites_key(&mut self, key: Keycode, keymod: Mod) -> bool {
        let taken = self.songs.favorites_key(key, keymod);
        self.heed();
        taken
    }

    /// A left click while the favorites folders' list is open, at `(x, y)` in the window's
    /// pixels, with `room` the song list's ([`App::songs_rect`]): a line picks, outside closes it.
    /// Returns whether the list was open to take it.
    fn favorites_click(&mut self, room: FRect, x: f32, y: f32) -> bool {
        let Some(menu) = &self.songs.favorites_menu else {
            return false;
        };
        let view = menu.view(&self.songs.browser.folders);
        let hit = if self.browsing {
            let size = ((room.w, room.h), self.scale);
            pm_display::browser_choice_hit(&self.text, size, &view, x - room.x, y - room.y)
        } else {
            let frame = self.song_frame();
            let stage = frame.stage;
            let overlay = self.overlay();
            self.screen
                .choice_hit(
                    &self.text,
                    (stage.w, stage.h),
                    &overlay,
                    x - stage.x,
                    y - stage.y,
                )
                .unwrap_or(ChoiceHit::Outside)
        };
        self.songs.favorites_click(hit);
        self.heed();
        true
    }

    /// Shows the system's dialogs the song list asked for, and does what those that answered
    /// gave.
    fn ask_songs(&mut self, window: &sdl3::video::Window) {
        self.songs.ask(window, &mut self.settings);
        self.heed();
    }
}

/// The song views: see [`views`] and [`views_menu`].
impl App {
    /// Opens the Views list over the song: V, or the strip's Views button.
    fn open_views(&mut self) {
        let Some(loaded) = &self.loaded else {
            return;
        };
        if !self.views.keeps() {
            return self.notify(say("views-none-kept"));
        }
        let Some(hash) = loaded.hash.clone() else {
            return self.notify(say("views-no-hash"));
        };
        // Read again: another computer may have changed them through a synced views folder. The
        // view put back is found again by its name.
        let applied = self
            .applied_view
            .and_then(|i| self.song_views.views.get(i))
            .map(|v| v.name.clone());
        self.song_views = self.views.load(&hash);
        self.applied_view =
            applied.and_then(|name| self.song_views.views.iter().position(|v| v.name == name));
        #[cfg(feature = "midi")]
        {
            self.port_list = None;
        }
        self.views_menu = Some(Menu::list());
    }

    /// Closes the Views list, keeping a name being typed.
    fn close_views(&mut self) {
        if self.views_menu.as_ref().is_some_and(Menu::renaming) {
            self.finish_rename(true);
        }
        self.views_menu = None;
    }

    /// A key pressed while the Views list or the import question is open, with `keymod` held: it
    /// takes every key.
    fn views_key(&mut self, key: Keycode, keymod: Mod) {
        let list = self.view_lines().len();
        let count = self.song_views.views.len();
        let Some(menu) = &mut self.views_menu else {
            return;
        };
        if menu.renaming() {
            match key {
                Keycode::Return | Keycode::KpEnter => self.finish_rename(true),
                Keycode::Escape => self.finish_rename(false),
                Keycode::Backspace => menu.backspace(typing::erases_all(keymod)),
                _ => {}
            }
            return;
        }
        match key {
            Keycode::Up => menu.move_by(-1, list),
            Keycode::Down => menu.move_by(1, list),
            Keycode::PageUp | Keycode::Home => menu.move_by(isize::MIN / 2, list),
            Keycode::PageDown | Keycode::End => menu.move_by(isize::MAX / 2, list),
            Keycode::Return | Keycode::KpEnter => {
                let line = menu.selected();
                self.views_click(line);
            }
            Keycode::Escape | Keycode::V if matches!(menu, Menu::Import { .. }) => {
                self.answer_import(Answer::Cancel);
            }
            Keycode::Escape if matches!(menu, Menu::Share { .. }) => self.close_shared_views(),
            Keycode::Escape | Keycode::V => self.views_menu = None,
            Keycode::F2 if menu.selected() < count => {
                let name = self.song_views.views[menu.selected()].name.clone();
                menu.start_rename(name);
            }
            Keycode::Delete if menu.selected() < count => {
                let line = menu.selected();
                self.delete_view(line);
            }
            key => {
                if let Some(view) = part_key(key).filter(|&v| v < count)
                    && matches!(menu, Menu::List { .. })
                {
                    self.apply_view(view);
                }
            }
        }
    }

    /// Line `line` of the open list chosen, by Enter or a click.
    fn views_click(&mut self, line: usize) {
        match &self.views_menu {
            Some(Menu::Import { .. }) => self.answer_import(views_menu::answer(line)),
            Some(Menu::Share { .. }) => self.close_shared_views(),
            Some(Menu::List { .. }) => {
                if self.views_menu.as_ref().is_some_and(Menu::renaming) {
                    self.finish_rename(true);
                }
                match self.view_lines().get(line) {
                    Some(&Line::View(view)) => {
                        self.apply_view(view);
                    }
                    Some(&Line::Update(view)) => self.update_view(view),
                    Some(Line::Save) => self.save_new_view(),
                    Some(Line::SaveTo) => self.want_folder(FolderFor::Export),
                    Some(Line::LoadFrom) => self.want_folder(FolderFor::Import),
                    Some(Line::Share) => self.share_views(),
                    Some(Line::Scan) => self.open_scanner(None),
                    None => {}
                }
            }
            None => {}
        }
    }

    /// Shows the song's views as a QR code in place of the Views list, or says why it cannot.
    fn share_views(&mut self) {
        let Some(hash) = self.loaded.as_ref().and_then(|l| l.hash.clone()) else {
            return self.notify(say("views-no-hash"));
        };
        let shared = views::SongViews {
            views_version: views::CURRENT_VIEWS_VERSION,
            title: self.title.clone(),
            views: self.song_views.views.clone(),
        };
        let qr = serde_json::to_string(&shared)
            .ok()
            .and_then(|json| share::views_link(&hash, &json).ok())
            .and_then(|link| QrMatrix::encode_with_level(&link, pm_display::EcLevel::L));
        match qr {
            Some(qr) => {
                self.views_menu = Some(Menu::Share {
                    title: self.title.clone(),
                    count: shared.views.len(),
                    qr: Arc::new(qr),
                });
            }
            None => self.notify(say("views-share-too-large")),
        }
    }

    /// Back from the views' QR code to the Views list, on the line that showed it.
    fn close_shared_views(&mut self) {
        let line = self.view_lines().iter().position(|l| *l == Line::Share);
        self.views_menu = Some(Menu::list_at(line.unwrap_or(0)));
    }

    /// Takes a link of the app's that the song list gave back, opened or read off a QR code (see
    /// `share`), whichever way it came.
    fn take_opened(&mut self, link: song_list::Opened) {
        match link {
            song_list::Opened::Views(views) => self.receive_views(&views),
            song_list::Opened::Remote(remote) => self.open_remote_link(remote),
        }
    }

    /// Takes an app to control, its address card's second code: this app becomes its remote, as
    /// the song list's Remote does with the address and code typed.
    fn open_remote_link(&mut self, link: share::RemoteLink) {
        self.open_remote(pm_machine_core::remote::RemoteTarget {
            host: link.host.to_string(),
            port: link.port,
            code: link.code,
        });
    }

    /// Takes a song's views read off a QR code (see `share`): each replaces the view of its name
    /// here or is added, and none here is taken away; then says what changed.
    fn receive_views(&mut self, code: &share::ViewsCode) {
        let (Ok(said) | Err(said)) = self.take_views(&code.song, &code.json);
        self.notify(said);
    }

    /// Adds the views of `json`, a song's views file, to the views kept for the song whose id is
    /// `song`, as [`App::receive_views`] does a QR code's: a view of a name the song has replaces
    /// it, the others are added. Returns what it said, or why nothing was kept.
    fn take_views(&mut self, song: &str, json: &str) -> Result<String, String> {
        let Some(theirs) = serde_json::from_str::<views::SongViews>(json).ok() else {
            return Err(say("share-damaged"));
        };
        if !self.views.keeps() {
            return Err(say("views-none-kept"));
        }
        let done = match self.views.receive(song, &theirs) {
            Ok(done) => done,
            Err(e) => {
                tracing::warn!(song, "cannot keep the views received: {e}");
                return Err(say_with(
                    "views-cannot-save",
                    &[("error", e.to_string().into())],
                ));
            }
        };
        let open = self.loaded.as_ref().and_then(|l| l.hash.as_deref()) == Some(song);
        if open && done.changed() {
            self.song_views = self.views.load(song);
        }
        let listed =
            (self.songs.catalog.songs.iter()).find(|s| share::key_hash(&s.key) == Some(song));
        let title = listed.map_or_else(|| theirs.title.clone(), |s| s.title.clone());
        let count = done.added + done.replaced;
        Ok(if !done.changed() {
            say_with("views-received-same", &[("title", title.into())])
        } else if listed.is_none() && !open {
            say_with("views-received-kept", &[("count", count.into())])
        } else {
            say_with(
                "views-received",
                &[("count", count.into()), ("title", title.into())],
            )
        })
    }

    /// Text typed while a view is renamed.
    fn type_view_name(&mut self, text: &str) {
        if let Some(menu) = &mut self.views_menu {
            menu.type_text(text);
        }
    }

    /// Writes the song's views; false, with a notice, when they cannot be.
    fn save_views(&mut self) -> bool {
        if self.loaded.as_ref().is_none_or(|l| l.hash.is_none()) {
            return false;
        }
        match self.write_views() {
            Ok(()) => true,
            Err(why) => {
                self.notify(why);
                false
            }
        }
    }

    /// Writes the song's views, or says why they cannot be.
    fn write_views(&mut self) -> Result<(), String> {
        let Some(hash) = self.loaded.as_ref().and_then(|l| l.hash.clone()) else {
            return Err(say("views-no-hash"));
        };
        self.song_views.title.clone_from(&self.title);
        self.views.save(&hash, &self.song_views).map_err(|e| {
            tracing::warn!(song = &*hash, "cannot save the views: {e}");
            say_with("views-cannot-save", &[("error", e.to_string().into())])
        })
    }

    /// The view put back, if the parts or layout options have changed since: its index.
    fn changed_view(&self) -> Option<usize> {
        let index = self.applied_view?;
        let view = self.song_views.views.get(index)?;
        let loaded = self.loaded.as_ref()?;
        (!loaded.shows(view)).then_some(index)
    }

    /// The Views list's lines as they are now.
    fn view_lines(&self) -> Vec<Line> {
        views_menu::lines(self.song_views.views.len(), self.changed_view())
    }

    /// Saves the parts as they are now into view `index`, keeping its name and place.
    fn update_view(&mut self, index: usize) {
        let Some(old) = self.song_views.views.get(index).cloned() else {
            return;
        };
        let Some(loaded) = self.loaded.as_ref() else {
            return;
        };
        self.song_views.views[index] = loaded.capture(old.name.clone());
        if self.save_views() {
            self.applied_view = Some(index);
            self.views_menu = None;
            self.notify(say_with(
                "views-saved-changes",
                &[("name", old.name.as_str().into())],
            ));
        } else {
            self.song_views.views[index] = old;
        }
    }

    /// Saves the parts as they are as a new view, named "View N", and selects it in the list.
    fn save_new_view(&mut self) {
        let Some(loaded) = &self.loaded else {
            return;
        };
        let name = views::next_name(&self.song_views, &say("views-default-name"));
        self.song_views.views.push(loaded.capture(name.clone()));
        let index = self.song_views.views.len() - 1;
        if self.save_views() {
            self.applied_view = Some(index);
            self.views_menu = Some(Menu::list_at(index));
            self.notify(say_hint_with(
                "views-saved-new",
                "views-saved-new-touch",
                &[("name", name.as_str().into())],
            ));
        } else {
            self.song_views.views.pop();
        }
    }

    /// Puts view `index` back: the grouping first, which opens the song again where it was, then
    /// the lanes and every part's lane and switches. Closes the list. Returns what it said.
    fn apply_view(&mut self, index: usize) -> Option<String> {
        let view = self.song_views.views.get(index).cloned()?;
        let wanted = if view.by_channel {
            Grouping::ByChannel
        } else {
            Grouping::Curated
        };
        if self
            .loaded
            .as_ref()
            .and_then(Loaded::grouping)
            .is_some_and(|grouping| grouping != wanted)
        {
            self.set_grouping(wanted);
        }
        let loaded = self.loaded.as_mut()?;
        let missing = loaded.apply(&view);
        self.close_lists();
        self.sync_part_colors();
        self.lanes_changed();
        self.applied_view = Some(index);
        self.views_menu = None;
        let name = view.name.as_str().into();
        let said = match missing {
            0 => say_with("views-applied", &[("name", name)]),
            n => say_with(
                "views-applied-missing",
                &[("name", name), ("count", n.into())],
            ),
        };
        self.notify(said.clone());
        Some(said)
    }

    /// Ends the renaming: with `keep`, the name typed is the view's (" 2" after it when another
    /// view has it; an empty one keeps the old name), and it is saved.
    fn finish_rename(&mut self, keep: bool) {
        let Some(menu) = &mut self.views_menu else {
            return;
        };
        let (view, typed) = (menu.selected(), menu.end_rename());
        let Some(typed) = typed.filter(|_| keep) else {
            return;
        };
        let typed = typed.trim();
        if typed.is_empty() || view >= self.song_views.views.len() {
            return;
        }
        let others: Vec<&str> = self
            .song_views
            .views
            .iter()
            .enumerate()
            .filter(|&(i, _)| i != view)
            .map(|(_, v)| v.name.as_str())
            .collect();
        let name = views::unused_name(typed, &others);
        let old = std::mem::replace(&mut self.song_views.views[view].name, name.clone());
        if old != name && !self.save_views() {
            self.song_views.views[view].name = old;
        }
    }

    /// Deletes view `index` on the second ask within [`views_menu::DELETE_CONFIRM_FOR`]; the
    /// first only asks for it, selecting it and saying how to confirm.
    fn delete_view(&mut self, index: usize) {
        let Some(menu) = &mut self.views_menu else {
            return;
        };
        let Some(name) = self.song_views.views.get(index).map(|v| v.name.clone()) else {
            return;
        };
        if menu.delete_armed() != Some(index) {
            menu.ask_delete(index);
            return self.notify(say_with(
                "views-delete-confirm",
                &[("name", name.as_str().into())],
            ));
        }
        let removed = self.song_views.views.remove(index);
        if !self.save_views() {
            self.song_views.views.insert(index, removed);
            return;
        }
        self.applied_view = match self.applied_view {
            Some(applied) if applied == index => None,
            Some(applied) if applied > index => Some(applied - 1),
            other => other,
        };
        let last = self.view_lines().len() - 1;
        self.views_menu = Some(Menu::list_at(index.min(last)));
        self.notify(say_with("views-deleted", &[("name", name.as_str().into())]));
    }

    /// The views folder, where the views live, if this run keeps any.
    fn views_folder(&self) -> Option<PathBuf> {
        self.views.dir().map(Path::to_path_buf)
    }

    /// Asks the system for a folder, closing the list that asked.
    fn want_folder(&mut self, purpose: FolderFor) {
        self.views_menu = None;
        if self.folder_pick.is_none() {
            self.folder_wanted = Some(purpose);
        }
    }

    /// Keeps the views in `folder` from now on, remembered in the settings; when the old views
    /// folder has views, asks whether to bring them along.
    fn change_views_folder(&mut self, folder: PathBuf) {
        let shown = views::short_path(&folder);
        let old = std::mem::replace(&mut self.views, views::Store::at(folder.clone()));
        let chosen = folder.to_string_lossy().into_owned();
        self.remember(|s| s.views_folder = Some(chosen));
        if let Some(hash) = self.loaded.as_ref().and_then(|l| l.hash.as_deref()) {
            self.song_views = self.views.load(hash);
        }
        self.applied_view = None;
        let moving = old
            .dir()
            .filter(|dir| *dir != folder.as_path() && old.has_views())
            .and_then(|dir| self.views.plan_import(dir).ok())
            .filter(|plan| !plan.new.is_empty() || !plan.differ.is_empty());
        match moving {
            Some(plan) => self.views_menu = Some(Menu::moving(plan)),
            None => self.notify(say_with("views-folder-now", &[("folder", shown.into())])),
        }
    }

    /// Does what the folder dialog's answer was for, once it has one; a cancelled dialog does
    /// nothing.
    fn poll_folder(&mut self) {
        let Some((purpose, answered)) = &self.folder_pick else {
            return;
        };
        let picked = match answered.try_recv() {
            Ok(picked) => picked,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => None,
        };
        let purpose = *purpose;
        self.folder_pick = None;
        let Some(folder) = picked else {
            return;
        };
        self.use_folder(purpose, folder);
    }

    /// Saves every song's views to `folder`, loads its views, or keeps the views in it from now
    /// on.
    fn use_folder(&mut self, purpose: FolderFor, folder: PathBuf) {
        let shown = views::short_path(&folder);
        match purpose {
            FolderFor::Choose => self.change_views_folder(folder),
            FolderFor::Export => match self.views.export(&folder) {
                Ok(songs) => self.notify(say_with(
                    "views-exported",
                    &[("count", songs.into()), ("folder", shown.into())],
                )),
                Err(e) => {
                    tracing::warn!(folder = %folder.display(), "cannot export the views: {e}");
                    self.notify(say_with(
                        "views-cannot-export",
                        &[("error", e.to_string().into())],
                    ));
                }
            },
            FolderFor::Import => match self.views.plan_import(&folder) {
                Ok(plan) if plan.differ.is_empty() => self.finish_import(&plan, false),
                Ok(plan) => self.views_menu = Some(Menu::import(plan)),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    self.notify(say_with(
                        "views-nothing-to-import",
                        &[("folder", shown.into())],
                    ));
                }
                Err(e) => {
                    tracing::warn!(folder = %folder.display(), "cannot import the views: {e}");
                    self.notify(say_with(
                        "views-cannot-read",
                        &[("folder", shown.into()), ("error", e.to_string().into())],
                    ));
                }
            },
        }
    }

    /// The player's answer to the import question.
    fn answer_import(&mut self, answer: Answer) {
        let Some(Menu::Import { plan, moving, .. }) = self.views_menu.take() else {
            return;
        };
        match answer {
            Answer::Append => self.finish_import(&plan, false),
            Answer::Overwrite => self.finish_import(&plan, true),
            Answer::Cancel if moving => self.notify(say("views-left-in-old")),
            Answer::Cancel => self.notify(say("views-nothing-imported")),
        }
    }

    /// Writes what `plan` brought, appending to or with `overwrite` replacing the views that
    /// differ, and reads the open song's views again.
    fn finish_import(&mut self, plan: &views::ImportPlan, overwrite: bool) {
        match self.views.import(plan, overwrite) {
            Ok(done) => {
                if let Some(hash) = self.loaded.as_ref().and_then(|l| l.hash.as_deref()) {
                    self.song_views = self.views.load(hash);
                    self.applied_view = None;
                }
                let mut said = say_with(
                    if overwrite {
                        "views-imported-overwritten"
                    } else {
                        "views-imported-appended"
                    },
                    &[
                        ("new", done.new.into()),
                        ("changed", done.changed.into()),
                        ("same", plan.same.into()),
                    ],
                );
                if plan.unreadable > 0 {
                    said.push_str(&say_with(
                        "views-not-views",
                        &[("count", plan.unreadable.into())],
                    ));
                }
                self.notify(said);
            }
            Err(e) => {
                tracing::warn!("cannot bring in the views: {e}");
                self.notify(say_with(
                    "views-cannot-bring",
                    &[("error", e.to_string().into())],
                ));
            }
        }
    }
}

/// The panels' view of the practice aids, the lyrics and the note names shown or not, the
/// chords, beat lines and drum tracks, at `now_us` of `loaded`, playing or not, and how its parts
/// are grouped.
fn controls(
    practice: &Practice,
    (lyrics, names, repeats, neck_names, (staff_names, staff_durations), auto_fit): (
        bool,
        bool,
        bool,
        bool,
        (bool, bool),
        bool,
    ),
    (chords, roll_chords, beat_lines): (LyricChords, RollChords, bool),
    drums_always: bool,
    (
        scheme,
        soft_colors,
        note_strength,
        dim_sounding,
        (bends, bend_join),
        chord_note_colors,
        staff_note_colors,
        chord_bass,
    ): (Scheme, bool, bool, bool, (bool, bool), bool, bool, bool),
    (now_us, playing): (u64, bool),
    loaded: &Loaded,
) -> Controls {
    Controls {
        chord_name_colors: false,
        part_timelines: false,
        by_channel: loaded.grouping().map(|g| g == Grouping::ByChannel),
        duration_us: loaded.song.duration_us,
        scheme,
        soft_colors,
        note_strength,
        dim_sounding,
        bends,
        bend_join,
        chord_note_colors,
        staff_note_colors,
        chord_bass,
        speed: practice.speed,
        transpose: practice.transpose,
        loop_a: practice.loop_a,
        loop_b: practice.loop_b,
        metronome: practice.metronome,
        count_in: practice.count_in,
        wait: practice.wait,
        wait_octaves: practice.wait_octaves,
        wait_chord: practice.wait_chord,
        wait_doubles: practice.wait_doubles,
        // Said by the app, which knows the input ([`App::wait_input`]).
        wait_input: false,
        lyrics,
        names,
        repeats,
        neck_names,
        staff_names,
        staff_durations,
        auto_fit,
        now_us,
        playing,
        chords,
        roll_chords,
        beat_lines,
        drums_always,
        midi: cfg!(feature = "midi"),
    }
}

/// The most families a lane is named after while the player has not named it: past two the name
/// grows too long to read at the top of a lane, and says little.
const LANE_FAMILIES_NAMED: usize = 2;

/// The word for instrument family `kind` in the app's language, as the all-parts grid labels its
/// boxes: the screen's catalog has it, not the app's.
fn family_word(kind: pm_display::PartKind) -> String {
    pm_display::words::messages(words::locale())
        .msg(kind.label_key())
        .into_owned()
}

/// The catalog key that names `choice` in the notice.
fn roll_chords_key(choice: RollChords) -> &'static str {
    match choice {
        RollChords::Off => "settings-off",
        RollChords::Chart => "settings-roll-chords-chart",
        RollChords::Part => "settings-roll-chords-part",
        RollChords::Detected => "settings-roll-chords-detected",
        RollChords::Struck => "settings-roll-chords-struck",
    }
}

/// Whether a key makes the click louder (`Some(true)`) or quieter: `]` and `[`, or the two keys
/// right of P where a layout puts other characters there (`ü` and `+` on a German keyboard).
fn click_volume_key(key: Keycode, scancode: Option<Scancode>) -> Option<bool> {
    match (key, scancode) {
        (Keycode::LeftBracket, _) | (_, Some(Scancode::LeftBracket)) => Some(false),
        (Keycode::RightBracket, _) | (_, Some(Scancode::RightBracket)) => Some(true),
        _ => None,
    }
}

/// The part a number key stands for: 1 is the first part.
fn part_key(key: Keycode) -> Option<usize> {
    let n = match key {
        Keycode::_1 | Keycode::Kp1 => 1,
        Keycode::_2 | Keycode::Kp2 => 2,
        Keycode::_3 | Keycode::Kp3 => 3,
        Keycode::_4 | Keycode::Kp4 => 4,
        Keycode::_5 | Keycode::Kp5 => 5,
        Keycode::_6 | Keycode::Kp6 => 6,
        Keycode::_7 | Keycode::Kp7 => 7,
        Keycode::_8 | Keycode::Kp8 => 8,
        Keycode::_9 | Keycode::Kp9 => 9,
        _ => return None,
    };
    Some(n - 1)
}

/// The first song of the package at `path`, for a screenshot: by channel when `by_channel`.
fn screenshot_song(path: &Path, by_channel: bool) -> Result<Loaded> {
    let grouping = if by_channel {
        Grouping::ByChannel
    } else {
        Grouping::Curated
    };
    let (prepared, _, _) = Prepared::first_of_package(path, grouping)?;
    Ok(Loaded::from(prepared))
}

/// Draws one frame at `--at` into a BMP, with no sound, and returns: the song given (a package's
/// first song), or the browser.
fn screenshot(canvas: &mut WindowCanvas, app: &mut App, args: &Args, out: &Path) -> Result<()> {
    if let Some(target) = &args.remote {
        app.start_remote(target.clone());
        if let Some(remote) = &mut app.controlling {
            remote.open_panel(args.panel);
            if !args.search.is_empty() {
                remote.search_songs(&args.search);
            }
        }
        app.set_frame(canvas);
        app.settle_remote();
        if let Some(remote) = &mut app.controlling {
            remote.show_panel(args.panel, args.sheet);
        }
        app.draw_remote(canvas).context("drawing")?;
        return pm_machine_core::window::save_frame(canvas, out);
    }
    if args.licenses {
        app.open_licenses();
        app.draw_licenses(canvas).context("drawing")?;
        return pm_machine_core::window::save_frame(canvas, out);
    }
    if args.language_list {
        app.language_list = Some(language::LanguageList::new(args.locale.as_deref()));
    }
    if args.api_card {
        // Drawn as the home network would show it, with no server listening.
        let port = args.api_port.unwrap_or(pm_api::connect::DEFAULT_PORT);
        (app.api_address, app.api_remote) = home_addresses(port, &app.api_code, app.api_chosen);
        app.open_api_card();
    }
    if args.remote_form {
        app.open_remote_form();
        app.settle_remote_form();
    }
    if args.library_list {
        app.open_library_list();
        app.settle_library_list();
    }
    match args.song.as_deref() {
        Some(path) => {
            let mut loaded = if opened::is_package(path) {
                screenshot_song(path, args.by_channel)
                    .with_context(|| format!("reading {}", path.display()))?
            } else {
                let song =
                    Song::load(path).with_context(|| format!("reading {}", path.display()))?;
                Loaded::loose(song)
            };
            loaded
                .switch_from(args)
                .map_err(|why| anyhow::anyhow!(why))?;
            if let Some(every) = args.every {
                loaded.set_every(every);
            }
            loaded.chord_part = args.chord_part.filter(|&p| p < loaded.parts.parts.len());
            app.screen = Screen::for_song(&loaded.song, &loaded.parts, args.practice.transpose);
            // A package's first song by its title and artist, a loose file by its name.
            let first = opened::is_package(path)
                .then(|| pm_pkg::Package::open(path).ok())
                .flatten()
                .and_then(|p| p.manifest.songs.first().cloned());
            (app.title, app.artist) = match first {
                Some(song) => (song.title, song.artist),
                None => (
                    path.file_stem()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                    None,
                ),
            };
            app.loaded = Some(loaded);
            app.refresh_lyrics();
            app.browsing = false;
            app.practice = args.practice.clone();
            app.shown_position = (args.at_us, false);
            app.panel = args.panel;
            app.sheet = args.sheet;
            app.parts_slim = args.parts_slim.unwrap_or(app.parts_slim);
            app.lanes_slim = args.lanes_slim.unwrap_or(app.lanes_slim);
            app.keys_page = args.keys_page;
            app.color_guide = args.color_guide;
            #[cfg(feature = "midi")]
            {
                app.screenshot_held = args.held;
                app.screenshot_awaited = args.awaited;
                // `--wait` shows wait mode on: the hourglasses, and the keys `--awaited` gives.
                app.practice.wait |= args.wait;
                if app.port_list.is_none()
                    && let Some(direction) = args.port_list
                {
                    let ports = match direction {
                        pm_midi::Direction::Out => pm_midi::Midi::outputs(),
                        pm_midi::Direction::In => pm_midi::Midi::inputs(),
                    };
                    app.port_list = Some(midi::PortList::new(direction, ports, None));
                }
            }
            app.set_frame(canvas);
            // Whatever the layout's change closed, a screenshot shows what it was asked for.
            app.panel = args.panel;
            app.menu_open = args.menu;
            app.sync_layout();
            app.draw_song(canvas, args.at_us).context("drawing")?;
        }
        None => {
            // Every song checked first, so the screenshot shows those that do not play.
            app.songs.check_songs_now();
            app.songs
                .browser
                .set_query(&app.songs.catalog, args.search.clone());
            app.songs
                .browser
                .set_language(&app.songs.catalog, args.song_language.clone());
            if args.song_folder_list {
                app.songs.open_folder_list(&app.settings);
            }
            if args.song_language_list {
                app.songs.language_list = Some(song_language::SongLanguageList::new(
                    app.songs.catalog.languages(),
                    app.songs.browser.language.as_deref(),
                ));
            }
            app.settings.display.song_table = args.table;
            app.draw_browser(canvas).context("drawing")?;
        }
    }
    pm_machine_core::window::save_frame(canvas, out)
}

/// The page's address on the home network for the API at `port`, and the app's own link for a
/// remote, asked with `code`: none when the machine has no home network address, as the page's
/// address falls back to the loopback's then, which no other device reaches, nor while `code` is
/// a password the person `chosen`, which the link cannot carry and the screen never shows.
fn home_addresses(
    port: u16,
    code: &str,
    chosen: bool,
) -> (Option<String>, Option<share::RemoteLink>) {
    let page = pm_api::connect::page_url(pm_api::Reach::HomeNetwork, port);
    let remote = pm_api::connect::lan_address()
        .filter(|_| !chosen)
        .map(|host| share::RemoteLink {
            host,
            port,
            code: code.to_owned(),
        });
    (Some(page), remote)
}

/// Runs the app on the process's command line: what both executables do.
pub fn main() -> Result<()> {
    install_logging();
    // A screenshot draws what a new install would, whatever this person has chosen.
    let settings = if std::env::args_os().any(|a| a == "--screenshot") {
        Settings::default()
    } else {
        Settings::load()
    };
    let args = parse_args(&settings, std::env::args_os().skip(1))?;
    run(settings, args)
}

// -- Android and iOS ----------------------------------------------------------------------------

/// Whether touch device `touch_id` is a screen's fingers: SDL also reports a mouse and a pen as
/// touches, and those make their own mouse.
fn is_finger(touch_id: u64) -> bool {
    touch_id != sdl3::sys::touch::SDL_MOUSE_TOUCHID.0
        && touch_id != sdl3::sys::pen::SDL_PEN_TOUCHID.0
}

/// A finger's place, `x` and `y` across the window from 0 to 1, in the window points the mouse's
/// events give.
fn finger_points(canvas: &WindowCanvas, x: f32, y: f32) -> (f32, f32) {
    let (w, h) = canvas.window().size();
    (x * w as f32, y * h as f32)
}

/// Queues the touch mouse's events for what the fingers did (`touches`), as SDL's own touch mouse
/// sent them: a move to the finger before its button goes down or up. `at` is where the touch mouse
/// is. A cancel acts at once, as nothing of the fingers' waits in `queue` while an event of SDL's
/// is handled.
fn queue_touch_mouse(
    app: &mut App,
    touches: Vec<touch::Touch>,
    window_id: u32,
    at: &mut (f32, f32),
    queue: &mut VecDeque<Event>,
) {
    let mut move_to = |to: (f32, f32), held: bool, queue: &mut VecDeque<Event>| {
        if to != *at {
            queue.push_back(Event::MouseMotion {
                timestamp: 0,
                window_id,
                which: touch::TOUCH_MOUSE,
                mousestate: sdl3::mouse::MouseState::from_sdl_state(u32::from(held)),
                x: to.0,
                y: to.1,
                xrel: to.0 - at.0,
                yrel: to.1 - at.1,
            });
            *at = to;
        }
    };
    for touch in touches {
        match touch {
            touch::Touch::Down(to) => {
                move_to(to, false, queue);
                queue.push_back(Event::MouseButtonDown {
                    timestamp: 0,
                    window_id,
                    which: touch::TOUCH_MOUSE,
                    mouse_btn: MouseButton::Left,
                    clicks: 1,
                    x: to.0,
                    y: to.1,
                });
            }
            touch::Touch::Moved(to) => move_to(to, true, queue),
            touch::Touch::Up(to) => {
                move_to(to, true, queue);
                queue.push_back(Event::MouseButtonUp {
                    timestamp: 0,
                    window_id,
                    which: touch::TOUCH_MOUSE,
                    mouse_btn: MouseButton::Left,
                    clicks: 1,
                    x: to.0,
                    y: to.1,
                });
            }
            touch::Touch::Cancel => app.cancel_touch(),
        }
    }
}

/// A left click, or a tap, at `at` in pixels of a frame `size`.
fn left_press(app: &mut App, canvas: &WindowCanvas, size: (f32, f32), (x, y): (f32, f32)) {
    let room = app.songs_rect(canvas);
    if app.licenses_click(x, y) {
        // The Licenses page took it.
    } else if app.scanner_click(room, x, y) {
        // The camera took it.
    } else if app.api_card_click(room, x, y) {
        // The API's card took it.
    } else if app.remote_form_click(room, x, y) {
        // The list asking where another app is took it.
    } else if app.language_click(room, x, y) {
        // The language list took it.
    } else if app.library_list_click(room, x, y) {
        // The song libraries' list took it.
    } else if app.favorites_click(room, x, y) {
        // The favorites folders' list took it.
    } else if app.browsing {
        let layout = app.browser_layout(canvas);
        app.browser_click(&layout, x - room.x, y - room.y);
    } else {
        app.song_click(size, x, y);
    }
}

/// What the title bar says: the app's name and the version it was built from, so a player can
/// read which build they are running without looking anywhere else.
const WINDOW_TITLE: &str = concat!("PianoMachine ", env!("CARGO_PKG_VERSION"));

/// The version at the right end of the song list's footer: the same build as [`WINDOW_TITLE`], for
/// the television, the phone and the tablet, which show no title bar.
const SONG_LIST_VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));

/// How far from a falling note a finger may come down and still pick its part, in points: a note
/// of a black key is a thin box, and a short one a low box, while a finger is neither narrow nor
/// steady. A pointer is exact and takes none of this.
const TOUCH_NOTE_SLOP_POINTS: f32 = 10.0;

/// Whether Settings offers a choice of when the screen is kept on: on a tablet or a phone, which
/// sleeps after a minute or two untouched. A computer keeps it on while a song plays.
const SCREEN_ON_CHOICE: bool = cfg!(any(target_os = "android", target_os = "ios"));

/// Whether Settings offers to change the views folder: not on a tablet or a phone, whose app keeps
/// its files in a folder of its own that no other place would serve better.
const VIEWS_FOLDER_CHOICE: bool = !cfg!(any(target_os = "android", target_os = "ios"));

/// Runs the app with `settings` and the switches in `args`, until it is closed.
fn run(mut settings: Settings, args: Args) -> Result<()> {
    words::set_translate_instruments(args.translate_instruments);
    words::set_locale(words::chosen_or_system(
        args.locale.as_deref().or(settings.locale.as_deref()),
    ));

    let started = pm_machine_core::window::start(
        WINDOW_TITLE,
        Program::App,
        settings.display.window_rect(),
        &args.form,
    )?;
    let video = started.video;
    let mut canvas = started.canvas;
    if HIDES_SYSTEM_BARS && let Err(error) = canvas.window_mut().set_fullscreen(true) {
        tracing::warn!(%error, "the window would not go full screen; the system's bars stay");
    }
    let mut events = started.events;
    // A television is drawn at its own scale, the tablet's layout about 1,280 × 720 points
    // whatever the system's density ([`pm_machine_core::tv::scale`]); elsewhere at the display's.
    let tv = pm_machine_core::tv::is_tv();
    let scale = match canvas.output_size() {
        Ok(pixels) if tv => {
            let scale = pm_machine_core::tv::scale(pixels);
            tracing::info!(?pixels, scale, "the television's scale");
            scale
        }
        _ => started.scale,
    };
    // The rect the window opened at, and the one written down at close; kept up to date as the
    // window is moved and resized.
    let mut windowed = started.windowed;
    let (text, font_problem) = pm_display::text::system(TEXT_PT * scale);
    let (lyric_text, _) = pm_display::text::system(TEXT_PT * LYRICS_SCALE * scale);

    // Recent and the favorites, shared with any other copy of the app; a screenshot reads them and writes
    // nothing.
    let lists = if args.screenshot.is_some() {
        SongLists::read_only()
    } else {
        SongLists::open(&mut settings)
    };
    let (mut songs, mut problems) = SongList::open(
        &mut settings,
        lists,
        &args.packages,
        args.song_folder.clone(),
    );
    // A favorites folder's list offers the camera where there is one to read with.
    songs.scan_offered = scan::AVAILABLE;
    // Every app but a television's can be another's remote; a television is the one controlled.
    songs.remote_offered = !pm_machine_core::tv::is_tv();
    // Songs to try the app with, in the copies that carry them. Not on a television, whose list shows
    // how to send it songs, nor in a screenshot.
    songs.samples = (args.screenshot.is_none() && !pm_machine_core::tv::is_tv())
        .then(pm_machine_core::samples::package)
        .flatten();
    // The build, at the song list's footer, but not in a screenshot: the README's pictures would
    // change at every release.
    songs.version = args.screenshot.is_none().then_some(SONG_LIST_VERSION);
    problems.extend(font_problem.map(|problem| {
        pm_display::text::said(&problem, pm_display::words::messages(words::locale()))
    }));
    let views = views::Store::open(settings.views_folder.as_deref());
    // The code the home network gives the API: made at the first start, and kept. A screenshot
    // writes no settings.
    let (api_code, made) = settings.api.code_or(pm_api::auth::new_code);
    let api_chosen = settings.api.chosen;
    // The id it announces itself by on the home network, made and kept as the code is.
    let (api_id, made_id) = settings.api.id_or_new();
    if made_id {
        settings.on_a_new_device();
    }
    // Codes that an older build left in the settings file are parted from it.
    if (made || made_id || settings.held_codes) && args.screenshot.is_none() {
        settings.save();
    }
    let mut app = App {
        audio: None,
        background_audio: Arc::new(BackgroundAudio::default()),
        device: Device::Open,
        soundfont: None,
        loaded: None,
        song_number: 0,
        title: String::new(),
        artist: None,
        panel: None,
        cleared_stage: None,
        shown_position: (0, false),
        screen: Screen::default(),
        clock: Clock::default(),
        parts_slim: settings.display.parts_slim,
        lanes_slim: settings.display.lanes_slim,
        lanes_editing: settings.display.lanes_editing,
        lanes_opened: Vec::new(),
        lanes_list: None,
        lane_menu: None,
        parts_list: None,
        list_scroll: 0.0,
        parts_color_open: None,
        timelines: args.timelines,
        screen_on: if SCREEN_ON_CHOICE {
            settings.display.screen_on()
        } else {
            ScreenOn::default()
        },
        drums_always: args.drums,
        problems,
        banks: pm_machine_core::bank::Banks::default(),
        song_problem: None,
        songs,
        browsing: true,
        text,
        // A television is laid out as a tablet: its targets are as easy to see under a highlight
        // as to touch.
        scale: if args.form.touch() || tv {
            pm_display::ui::Scale::touch(scale)
        } else {
            pm_display::ui::Scale::mouse(scale)
        },
        practice: args.practice.clone(),
        notice: None,
        dragging: None,
        arrange: None,
        shapes_open: false,
        stage_drag: None,
        touch: None,
        edge_touch: false,
        fingers: touch::Fingers::default(),
        frame_at: Instant::now(),
        battery: (None, None),
        spotlight: None,
        pointer: touch::Hover::default(),
        faked_safe_area: args.form.safe_area,
        lyric_text,
        sheet_text: std::cell::OnceCell::new(),
        lyrics_shown: args.lyrics,
        lyrics_two_lines: args.lyrics_two_lines,
        lyric_chords: args.chords,
        chord_name_colors: args.chord_name_colors,
        color_guide: false,
        roll_chords: args.roll_chords,
        beat_lines: args.beat_lines,
        hit_line: args.hit_line,
        staff_line: args.staff_line,
        sheet_size: args.sheet_size,
        every_grid: args.every_grid,
        grid_speed: args.grid_speed,
        grid_drums: args.grid_drums,
        seek_timeline: args.seek_timeline,
        parts_band: args.parts_band,
        band_hidden: false,
        band_lane: None,
        band_press: None,
        last_chord: args.last_chord,
        played_chord: args.played_chord,
        input_keyboard: args.input_keyboard,
        input_first: args.input_first,
        input_last: args.input_last,
        chord_split: args.chord_split,
        note_timing_ms: args.note_timing_ms,
        played_chord_names: (None, None),
        note_names: args.note_names,
        repeated_names: args.repeated_names,
        auto_fit: args.auto_fit,
        scheme: args.scheme,
        soft_colors: args.soft_colors,
        note_strength: args.note_strength,
        dim_sounding: args.dim_sounding,
        bends: args.bends,
        bend_join: args.bend_join,
        chord_note_colors: args.chord_note_colors,
        staff_note_colors: args.staff_note_colors,
        neck_names: args.neck_names,
        staff_names: args.staff_names,
        staff_durations: args.staff_durations,
        chord_bass: args.chord_bass,
        reset_asked: None,
        lane_remove_asked: None,
        settings,
        #[cfg(feature = "midi")]
        midi: None,
        #[cfg(feature = "midi")]
        midi_choices: midi::Choices {
            output: args.midi_out.clone(),
            input: args.midi_in.clone(),
            thru: args.midi_thru,
            thin: args.midi_thin,
            level: args.midi_level,
            in_channels: args.midi_in_channels,
        },
        #[cfg(feature = "midi")]
        port_list: None,
        #[cfg(feature = "midi")]
        screenshot_held: (0, 0),
        #[cfg(feature = "midi")]
        screenshot_awaited: (0, 0),
        keys_page: None,
        language_list: None,
        licenses: None,
        library_list: None,
        scanner: None,
        scan_into: None,
        orders: None,
        api: None,
        api_port: args.api_port.unwrap_or(pm_api::DEFAULT_PORT),
        api_code,
        api_chosen,
        api_id: api_id.clone(),
        api_advert: None,
        api_address: None,
        api_remote: None,
        api_card: None,
        controlling: None,
        remote_form: None,
        remote_known: None,
        empty_card_shown: false,
        highlight: None,
        highlight_at: (0.0, 0.0),
        songs_highlight: None,
        live: Arc::new(pm_api::Live::new(pm_api::dto::AppDto {
            name: "PianoMachine".to_owned(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
            locale: String::new(),
            id: api_id.clone(),
            device: pm_machine_core::device_name::device_name(),
        })),
        live_at: Instant::now(),
        #[cfg(feature = "midi")]
        api_ports: std::cell::RefCell::default(),
        frame_size: (1280.0, 720.0),
        safe: Insets::default(),
        fit: Fit::Whole,
        menu_open: false,
        sheet: None,
        views,
        song_views: views::SongViews::default(),
        applied_view: None,
        // A screenshot reads and writes no one's setups.
        last: if args.screenshot.is_some() {
            views::last::Store::none()
        } else {
            views::last::Store::open()
        },
        last_kept: None,
        wait_notes: Vec::new(),
        #[cfg(feature = "midi")]
        wait_input_was: false,
        last_looked: Instant::now(),
        views_menu: None,
        lane_naming: None,
        panel_scroll: 0.0,
        drag_on_panel: false,
        fling: None,
        pressed_note: None,
        song_key: None,
        folder_wanted: None,
        folder_pick: None,
        updates: pm_machine_core::updates::Checker::for_this_install(
            "pianomachine",
            Instant::now(),
            pm_machine_core::androidctx::installed_from_store(),
        ),
    };

    // The bank, chosen as a device chooses it (Colombo downloading when none is set). Chosen before
    // a screenshot too, so the browser's shows the notice as the app would.
    let start = pm_machine_core::bank::start(
        args.soundfont.clone(),
        app.settings.soundfont.as_deref(),
        app.settings.bank_download,
        args.download,
        args.screenshot.is_some(),
    );
    app.soundfont = start.soundfont;
    app.banks = start.banks;
    app.problems.extend(start.problems);
    if start.ask {
        app.songs.ask_bank();
    }

    if let Some(out) = &args.screenshot {
        return screenshot(&mut canvas, &mut app, &args, out);
    }

    app.songs.check_songs();
    app.songs.follow_library(&app.settings);
    // The API: off unless the setting or this run's switches ask for it, but on a television,
    // which starts on the home network since no song reaches it otherwise.
    let listening = args
        .api
        .unwrap_or_else(|| app.settings.api.listening(pm_machine_core::tv::is_tv()));
    app.start_api(listening);
    if let Err(e) = app.open_audio() {
        tracing::error!("no audio: {e}");
        app.device = Device::never_opened(e);
    }
    if let Some(target) = args.remote.clone() {
        app.start_remote(target);
    }
    if let Some(song) = &args.song {
        app.open(song);
        if let Some(loaded) = &mut app.loaded {
            // Lanes or switches given on the command line start from the song as new, not from
            // its last setup, so a command line shows the same every time.
            if !(args.lanes.is_empty() && args.mute.is_empty() && args.solo.is_empty()) {
                loaded.reset();
            }
            let made = loaded.switch_from(&args);
            if let Err(why) = made {
                tracing::warn!("{why}");
                app.notify(why);
            }
            app.lanes_changed();
        }
        // `--wait` starts the song named in wait mode, whatever it was left in.
        #[cfg(feature = "midi")]
        if args.wait && app.loaded.is_some() {
            app.practice.wait = true;
            app.wait_changed();
        }
        // `--speed` plays the song named at that speed, whatever it was left at.
        if args.practice.speed != practice::SPEED_FULL && app.loaded.is_some() {
            app.practice.speed = args.practice.speed;
            app.send(Command::Speed(args.practice.speed));
        }
        if args.practice.transpose != 0 && app.loaded.is_some() {
            app.practice.transpose = args.practice.transpose;
            app.send(Command::Transpose(args.practice.transpose));
            app.refit_screen();
        }
        if let (Some(a), Some(b), true) = (
            args.practice.loop_a,
            args.practice.loop_b,
            app.loaded.is_some(),
        ) {
            app.practice.set_a(a);
            if let LoopSet::Set(commands) = app.practice.set_b(b) {
                for command in commands {
                    app.send(command);
                }
            }
        }
        if args.play && app.loaded.is_some() {
            app.send(Command::Play);
        }
        if app.loaded.is_some() {
            app.keys_page = args.keys_page;
            app.color_guide = args.color_guide;
        }
        if args.licenses {
            app.open_licenses();
        }
    }

    // **An event watch, not only the `poll_iter()` arm below.** On Android, `SDLActivity` calls
    // `pauseNativeThread()` on `onPause()`/`onStop()`, parking this thread before `poll_iter()`
    // can read `AppWillEnterBackground`. Without a watch the song plays on in the background and
    // keeps holding audio focus, which exempts the process from Android's cached-app freezer.
    //
    // The watch runs synchronously on Android's UI thread: `background_audio.pause()` flips an
    // atomic on `pm_audio::Shared` so the audio callback stops on its next block, and
    // `audiofocus::abandon()` hands focus back immediately. The `poll_iter()` arm still runs on
    // return to save the song's last setup and sync `audio_focus`.
    //
    // Kept in locals for the life of the loop: `EventWatch` deregisters on drop, and
    // `event_subsystem` must outlive it.
    let event_subsystem = started
        .sdl
        .event()
        .map_err(|e| anyhow::anyhow!("SDL event subsystem: {e}"))?;
    let _background_watch = {
        let background_audio = Arc::clone(&app.background_audio);
        event_subsystem.add_event_watch(move |event| {
            if matches!(event, Event::AppWillEnterBackground { .. }) {
                background_audio.pause();
                audiofocus::abandon();
            }
        })
    };

    // Typed text reaches the browser's search as text events, whatever the keyboard layout. On a
    // touch screen text input is on only while it is wanted, as it shows the on-screen keyboard.
    let text_input = video.text_input();

    let mut meter = FrameMeter::default();
    let mut stage_cursor = StageCursor::default();
    // SDL keeps the screen on from the start; the app keeps it on as Settings chooses, by default
    // only while a song plays.
    let mut screen_kept_on = !video.is_screen_saver_enabled();
    // Android's audio focus, held while a song plays; nothing elsewhere.
    let mut audio_focus = audiofocus::Focus::default();
    let mut pacing = pacing::Pacing::default();
    // Whether the app last started text input, to tell the system closing the keyboard from the
    // app closing it.
    let mut text_on = false;
    // Where the touch mouse is, in window points: where its last event put it.
    let mut touch_at = (0.0, 0.0);
    'running: loop {
        let frame_start = Instant::now();
        app.frame_at = frame_start;
        // The system closed the keyboard (Android's BACK, iOS's hide key), which stops SDL's text
        // input: the person left the search, so it is not opened again on the next frame.
        if text_on && !text_input.is_active(canvas.window()) {
            app.songs.search_typing = false;
            text_on = false;
        }
        if !app.browsing {
            app.songs.search_typing = false;
        }
        // A television's empty song list shows how to reach its page at once, as that is the only
        // way songs come to it; once, so BACK closes it.
        if pm_machine_core::tv::is_tv()
            && app.browsing
            && !app.empty_card_shown
            && app.api_address.is_some()
            && app.songs.catalog.songs.is_empty()
        {
            app.empty_card_shown = true;
            app.open_api_card();
        }
        let wants_text = app.wants_text();
        if wants_text != text_input.is_active(canvas.window()) {
            tracing::debug!(wants_text, "text input");
            if wants_text {
                text_input.start(canvas.window());
            } else {
                text_input.stop(canvas.window());
            }
            text_on = wants_text;
        }
        let mut had_events = false;
        // The touch mouse's events, from the fingers: each handled before SDL's next event, so
        // they keep the fingers' order.
        let window_id = canvas.window().id();
        let mut touch_mouse = VecDeque::new();
        let settled = app.fingers.settle(Instant::now());
        queue_touch_mouse(
            &mut app,
            settled,
            window_id,
            &mut touch_at,
            &mut touch_mouse,
        );
        while let Some(event) = touch_mouse.pop_front().or_else(|| events.poll_event()) {
            had_events = true;
            let grid = app.grid(&canvas);
            app.set_frame(&canvas);
            let pixels = app.frame_size;
            // Another app controlled takes the input meant for the screens.
            if app.remote_event(&canvas, &event) {
                continue;
            }
            match event {
                Event::Quit { .. } => break 'running,
                // A device's app leaving the screen (another app, the home screen, the lock). The
                // event watch above already paused the audio thread and abandoned Android audio
                // focus before SDL parked this thread; this arm runs on return (or on platforms
                // that do not park) to save the song's last setup and sync `audio_focus`.
                Event::AppWillEnterBackground { .. } => {
                    app.cancel_touch();
                    app.keep_last();
                    app.pause();
                    audio_focus.leave();
                }
                Event::KeyDown {
                    keycode: Some(key),
                    scancode,
                    keymod,
                    repeat,
                    ..
                } => {
                    // A television's keys as they arrive, before anything reads them: which SDL
                    // key a remote's OK, BACK and media keys are, and a long press as repeats, is
                    // only found on a television (`adb logcat -s pianomachine`).
                    if pm_machine_core::tv::is_tv() {
                        tracing::info!(?key, ?scancode, ?keymod, repeat, "a key on the television");
                    }
                    // Android's BACK closes what Esc closes, wherever it is pressed.
                    let key = pm_machine_core::phone::back_as_escape(key);
                    // OK held on a television repeats: it pressed once, and plays or pauses once.
                    let ok = matches!(
                        key,
                        Keycode::Return
                            | Keycode::KpEnter
                            | Keycode::Select
                            | Keycode::MediaPlayPause
                    );
                    if repeat && ok && pm_machine_core::tv::is_tv() {
                        // Held.
                    } else if app.licenses_key(key) {
                        // The Licenses page took it.
                    } else if app.scanner_key(key) {
                        // The camera took it.
                    } else if app.api_card_key(key) {
                        // The API's card took it.
                    } else if app.remote_form_key(key, keymod) {
                        // The list asking where another app is took it.
                    } else if app.language_key(key, keymod) {
                        // The language list took it, or Ctrl+L opened it.
                    } else if app.library_list_key(key) {
                        // The song libraries' list took it.
                    } else if app.favorites_key(key, keymod) {
                        // The favorites folders' list took it.
                    } else if key == Keycode::F10 && FILE_MANAGER {
                        app.open_packages_folder();
                    } else if key == Keycode::F11 && WEB_BROWSER {
                        app.open_admin_page();
                    } else if app.browsing {
                        if !app.browser_key(key, keymod, grid, &canvas) {
                            break 'running;
                        }
                    } else {
                        app.song_key(key, scancode, keymod, pixels);
                    }
                }
                Event::TextInput { .. } if app.scanner.is_some() || app.licenses.is_some() => {}
                Event::TextInput { text, .. } if app.remote_form_text(&text) => {}
                Event::TextInput { text, .. } if app.songs.naming_folder() => {
                    app.songs.type_folder_name(&text);
                }
                Event::TextInput { text, .. }
                    if app.browsing
                        && app.language_list.is_none()
                        && app.library_list.is_none()
                        && !app.songs.picking() =>
                {
                    app.songs.browser.type_text(&app.songs.catalog, &text);
                }
                Event::TextInput { text, .. } => app.type_text(&text),
                Event::MouseWheel {
                    y,
                    mouse_x,
                    mouse_y,
                    ..
                } => {
                    let steps = y.round() as isize;
                    if app.licenses_wheel(y) {
                        // The Licenses page took it.
                    } else if app.choices_wheel(steps) {
                        // An open list took it.
                    } else if app.browsing {
                        // A trackpad's share of a step moves the list as far, smoothly.
                        app.songs.browser.scroll_by(-y, grid);
                    } else {
                        // Mouse positions are in window points; the screens lay out in pixels.
                        let (points_w, _) = canvas.window().size();
                        let scale = pixels.0 / points_w.max(1) as f32;
                        let at = (mouse_x * scale, mouse_y * scale);
                        app.song_wheel(pixels, at, steps);
                    }
                }
                Event::MouseButtonDown {
                    mouse_btn: MouseButton::Left,
                    which,
                    x,
                    y,
                    ..
                } => {
                    // Mouse positions are in window points; the screens lay out in pixels.
                    let (points_w, _) = canvas.window().size();
                    let scale = pixels.0 / points_w.max(1) as f32;
                    let at = (x * scale, y * scale);
                    // A finger by the top or bottom edge may be the system's swipe: it waits, and
                    // taps only if it lifts where it came down.
                    app.edge_touch = which == touch::TOUCH_MOUSE
                        && pm_machine_core::window::WINDOW_IS_FIXED
                        && touch::in_system_edge(at.1, pixels.1, app.safe, app.scale.pt(1.0));
                    app.fling = None;
                    app.hide_highlights();
                    // A finger on the song list's scroll bar drags it, as the mouse does.
                    let on_bar = app.browsing && !app.list_open() && {
                        let (x, y) = app.in_songs(&canvas, at);
                        app.browser_layout(&canvas).hit(0, x, y) == Some(BrowserHit::Scrollbar)
                    };
                    let waits =
                        which == touch::TOUCH_MOUSE && !on_bar && app.touch_waits(pixels, at);
                    if waits || app.edge_touch {
                        app.touch = Some(touch::Press::new(at, Instant::now()));
                    } else {
                        left_press(&mut app, &canvas, pixels, at);
                    }
                }
                // The Licenses page has nothing for a right-click.
                Event::MouseButtonDown {
                    mouse_btn: MouseButton::Right,
                    ..
                } if app.licenses.is_some() => {}
                Event::MouseButtonDown {
                    mouse_btn: MouseButton::Right,
                    x,
                    y,
                    ..
                } if !app.browsing && app.language_list.is_none() && app.library_list.is_none() => {
                    let (points_w, _) = canvas.window().size();
                    let scale = pixels.0 / points_w.max(1) as f32;
                    app.song_right_click(pixels, x * scale, y * scale);
                }
                Event::MouseButtonDown {
                    mouse_btn: MouseButton::Right,
                    x,
                    y,
                    ..
                } if app.browsing && !app.list_open() => {
                    let (points_w, _) = canvas.window().size();
                    let scale = pixels.0 / points_w.max(1) as f32;
                    app.browser_right_click(&canvas, (x * scale, y * scale));
                }
                Event::MouseMotion {
                    which,
                    x,
                    y,
                    xrel,
                    yrel,
                    ..
                } => {
                    let (points_w, _) = canvas.window().size();
                    let scale = pixels.0 / points_w.max(1) as f32;
                    // A finger from the edge scrolls and drags nothing: moved, it is the system's
                    // swipe, and lifted it clicks nothing.
                    if which == touch::TOUCH_MOUSE && app.edge_touch {
                        let slop = touch::SLOP_POINTS * scale;
                        if let Some(press) = &mut app.touch {
                            press.moved(which, y * scale, Instant::now(), f32::MAX, slop);
                        }
                        continue;
                    }
                    // A mouse moved hides a television's highlight; only an arrow shows it.
                    if xrel != 0.0 || yrel != 0.0 {
                        app.hide_highlights();
                    }
                    app.pointer.moved((x * scale, y * scale));
                    let line = app.drag_line();
                    let slop = touch::SLOP_POINTS * scale;
                    let lines = app
                        .touch
                        .as_mut()
                        .map_or(0, |p| p.moved(which, y * scale, Instant::now(), line, slop));
                    if lines != 0 {
                        let layout = app.browser_layout(&canvas);
                        app.drag_scroll(pixels, &layout, lines);
                    }
                    if app.dragging.is_some() && !app.browsing {
                        app.drag_seek(pixels, x * scale);
                    }
                    if app.stage_drag.is_some() && !app.browsing {
                        app.drag_stage((x * scale, y * scale));
                    }
                    if app.parts_color_open.is_some_and(|s| s.drag.is_some()) && !app.browsing {
                        app.drag_color(x * scale, y * scale);
                    }
                    if app.songs.scroll_grab.is_some() && app.browsing {
                        let layout = app.browser_layout(&canvas);
                        let (_, y) = app.in_songs(&canvas, (x * scale, y * scale));
                        app.songs.drag_scrollbar(&layout, y);
                    }
                }
                Event::Window {
                    win_event: WindowEvent::MouseLeave,
                    ..
                } => app.pointer.left(),
                // Another window taking the focus (the app switcher, a notification shade)
                // cancels any touch or drag in progress.
                Event::Window {
                    win_event: WindowEvent::FocusLost,
                    ..
                } => app.cancel_touch(),
                // A finger, made into the touch mouse; a mouse's or a pen's touch is no finger.
                Event::FingerDown {
                    touch_id,
                    finger_id,
                    x,
                    y,
                    ..
                } if is_finger(touch_id) => {
                    let at = finger_points(&canvas, x, y);
                    let touches = app.fingers.down(finger_id, at, Instant::now());
                    queue_touch_mouse(
                        &mut app,
                        touches,
                        window_id,
                        &mut touch_at,
                        &mut touch_mouse,
                    );
                }
                Event::FingerMotion {
                    touch_id,
                    finger_id,
                    x,
                    y,
                    ..
                } if is_finger(touch_id) => {
                    let at = finger_points(&canvas, x, y);
                    let touches = app.fingers.moved(finger_id, at, Instant::now());
                    queue_touch_mouse(
                        &mut app,
                        touches,
                        window_id,
                        &mut touch_at,
                        &mut touch_mouse,
                    );
                }
                Event::FingerUp {
                    touch_id,
                    finger_id,
                    x,
                    y,
                    ..
                } if is_finger(touch_id) => {
                    let at = finger_points(&canvas, x, y);
                    let touches = app.fingers.up(finger_id, at, Instant::now());
                    queue_touch_mouse(
                        &mut app,
                        touches,
                        window_id,
                        &mut touch_at,
                        &mut touch_mouse,
                    );
                }
                // The system took a finger away (an edge swipe, a system gesture): only the
                // press's own finger ends the press.
                Event::FingerCanceled {
                    touch_id,
                    finger_id,
                    ..
                } if is_finger(touch_id) => {
                    let touches = app.fingers.cancel(finger_id);
                    queue_touch_mouse(
                        &mut app,
                        touches,
                        window_id,
                        &mut touch_at,
                        &mut touch_mouse,
                    );
                }
                // Another copy of the app, open beside it, may have changed Recent or the favorites.
                Event::Window {
                    win_event: WindowEvent::FocusGained,
                    ..
                } => {
                    app.songs.reload_lists();
                }
                // Where the window is, read from the window rather than taken from the event,
                // as the event may describe a maximize that has already landed.
                Event::Window {
                    win_event: WindowEvent::Moved(..) | WindowEvent::Resized(..),
                    ..
                } => {
                    if let Some(rect) = plain_window_rect(&canvas) {
                        windowed = rect;
                    }
                }
                Event::MouseButtonUp {
                    mouse_btn: MouseButton::Left,
                    which,
                    ..
                } => {
                    // A finger lifted leaves no button lit, as if a mouse rested there.
                    app.pointer.lifted(which);
                    let from_edge =
                        which == touch::TOUCH_MOUSE && std::mem::take(&mut app.edge_touch);
                    // A touch that did not become a drag is the click it waited to be.
                    if let Some(press) = app.touch.take() {
                        if press.held || (press.dragged && from_edge) {
                            // A long press already acted, or the touch was the system's edge
                            // swipe, which scrolled nothing to fling.
                        } else if press.dragged {
                            let line = app.drag_line();
                            app.fling = press.fling(Instant::now(), line, app.scale.pt(1.0));
                        } else {
                            left_press(&mut app, &canvas, pixels, press.start);
                        }
                    }
                    app.dragging = None;
                    app.end_stage_drag();
                    app.end_band_press();
                    app.songs.scroll_grab = None;
                    if let Some(state) = &mut app.parts_color_open {
                        state.drag = None;
                    }
                }
                // A file dropped on the window, and on macOS a double-clicked one: SDL's Cocoa
                // backend delivers LaunchServices' open-document event as a drop. On iOS a file
                // opened in the app arrives the same way, as a URL.
                // The link a QR code holds (see `share`), opened on iOS, arrives the same way.
                Event::DropFile { filename, .. } => match app.songs.take_link(&filename) {
                    None => app.open(&opened::dropped_path(&filename)),
                    Some(Some(link)) => app.take_opened(link),
                    Some(None) => {}
                },
                _ => {}
            }
        }
        // A file the shell handed over, as a dropped one: on Android a document opened in the app
        // or chosen with Install, staged by the shell, or a QR code's link the camera opened,
        // handed over as it is. Nothing elsewhere.
        for path in opened::take_handed() {
            match path.to_str().and_then(|text| app.songs.take_link(text)) {
                None => app.open(&path),
                Some(Some(link)) => app.take_opened(link),
                Some(None) => {}
            }
        }
        app.poll_scanner();

        if let Some(purpose) = app.folder_wanted.take() {
            let (answer, answered) = std::sync::mpsc::channel();
            let start = app.views_folder().filter(|f| f.is_dir());
            sdl3::dialog::show_open_folder_dialog(
                start,
                false,
                canvas.window(),
                Box::new(move |picked, _| {
                    let _ = answer.send(picked.ok().and_then(|folders| folders.into_iter().next()));
                }),
            );
            app.folder_pick = Some((purpose, answered));
        }
        app.band_hold(Instant::now());
        // A finger held still long enough is a long press, acting while it is still down.
        if let Some(start) = app
            .touch
            .filter(|press| press.long(Instant::now()))
            .map(|press| press.start)
            && match app.browsing && !app.list_open() {
                true => app.browser_right_click(&canvas, start),
                false => app.long_press(start),
            }
            && let Some(press) = &mut app.touch
        {
            press.held = true;
        }
        let (position_us, playing) = app.position();
        match audio_focus.settle(playing) {
            Some(audiofocus::Command::Pause) => app.pause(),
            Some(audiofocus::Command::Play) => app.control(ControlHit::PlayPause),
            None => {}
        }
        let keep_on = app.screen_on.keeps_on(playing);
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
        app.poll_folder();
        app.poll_last();
        app.ask_songs(canvas.window());
        app.ask_bank_file(canvas.window());
        app.poll_bank_pick();
        app.poll_bank_load();
        if let Some(fling) = &mut app.fling {
            match fling.step(Instant::now()) {
                Some(0) => {}
                Some(lines) => {
                    let layout = app.browser_layout(&canvas);
                    let pixels = app.frame_size;
                    app.drag_scroll(pixels, &layout, lines);
                }
                None => app.fling = None,
            }
        }
        #[cfg(feature = "midi")]
        app.poll_midi();
        app.songs.collect_checks();
        app.songs.collect_library(&mut app.settings);
        app.poll_bank_answer();
        app.poll_fetch();
        app.poll_updates();
        if had_events {
            stage_cursor.show(app.pointer.at().and_then(|at| app.stage_cursor(at)));
        }
        app.poll_battery();
        let remote_moved = app.poll_remote();
        let library_listed = app.poll_library_list();
        let ordered = app.take_orders();
        if ordered == Some(true) {
            // A curator pressed Play in the Builder: show them the song where it plays.
            canvas.window_mut().raise();
        }
        app.publish_live(had_events || ordered.is_some());
        if let Some(audio) = &mut app.audio {
            audio.collect_retired();
            if let Some(reason) = audio.failure().map(str::to_owned) {
                app.lose_audio(&reason);
            }
        }

        // Nothing new to show: rest instead of drawing the same picture again.
        // The camera's picture moves on its own.
        let busy = had_events
            || ordered.is_some()
            || app.fling.is_some()
            || app.touch.is_some()
            || app.spotlight.is_some()
            || app.scanner.is_some()
            || remote_moved
            || library_listed;
        let shown = pacing::Shown {
            position_us,
            playing,
            held: app.held(),
        };
        if !pacing.draw(Instant::now(), busy, shown) {
            std::thread::sleep(pacing::REST);
            continue;
        }
        let events_done = Instant::now();
        let mut song_at = None;
        if app.controlling.is_some() {
            app.draw_remote(&mut canvas).context("drawing")?;
        } else if app.draw_licenses(&mut canvas).context("drawing")? {
            // The page covers the screen under it.
        } else if app.browsing || app.loaded.is_none() {
            app.draw_browser(&mut canvas).context("drawing")?;
        } else {
            app.set_frame(&canvas);
            let (now, playing) = app.position();
            song_at = playing.then_some((now, app.practice.speed));
            app.draw_song(&mut canvas, now).context("drawing")?;
        }
        let drawn = Instant::now();
        if !canvas.present() {
            // Without vsync, keep the loop from spinning.
            std::thread::sleep(Duration::from_millis(8));
        }
        meter.frame(frame_start, events_done, drawn, song_at);
    }
    app.keep_last();
    // Where the window was, read once more for a drag whose last move never reached the loop, and
    // written down so it opens there next time. A device's window fills the screen, and a size
    // given on the command line is for its run: nothing to keep.
    if !WINDOW_IS_FIXED && args.form.size.is_none() {
        if let Some(rect) = plain_window_rect(&canvas) {
            windowed = rect;
        }
        app.remember_window_rect(windowed);
    }
    #[cfg(feature = "midi")]
    if let (Some(midi), Some(audio)) = (&app.midi, &app.audio) {
        midi.log_lateness(audio.shared().midi_dropped.load(Ordering::Relaxed));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_click_in_a_box_off_its_notes_picks_its_parts_in_turn() {
        use super::next_in_box;
        assert_eq!(next_in_box(&[2, 5, 7], None), Some(2));
        assert_eq!(next_in_box(&[2, 5, 7], Some(4)), Some(2), "focus elsewhere");
        assert_eq!(next_in_box(&[2, 5, 7], Some(2)), Some(5));
        assert_eq!(next_in_box(&[2, 5, 7], Some(7)), Some(2), "round again");
        assert_eq!(next_in_box(&[], Some(1)), None);
    }

    use super::*;

    #[test]
    fn a_key_is_read_by_its_number_or_by_its_name_with_an_octave() {
        assert_eq!(key_of_name("36"), Some(36));
        assert_eq!(key_of_name("C2"), Some(36));
        assert_eq!(key_of_name("c2"), Some(36));
        assert_eq!(key_of_name("A0"), Some(21), "the lowest key of a piano");
        assert_eq!(key_of_name("C8"), Some(108), "and its highest");
        assert_eq!(key_of_name("Bb3"), Some(58));
        assert_eq!(key_of_name("A#3"), Some(58), "either spelling");
        assert_eq!(key_of_name("C-1"), Some(0), "MIDI's own lowest");
        assert_eq!(key_of_name("H3"), None, "no such note");
        assert_eq!(key_of_name("C9"), Some(120), "MIDI reaches past a piano");
        assert_eq!(key_of_name("C10"), None, "past the keys MIDI has");
        assert_eq!(key_of_name("128"), None);

        assert_eq!(key_range_of("C2:C7"), Some((36, 96)));
        assert_eq!(key_range_of("36:96"), Some((36, 96)));
        assert_eq!(key_range_of("C7:C2"), None, "the lowest key comes first");
        assert_eq!(key_range_of("C2"), None, "two keys, not one");
    }

    #[test]
    fn the_players_keyboard_steps_through_the_usual_sizes() {
        let name = |first, last| input_size_name(first, last);
        // The size at first: the commonest keyboard there is.
        assert_eq!(
            (settings::DEFAULT_INPUT_FIRST, settings::DEFAULT_INPUT_LAST),
            (36, 96)
        );
        for (size, first) in settings::INPUT_SIZES {
            let last = first + size - 1;
            assert!(last <= 127, "{size} keys from {first} is a keyboard");
            assert!(
                name(first, last).contains(&size.to_string()),
                "a size says how many keys it has"
            );
        }
        // Each size is larger than the one before it, so stepping reads as a step.
        for pair in settings::INPUT_SIZES.windows(2) {
            assert!(pair[0].0 < pair[1].0, "the sizes are in order");
        }
    }

    #[test]
    fn the_api_is_off_unless_the_setting_or_a_switch_asks_for_it() {
        let args = |settings: &Settings, switches: &[&str]| {
            parse_args(settings, switches.iter().map(std::ffi::OsString::from)).expect("args")
        };
        let off = Settings::default();
        let mut on = Settings::default();
        on.api.choose(Listening::HomeNetwork);

        // Nothing said: the setting decides, and it starts off away from a television.
        assert_eq!(args(&off, &[]).api, None);
        assert_eq!(off.api.listening(false), Listening::Off);
        // The switches win over it, either way.
        assert_eq!(args(&on, &["--no-api"]).api, Some(Listening::Off));
        assert_eq!(args(&off, &["--api"]).api, Some(Listening::ThisDevice));
        assert_eq!(
            args(&off, &["--api-network"]).api,
            Some(Listening::HomeNetwork)
        );
        // A port names where to listen, and asks for it, on this device unless said otherwise.
        let moved = args(&off, &["--api-port", "7570"]);
        assert_eq!(moved.api, Some(Listening::ThisDevice));
        assert_eq!(moved.api_port, Some(7570));
        let moved = args(&off, &["--api-network", "--api-port", "7570"]);
        assert_eq!(moved.api, Some(Listening::HomeNetwork));
        assert_eq!(moved.api_port, Some(7570));
    }

    #[test]
    fn the_keys_sheet_opens_on_the_page_given_counted_from_one() {
        let settings = Settings::default();
        let args = |switches: &[&str]| {
            parse_args(&settings, switches.iter().map(std::ffi::OsString::from))
        };
        assert_eq!(args(&[]).expect("args").keys_page, None);
        assert_eq!(args(&["--keys", "1"]).expect("args").keys_page, Some(0));
        assert_eq!(args(&["--keys", "3"]).expect("args").keys_page, Some(2));
        assert!(args(&["--keys", "0"]).is_err(), "pages count from 1");
        assert!(args(&["--keys"]).is_err(), "a page is needed");
    }

    /// A sung line on channel 3, a note a beat under a syllable each, from a track named
    /// "Melody", and three-note chords on channel 1: a song whose melody channel is found.
    fn sung_song() -> Song {
        let note = |channel: u8, beat: u64, key: u8, track: u16| pm_song::Note {
            start_us: beat * 500_000,
            end_us: beat * 500_000 + 450_000,
            key,
            velocity: 100,
            channel,
            track,
            drums: false,
            bend: pm_song::Bend::NONE,
        };
        let mut notes: Vec<pm_song::Note> = (0..64u64)
            .map(|b| note(3, b, 62 + (b % 5) as u8 * 2, 0))
            .chain((0..64u64).flat_map(|b| [48, 52, 55].map(|k| note(1, b, k, 1))))
            .collect();
        notes.sort_by_key(|n| n.start_us);
        let lyrics = (0..8u64)
            .map(|line| {
                let syllables: Vec<pm_song::Syllable> = (0..8u64)
                    .map(|i| pm_song::Syllable {
                        text: "la ".to_owned(),
                        start_us: (line * 8 + i) * 500_000,
                        end_us: (line * 8 + i + 1) * 500_000,
                    })
                    .collect();
                pm_song::LyricLine {
                    start_us: syllables[0].start_us,
                    end_us: syllables[7].end_us,
                    page: 0,
                    syllables,
                    contact_redacted: false,
                }
            })
            .collect();
        Song {
            notes,
            duration_us: 64 * 500_000,
            lyrics,
            track_names: vec![Some("Melody".to_owned()), Some("Piano".to_owned())],
            ..Song::default()
        }
    }

    #[test]
    fn the_parts_taking_the_melody_channel_sing() {
        use pm_song::Selector;
        let song = sung_song();
        let part = |name: &str, selectors: Vec<Selector>| pm_song::Part {
            name: name.to_owned(),
            program: Some(0),
            selectors,
        };
        let split = |low: u8, high: u8| Selector {
            keys: Some((low, high)),
            ..Selector::channel(3)
        };
        let parts = Parts::new(
            &song,
            vec![
                part("Chords", vec![Selector::channel(1)]),
                part("Low", vec![split(0, 65)]),
                part("High", vec![split(66, 127)]),
                part("Nothing", vec![Selector::channel(9)]),
            ],
        );
        assert_eq!(
            singing_parts(&song, &parts),
            [false, true, true, false],
            "both halves of the split melody channel, and only they"
        );
    }

    #[test]
    fn no_part_sings_when_no_melody_channel_is_found() {
        let mut song = sung_song();
        song.lyrics.clear();
        song.track_names.clear();
        song.notes.retain(|n| n.channel == 1);
        let parts = Parts::automatic(&song);
        assert!(singing_parts(&song, &parts).iter().all(|s| !s));
    }

    #[test]
    fn a_view_keeps_the_chord_part_and_reset_forgets_it() {
        let mut loaded = two_parts();
        assert_eq!(loaded.lanes.put_on_new(0), Ok(Letter::A));
        loaded.chord_part = Some(1);
        let view = loaded.capture("Chords".into());
        assert!(view.parts[1].chord_part && !view.parts[0].chord_part);
        assert!(loaded.shows(&view));
        loaded.reset();
        assert_eq!(loaded.chord_part, None);
        assert!(!loaded.shows(&view), "the chord part is part of the view");
        loaded.apply(&view);
        assert_eq!(loaded.chord_part, Some(1));
    }

    /// A song of two parts, one per channel: a half-second note on channel 1 from the start, then
    /// a 10 ms hit on channel 2 at half a second.
    fn two_parts() -> Loaded {
        #[rustfmt::skip]
        let bytes = [
            b'M', b'T', b'h', b'd', 0, 0, 0, 6, 0, 0, 0, 1, 0x01, 0xE0,
            b'M', b'T', b'r', b'k', 0, 0, 0, 21,
            0x00, 0x90, 60, 100,
            0x83, 0x60, 0x80, 60, 0,
            0x00, 0x91, 62, 100,
            0x0A, 0x81, 62, 0,
            0x00, 0xFF, 0x2F, 0x00,
        ];
        Loaded::loose(Song::from_bytes(&bytes).expect("song"))
    }

    #[test]
    fn a_curated_song_regroups_by_channel_and_a_loose_file_has_nothing_to_switch() {
        #[rustfmt::skip]
        let midi: Arc<[u8]> = Arc::new([
            b'M', b'T', b'h', b'd', 0, 0, 0, 6, 0, 0, 0, 1, 0x01, 0xE0,
            b'M', b'T', b'r', b'k', 0, 0, 0, 21,
            0x00, 0x90, 60, 100,
            0x83, 0x60, 0x80, 60, 0,
            0x00, 0x91, 62, 100,
            0x0A, 0x81, 62, 0,
            0x00, 0xFF, 0x2F, 0x00,
        ]);
        let entry: SongEntry = serde_json::from_str(
            r#"{"number": 1, "title": "Both", "default_transpose": 1,
                "parts": [{"name": "Everything",
                           "selectors": [{"channel": 0}, {"channel": 1}]}]}"#,
        )
        .expect("entry");
        let entry = Arc::new(entry);
        let curated = Loaded::curated(Arc::clone(&midi), Arc::clone(&entry), Grouping::Curated)
            .expect("curated");
        assert_eq!(curated.grouping(), Some(Grouping::Curated));
        assert_eq!(curated.parts.parts.len(), 1);

        let by_channel = Loaded::curated(midi, entry, Grouping::ByChannel).expect("by channel");
        assert_eq!(by_channel.grouping(), Some(Grouping::ByChannel));
        assert_eq!(by_channel.parts.parts.len(), 2, "one part per channel");
        assert_eq!(by_channel.lanes.count(), 0, "switches start fresh");
        assert!(!by_channel.play_all, "the Stage, as a song opens");
        let keys: Vec<_> = by_channel.song.notes.iter().map(|n| n.key).collect();
        assert_eq!(keys, [61, 63], "the default transpose applies");

        assert_eq!(two_parts().grouping(), None);
    }

    #[test]
    fn a_part_lights_while_its_note_sounds_and_a_short_hit_for_a_moment() {
        let loaded = two_parts();
        assert_eq!(loaded.sounding(250_000), [true, false]);
        assert_eq!(loaded.sounding(600_000), [false, true], "the hit, flashing");
        assert_eq!(loaded.sounding(700_000), [false, false]);
    }

    #[test]
    fn a_solo_silences_the_other_parts_and_the_notes_in_no_part() {
        let mut loaded = two_parts();
        let no_part = usize::from(NO_PART);
        assert!(loaded.audible(0) && loaded.audible(1) && loaded.audible(no_part));
        loaded.solo[1] = true;
        loaded.lanes_changed();
        assert!(!loaded.audible(0) && loaded.audible(1) && !loaded.audible(no_part));
        loaded.muted[1] = true;
        loaded.lanes_changed();
        assert!(!loaded.audible(1), "muted, though soloed");
        loaded.solo[1] = false;
        loaded.lanes_changed();
        assert!(loaded.audible(0) && loaded.audible(no_part));
    }

    #[test]
    fn a_click_on_a_name_only_moves_the_cursor() {
        let mut loaded = two_parts();
        assert_eq!(loaded.lanes.put_on_new(0), Ok(Letter::A));
        loaded.pick(1);
        assert_eq!(loaded.cursor, Some(1), "the line is selected");
        assert_eq!(loaded.lanes.part_lane(1), None, "the lanes stay");
        loaded.pick(5);
        assert_eq!(loaded.cursor, Some(1), "a part past the song is ignored");
    }

    #[test]
    fn the_part_in_focus_is_the_busiest_until_the_cursor_moves() {
        let mut loaded = two_parts();
        assert_eq!(loaded.focus(), 0, "a tie goes to the part listed first");
        loaded.busiest = 1;
        assert_eq!(loaded.focus(), 1);
        loaded.cursor = Some(0);
        assert_eq!(loaded.focus(), 0, "the cursor's part");
    }

    #[test]
    fn a_drum_track_mutes_and_solos_its_drum_keys_in_every_part() {
        let mut loaded = two_parts();
        let mutes = pm_audio::Mutes::default();
        let (kick, snare) = (DrumTrack::Kick as usize, DrumTrack::Snare as usize);
        loaded.drum_muted[kick] = true;
        set_mutes(&mutes, &loaded);
        assert!(mutes.is_drum_key_muted(36) && mutes.is_drum_key_muted(35));
        assert!(!mutes.is_drum_key_muted(38) && !mutes.is_muted(0));
        loaded.drum_muted[kick] = false;
        loaded.drum_solo[snare] = true;
        set_mutes(&mutes, &loaded);
        assert!(mutes.is_drum_key_muted(36), "left out of the solo");
        assert!(!mutes.is_drum_key_muted(38), "soloed");
        let shown = loaded.shown(
            &Practice::default(),
            None,
            (
                Scheme::default(),
                false,
                false,
                false,
                (true, false),
                false,
                false,
                true,
            ),
            (0, 0),
            (false, false),
            (true, true, false, (false, true), false),
        );
        assert!(shown.muted_tracks[kick] && !shown.muted_tracks[snare]);
        assert!(shown.solo_tracks[snare]);
    }

    #[test]
    fn part_color_overrides_save_in_a_view_and_reset() {
        let mut loaded = two_parts();
        assert_eq!(loaded.lanes.put_on_new(0), Ok(Letter::A));
        let defaults = loaded.part_colors();
        let custom = (255, 143, 0);
        assert_ne!(defaults[0], custom);

        // Picking the part's own automatic color does not create a redundant override.
        loaded.set_part_color(0, Some(defaults[0]));
        assert_eq!(loaded.part_color[0], None);

        // Picking a custom color updates part_colors() and part_lines().
        loaded.set_part_color(0, Some(custom));
        assert_eq!(loaded.part_colors()[0], custom);
        let lines = loaded.part_lines(0, false);
        assert_eq!(lines[0].color, Some(custom));
        assert_eq!(lines[0].icon_color, custom);

        // Saved in a view, cleared on reset, restored on apply, and tracked by shows().
        let view = loaded.capture("Colored".into());
        assert_eq!(view.parts[0].color, Some(custom));
        assert_eq!(view.parts[1].color, None);
        assert!(loaded.shows(&view));

        loaded.reset();
        assert_eq!(loaded.part_color, [None, None]);
        assert_eq!(loaded.part_colors(), defaults);
        assert!(!loaded.shows(&view));

        assert_eq!(loaded.apply(&view), 0);
        assert_eq!(loaded.part_colors()[0], custom);
        assert!(loaded.shows(&view));

        // Changing a part's color marks the view changed; returning to default or back tracks it.
        loaded.set_part_color(0, None);
        assert!(!loaded.shows(&view));
        loaded.set_part_color(0, Some(custom));
        assert!(loaded.shows(&view));
    }

    #[test]
    fn a_long_press_on_lanes_or_all_parts_clears_the_stage_as_ctrl_tab_does() {
        // All parts' tap only turns it on and off, so its long press is the touch screen's way to
        // have the whole Stage and back, whichever way the button is lit.
        for hit in [
            FrameHit::Panel(PanelId::Lanes),
            FrameHit::Every(true),
            FrameHit::Every(false),
        ] {
            assert!(clears_stage(hit), "{hit:?}");
        }
        for hit in [
            FrameHit::Panel(PanelId::Parts),
            FrameHit::Panel(PanelId::Settings),
            FrameHit::Band,
            FrameHit::Back,
        ] {
            assert!(!clears_stage(hit), "{hit:?}");
        }
    }

    #[test]
    fn ctrl_tab_clears_panels_and_all_parts_and_restores_them() {
        let mut saved = None;

        // With nothing open and nothing saved, Ctrl+Tab falls back to Tab (opens Lanes).
        assert_eq!(
            ClearedStage::step(&mut saved, None, false),
            StageToggle::OpenLanes
        );
        assert_eq!(saved, None);

        // With Lanes and All parts open, Ctrl+Tab clears both and saves them.
        assert_eq!(
            ClearedStage::step(&mut saved, Some(PanelId::Lanes), true),
            StageToggle::Clear
        );
        assert_eq!(
            saved,
            Some(ClearedStage {
                panel: Some(PanelId::Lanes),
                every: true,
            })
        );

        // Pressing Ctrl+Tab again with nothing open restores what was closed.
        assert_eq!(
            ClearedStage::step(&mut saved, None, false),
            StageToggle::Restore(ClearedStage {
                panel: Some(PanelId::Lanes),
                every: true,
            })
        );
        assert_eq!(saved, None);

        // Works for any right panel (e.g. Settings) or All parts alone.
        assert_eq!(
            ClearedStage::step(&mut saved, Some(PanelId::Settings), false),
            StageToggle::Clear
        );
        assert_eq!(
            ClearedStage::step(&mut saved, None, false),
            StageToggle::Restore(ClearedStage {
                panel: Some(PanelId::Settings),
                every: false,
            })
        );

        assert_eq!(
            ClearedStage::step(&mut saved, None, true),
            StageToggle::Clear
        );
        assert_eq!(
            ClearedStage::step(&mut saved, None, false),
            StageToggle::Restore(ClearedStage {
                panel: None,
                every: true,
            })
        );
    }

    #[test]
    fn toggle_solo_family_solos_and_unsolos_all_parts_of_the_same_family() {
        let song = Song::default();
        let parts = Parts::new(
            &song,
            vec![
                pm_song::Part {
                    name: "Acoustic Piano".into(),
                    program: Some(0), // Keys
                    selectors: vec![],
                },
                pm_song::Part {
                    name: "Hammond Organ".into(),
                    program: Some(16), // Keys (same family)
                    selectors: vec![],
                },
                pm_song::Part {
                    name: "Electric Bass".into(),
                    program: Some(33), // Bass (different family)
                    selectors: vec![],
                },
            ],
        );
        let mut loaded = Loaded::new(song, parts);

        // None soloed -> solos every part in the Keys family, leaving Bass alone.
        loaded.toggle_solo_family(0);
        assert_eq!(loaded.solo, [true, true, false]);

        // All in Keys soloed -> unsolos every part in Keys.
        loaded.toggle_solo_family(1);
        assert_eq!(loaded.solo, [false, false, false]);

        // Partial family soloed (only part 0) -> solos the whole family.
        loaded.solo[0] = true;
        loaded.toggle_solo_family(0);
        assert_eq!(loaded.solo, [true, true, false]);

        // Soloing another family leaves Keys soloed.
        loaded.toggle_solo_family(2);
        assert_eq!(loaded.solo, [true, true, true]);

        // Unsoloing Keys leaves Bass soloed.
        loaded.toggle_solo_family(0);
        assert_eq!(loaded.solo, [false, false, true]);
    }

    #[test]
    fn an_unnamed_lane_is_called_by_its_one_part_or_up_to_two_families_and_a_name_wins() {
        let song = Song::default();
        let part = |name: &str, program| pm_song::Part {
            name: name.into(),
            program: Some(program),
            selectors: vec![],
        };
        let parts = Parts::new(
            &song,
            vec![
                part("Acoustic Piano", 0),
                part("Electric Bass", 33),
                part("Strings", 48),
                part("Bright Piano", 1),
                part("", 34),
            ],
        );
        let mut loaded = Loaded::new(song, parts);
        let a = loaded.lanes.put_on_new(0).unwrap();
        loaded.lanes_changed();
        let keys = family_word(pm_display::PartKind::Keys);
        let bass = family_word(pm_display::PartKind::Bass);
        assert_eq!(
            loaded.lane_called(a),
            words::instrument_name("Acoustic Piano"),
            "one part: its name"
        );
        loaded.lanes.put(3, Some(a));
        loaded.lanes_changed();
        assert_eq!(loaded.lane_called(a), keys, "two pianos: their family");
        loaded.lanes.put(3, None);
        loaded.lanes.put(1, Some(a));
        loaded.lanes_changed();
        assert_eq!(loaded.lane_called(a), format!("{keys}+{bass}"));
        loaded.lanes.put(2, Some(a));
        loaded.lanes_changed();
        assert_eq!(loaded.lane_called(a), "", "three families: no name");
        let b = loaded.lanes.put_on_new(4).unwrap();
        loaded.lanes_changed();
        assert_eq!(
            loaded.lane_called(b),
            bass,
            "one part with no name: its family"
        );
        loaded.lanes.edit(a, |lane| lane.name = "Band".into());
        loaded.lanes_changed();
        assert_eq!(loaded.lane_called(a), "Band", "the player's name wins");
    }

    #[test]
    fn toggle_muted_family_mutes_and_unmutes_all_parts_of_the_same_family() {
        let song = Song::default();
        let part = |name: &str, program| pm_song::Part {
            name: name.into(),
            program: Some(program),
            selectors: vec![],
        };
        let parts = Parts::new(
            &song,
            vec![
                part("Acoustic Piano", 0), // Keys
                part("Electric Bass", 33), // Bass
                part("Hammond Organ", 16), // Keys
            ],
        );
        let mut loaded = Loaded::new(song, parts);

        // Some of the family muted -> mutes it all, leaving Bass alone.
        loaded.muted[2] = true;
        loaded.toggle_muted_family(0);
        assert_eq!(loaded.muted, [true, false, true]);

        // All of it muted -> unmutes it all; Solo is untouched.
        loaded.toggle_muted_family(2);
        assert_eq!(loaded.muted, [false, false, false]);
        assert_eq!(loaded.solo, [false, false, false]);
    }

    #[test]
    fn all_parts_shows_each_family_alone_in_turn_and_every_part_again() {
        use pm_display::PartKind;
        let song = Song::default();
        let part = |name: &str, program| pm_song::Part {
            name: name.into(),
            program: Some(program),
            selectors: vec![],
        };
        let parts = Parts::new(
            &song,
            vec![
                part("Acoustic Piano", 0),
                part("Electric Bass", 33),
                part("Hammond Organ", 16),
            ],
        );
        let mut loaded = Loaded::new(song, parts);
        loaded.set_every(true);
        assert_eq!(loaded.family_shown(), None);

        assert_eq!(loaded.next_family(), Some(Some(PartKind::Keys)));
        assert_eq!(loaded.family_played, [true, false, true]);
        // Drawn as the grid of its parts, it stays All parts with the grid kept to the family;
        // otherwise it is one lane of them.
        let family = |grid: bool| {
            let shown = loaded.shown(
                &Practice::default(),
                None,
                (
                    Scheme::default(),
                    false,
                    false,
                    false,
                    (true, false),
                    false,
                    false,
                    true,
                ),
                (0, 0),
                (false, grid),
                (false, false, false, (false, true), false),
            );
            (
                shown.every,
                shown.lanes,
                shown.grid_only.map(<[bool]>::to_vec),
            )
        };
        assert_eq!(
            family(true),
            (true, Letter::COUNT as u8, Some(vec![true, false, true]))
        );
        assert_eq!(family(false), (false, 1, None));
        assert_eq!(loaded.next_family(), Some(Some(PartKind::Bass)));
        assert_eq!(loaded.family_played, [false, true, false]);
        assert_eq!(loaded.next_family(), Some(None));
        assert_eq!(loaded.family_played, [false, false, false]);

        // The Stage shows no family; Reset forgets the one chosen.
        loaded.next_family();
        loaded.set_every(false);
        assert_eq!(loaded.family_shown(), None);
        loaded.reset();
        assert_eq!(loaded.family_shown(), None);

        // One family has nothing to switch between.
        let song = Song::default();
        let parts = Parts::new(&song, vec![part("Acoustic Piano", 0)]);
        assert_eq!(Loaded::new(song, parts).next_family(), None);
    }

    #[test]
    fn played_chords_are_named_independently_on_both_sides_of_the_split() {
        let mask = |keys: &[u8]| keys.iter().fold(0u128, |m, &k| m | (1u128 << k));
        // Split at middle C (60): C major in left hand (C3, E3, G3), Am in right hand (A4, C5, E5).
        let both = mask(&[48, 52, 55, 69, 72, 76]);
        assert_eq!(
            split_played_chords(both, 60),
            (Some("C".to_owned()), Some("Am".to_owned()))
        );
        // The split key itself (60 = C4) belongs to the right hand.
        let right_from_split = mask(&[60, 64, 67]);
        assert_eq!(
            split_played_chords(right_from_split, 60),
            (None, Some("C".to_owned()))
        );
        // A single melody note on the right does not disturb the left hand's chord, and stays unnamed.
        let left_plus_melody = mask(&[48, 52, 55, 72]);
        assert_eq!(
            split_played_chords(left_plus_melody, 60),
            (Some("C".to_owned()), None)
        );
    }

    /// Lanes B and C, past the first.
    const B: Letter = Letter::ALL[1];
    const C: Letter = Letter::ALL[2];

    /// The command line as the app reads it.
    fn args_of(switches: &[&str]) -> Args {
        parse_args(
            &Settings::default(),
            switches.iter().map(std::ffi::OsString::from),
        )
        .expect("args")
    }

    /// What the screen is given of the lanes: (every, played, lane, lanes_on, muted, solo,
    /// lyrics lane).
    #[expect(
        clippy::type_complexity,
        reason = "a test's look at the screen's input"
    )]
    fn on_screen(
        loaded: &Loaded,
    ) -> (
        bool,
        Vec<bool>,
        Vec<u8>,
        Vec<bool>,
        Vec<bool>,
        Vec<bool>,
        Option<u8>,
    ) {
        let shown = loaded.shown(
            &Practice::default(),
            None,
            (
                Scheme::default(),
                false,
                false,
                false,
                (true, false),
                false,
                false,
                true,
            ),
            (0, 0),
            (false, false),
            (false, false, false, (false, true), false),
        );
        assert_eq!(usize::from(shown.lanes), Letter::COUNT);
        (
            shown.every,
            shown.played.to_vec(),
            shown.lane.to_vec(),
            shown.lanes_on.map(<[bool]>::to_vec).unwrap_or_default(),
            shown.muted.to_vec(),
            shown.solo.to_vec(),
            shown.lyrics_lane,
        )
    }

    #[cfg(feature = "midi")]
    #[test]
    fn wait_starts_the_song_named_in_wait_mode_and_shift_w_is_in_the_keys_sheet() {
        assert!(args_of(&["--wait"]).wait);
        assert!(!args_of(&[]).wait, "off unless asked for");
        let shot = args_of(&["--wait", "--awaited", "60,64", "--struck", "64"]);
        assert_eq!(
            shot.awaited,
            (1 << 60 | 1 << 64, 1 << 64),
            "a screenshot's keys awaited"
        );
        let sheet = keys_sheet(0);
        assert!(
            sheet
                .sections
                .iter()
                .flat_map(|s| &s.keys)
                .any(|(key, _)| key == "Shift+W")
        );
    }

    #[test]
    fn a_song_opens_on_the_stage_with_no_panel_and_no_lane() {
        let loaded = two_parts();
        assert!(!loaded.every(), "the Stage, All parts off");
        assert_eq!(loaded.lanes.count(), 0);
        assert_eq!(loaded.derived.played, [false, false]);
        assert_eq!(args_of(&[]).panel, None, "a screenshot's too");
        assert_eq!(
            PanelId::ALL,
            [
                PanelId::Lanes,
                PanelId::Parts,
                PanelId::Practice,
                PanelId::View,
                PanelId::Settings
            ],
            "the title row and Tab put Lanes first"
        );
    }

    #[test]
    fn a_compact_screen_shows_the_first_three_lanes_turned_in_portrait() {
        let mut lanes = Lanes::new(4);
        for part in 0..4 {
            lanes.put_on_new(part).expect("a lane");
        }
        lanes.sync_layout((1200.0, 600.0));
        let wide = FRect::new(0.0, 0.0, 800.0, 300.0);
        let tall = FRect::new(0.0, 0.0, 300.0, 800.0);
        let shown = compact_layout(&lanes, wide);
        assert_eq!(shown.letters().len(), 3, "D kept, not shown");
        assert!(!shown.contains(Letter::from_index(3).expect("D")));
        assert!(compact_layout(&lanes, tall).same_shape(&shown.turned()));
        assert_eq!(lanes.count(), 4, "the fourth lane stays");
        // A compact screen makes no fourth lane, and puts none past the cap.
        lanes.set_max(COMPACT_LANES);
        assert_eq!(lanes.free(), None);
        assert!(!compact_shapes(&lanes).is_empty());
        assert!(
            compact_shapes(&lanes)
                .iter()
                .all(|shape| shape.letters().len() == 3)
        );
    }

    #[test]
    fn the_command_line_names_a_compact_screens_sheets_and_its_menu() {
        let args = args_of(&["--panel", "transpose", "--menu"]);
        assert_eq!(args.panel, Some(PanelId::Practice));
        assert_eq!(args.sheet, Some(Sheet::Transpose));
        assert!(args.menu);
        for (name, panel) in [
            ("speed", PanelId::Practice),
            ("metronome", PanelId::Practice),
            ("sound", PanelId::Settings),
            ("language", PanelId::Settings),
            ("updates", PanelId::Settings),
            ("about", PanelId::Settings),
        ] {
            let sheet = sheet_named(name).expect(name);
            assert_eq!(sheet_panel(sheet), panel, "{name}");
        }
        assert_eq!(sheet_panel(Sheet::View), PanelId::View);
        assert_eq!(sheet_named("parts"), None);
    }

    #[test]
    fn making_lanes_leaves_all_parts_on() {
        let mut loaded = two_parts();
        loaded.set_every(true);
        assert_eq!(loaded.lanes.put_on_new(0), Ok(Letter::A));
        loaded.lanes_changed();
        assert!(loaded.every(), "the first lane leaves All parts on");
        assert!(
            loaded.lanes.toggle(1),
            "the number key puts a part on a new lane"
        );
        loaded.lanes_changed();
        assert!(loaded.every(), "and so does every other");
        assert_eq!(loaded.lanes.part_lane(1), Some(B));
        let (every, played, ..) = on_screen(&loaded);
        assert!(every);
        assert!(played.is_empty(), "nothing is played while All parts is on");
        loaded.set_every(false);
        let (every, played, lane, on, ..) = on_screen(&loaded);
        assert!(!every, "the player switches to the Stage");
        assert_eq!(played, [true, true]);
        assert_eq!(lane, [0, 1], "each part on its lane's index");
        assert_eq!(on, [true, true, false, false, false, false]);
    }

    #[test]
    fn number_keys_and_enter_act_on_a_part_by_their_modifiers() {
        // (shift, ctrl, alt)
        assert_eq!(PartAction::of(false, false, false), PartAction::OnLane);
        assert_eq!(PartAction::of(true, false, false), PartAction::Mute);
        assert_eq!(PartAction::of(false, true, false), PartAction::Solo);
        assert_eq!(PartAction::of(false, false, true), PartAction::NextLane);
        assert_eq!(PartAction::of(true, false, true), PartAction::NewLane);
        assert_eq!(part_key(Keycode::_1), Some(0));
        assert_eq!(part_key(Keycode::Kp9), Some(8));
        assert_eq!(part_key(Keycode::_0), None, "0 is for every part");

        // What the lane keys do, as App's do it.
        let mut loaded = two_parts();
        assert!(loaded.lanes.toggle(0), "1: on a new lane");
        assert_eq!(loaded.lanes.part_lane(0), Some(Letter::A));
        assert!(loaded.lanes.toggle(0), "1 again: off it");
        assert_eq!(loaded.lanes.part_lane(0), None);
        assert!(loaded.lanes.toggle(0), "and back on the lane it was on");
        assert_eq!(loaded.lanes.part_lane(0), Some(Letter::A));
        assert_eq!(loaded.lanes.put_on_new(1), Ok(B), "Alt+Shift+2");
        assert!(loaded.lanes.step(1, false), "Alt+2: on to the next lane, A");
        assert_eq!(loaded.lanes.part_lane(1), Some(Letter::A));
        assert_eq!(
            loaded.lanes.put_on_new(0).map(|_| ()),
            Ok(()),
            "Alt+Shift+1 beside part 2"
        );
        assert_eq!(
            loaded.lanes.put_on_new(0),
            Err(NewLaneRefused::Alone),
            "alone already"
        );
        assert!(refusal(NewLaneRefused::Alone, 0, 6).contains('1'));
        assert!(refusal(NewLaneRefused::Full, 0, 6).contains('6'));
        assert!(refusal(NewLaneRefused::Full, 0, COMPACT_LANES).contains('3'));
    }

    #[test]
    fn a_lane_i_play_silences_its_parts_and_a_lane_solo_the_others() {
        let mut loaded = two_parts();
        assert_eq!(loaded.lanes.put_on_new(0), Ok(Letter::A));
        assert_eq!(loaded.lanes.put_on_new(1), Ok(B));
        loaded.lanes.edit(Letter::A, |lane| lane.i_play = true);
        loaded.lanes_changed();
        assert!(
            !loaded.audible(0) && loaded.audible(1),
            "I play is the player's"
        );
        assert_eq!(
            loaded.muted,
            [false, false],
            "the part's own Mute is untouched"
        );
        let (.., muted, _, _) = on_screen(&loaded);
        assert_eq!(
            muted,
            [true, false],
            "the screen is given the effective Mute"
        );

        loaded.lanes.edit(Letter::A, |lane| lane.i_play = false);
        loaded.lanes.edit(B, |lane| lane.solo = true);
        loaded.lanes_changed();
        assert!(!loaded.audible(0) && loaded.audible(1), "a lane's solo");
        assert_eq!(
            loaded.solo,
            [false, false],
            "the part's own Solo is untouched"
        );
        let (.., solo, _) = on_screen(&loaded);
        assert_eq!(solo, [false, true]);
        // Ctrl+0 unsolos the parts' own switches only: the lane's stays.
        loaded.solo.fill(false);
        loaded.lanes_changed();
        assert!(!loaded.audible(0) && loaded.audible(1));

        // A part's own Mute silences it on any lane, and its own Solo soloes it.
        loaded.lanes.edit(B, |lane| lane.solo = false);
        loaded.muted[1] = true;
        loaded.solo[0] = true;
        loaded.lanes_changed();
        assert!(loaded.audible(0) && !loaded.audible(1));
    }

    #[test]
    fn a_lane_of_lyrics_is_given_to_the_screen_by_its_index() {
        let parts = Parts::automatic(&sung_song());
        let mut loaded = Loaded::new(sung_song(), parts);
        assert!(loaded.has_lyrics());
        assert_eq!(loaded.lanes.put_on_new(0), Ok(Letter::A));
        assert_eq!(loaded.lanes.add(LaneShows::Lyrics), Some(B));
        loaded.lanes_changed();
        let (.., lyrics) = on_screen(&loaded);
        assert_eq!(lyrics, Some(1));
        assert_eq!(
            loaded.lanes.add(LaneShows::Lyrics),
            None,
            "one lane of lyrics"
        );
    }

    #[test]
    fn the_command_line_puts_parts_on_lanes_by_letter() {
        let args = args_of(&["--part", "1", "--lane", "B:2", "--mute", "2", "--solo", "1"]);
        let mut loaded = two_parts();
        loaded.switch_from(&args).expect("lanes");
        assert_eq!(
            loaded.lanes.part_lane(0),
            Some(Letter::A),
            "--part is lane A"
        );
        assert_eq!(loaded.lanes.part_lane(1), Some(B));
        assert_eq!(loaded.muted, [false, true], "the parts' own switches");
        assert_eq!(loaded.solo, [true, false]);
        assert!(!loaded.every(), "All parts is left as it is, off");

        let args = args_of(&["--part", "1,2", "--lane", "C:2"]);
        let mut loaded = two_parts();
        loaded.switch_from(&args).expect("lanes");
        assert_eq!(loaded.lanes.part_lane(0), Some(Letter::A));
        assert_eq!(
            loaded.lanes.part_lane(1),
            Some(C),
            "--lane places a part --part names"
        );

        let args = args_of(&["--lane", "A:1", "--lane-type", "B:detected"]);
        let mut loaded = two_parts();
        loaded.switch_from(&args).expect("lanes");
        assert_eq!(
            loaded.lanes.lane(B).map(|lane| (lane.shows, lane.from)),
            Some((LaneShows::Chords, ChordsFrom::Detected))
        );

        assert!(
            parse_args(
                &Settings::default(),
                ["--lyrics-lane", "C"].map(std::ffi::OsString::from)
            )
            .is_err(),
            "lyrics are a lane of their own now: --lane-type C:lyrics"
        );
        // What the README's screenshots ask for.
        for switches in [
            &[
                "--every",
                "off",
                "--lane",
                "A:1",
                "--lane",
                "B:3",
                "--lane-name",
                "A:Right hand",
                "--lane-name",
                "B:Left hand",
                "--panel",
                "parts",
            ][..],
            &[
                "--lane",
                "A:1",
                "--lane-type",
                "B:detected",
                "--lane-instrument",
                "B:guitar",
                "--lane-name",
                "A:Melody",
                "--lane-name",
                "B:Guitar",
                "--panel",
                "none",
            ][..],
        ] {
            args_of(switches);
        }
    }

    #[test]
    fn a_view_captured_puts_the_lanes_and_switches_back() {
        let mut loaded = two_parts();
        assert_eq!(loaded.lanes.put_on_new(0), Ok(Letter::A));
        assert_eq!(loaded.lanes.put_on_new(1), Ok(B));
        assert_eq!(loaded.lanes.add(LaneShows::Chords), Some(C));
        loaded.lanes.edit(B, |lane| {
            lane.name = "Left hand".into();
            lane.i_play = true;
        });
        loaded.lanes.edit(C, |lane| lane.hidden = true);
        loaded.muted[1] = true;
        loaded.solo[0] = true;
        loaded.drum_muted[DrumTrack::Kick as usize] = true;
        loaded.lanes_changed();
        let view = loaded.capture("Hands".into());
        assert!(view.by_channel, "a loose file's parts are by channel");
        assert!(loaded.shows(&view));
        let before = loaded.switches();

        loaded.reset();
        assert!(!loaded.shows(&view));
        assert_eq!(loaded.apply(&view), 0);
        assert!(!loaded.every(), "a view put back shows the Stage");
        assert_eq!(loaded.switches(), before);
        assert!(loaded.shows(&view));
        loaded.muted[1] = false;
        assert!(!loaded.shows(&view), "a switch changed since");
        loaded.muted[1] = true;
        loaded.set_every(true);
        assert!(loaded.shows(&view), "All parts changes no lane");

        // Written and read back, as a views file keeps it.
        let json = serde_json::to_value(&view).expect("json");
        let read = views::read_view(3, json).expect("view");
        loaded.reset();
        loaded.apply(&read);
        assert_eq!(loaded.switches(), before);
    }

    #[test]
    fn a_view_keeps_where_the_lanes_stand() {
        let mut loaded = two_parts();
        assert_eq!(loaded.lanes.put_on_new(0), Ok(Letter::A));
        assert_eq!(loaded.lanes.put_on_new(1), Ok(B));
        loaded.lanes.sync_layout((1200.0, 600.0));
        let view = loaded.capture("Side by side".into());
        assert_eq!(view.layout.as_deref(), Some("A|B"));
        assert!(loaded.shows(&view));
        loaded
            .lanes
            .set_layout(pm_display::Layout::parse("A/B").expect("layout"));
        assert!(!loaded.shows(&view), "arranged since");
        loaded.apply(&view);
        assert_eq!(loaded.lanes.layout().to_text(), "A|B");
        assert!(loaded.shows(&view));
    }

    #[test]
    fn a_view_just_saved_shows_whatever_the_setup() {
        let probe = |loaded: &Loaded, what: &str| {
            let view = loaded.capture("Saved".into());
            assert!(loaded.shows(&view), "{what}: unchanged right after saving");
            let json = serde_json::to_value(&view).expect("json");
            let read = views::read_view(3, json).expect("view");
            assert!(
                loaded.shows(&read),
                "{what}: unchanged as the file reads back"
            );
        };
        // A loose file as it opens: no part on a lane.
        let mut loaded = two_parts();
        probe(&loaded, "a loose file as it opens");
        loaded.muted[1] = true;
        loaded.set_part_color(0, Some((255, 143, 0)));
        loaded.drum_solo[DrumTrack::Snare as usize] = true;
        loaded.lanes_changed();
        probe(&loaded, "no lane, switched and colored");
        // Lanes of notes, chords and lyrics, arranged, with a chord part.
        assert_eq!(loaded.lanes.put_on_new(1), Ok(Letter::A));
        probe(&loaded, "one lane, no layout yet");
        assert_eq!(loaded.lanes.add(LaneShows::Chords), Some(B));
        assert_eq!(loaded.lanes.add(LaneShows::Lyrics), Some(C));
        loaded.lanes.edit(B, |lane| lane.hidden = true);
        loaded.chord_part = Some(0);
        loaded.lanes_changed();
        loaded.lanes.sync_layout((1200.0, 600.0));
        probe(&loaded, "lanes of notes, chords and lyrics");
        loaded
            .lanes
            .set_layout(pm_display::Layout::parse("C/A|B").expect("layout"));
        probe(&loaded, "a layout of the player's");
        // Only a lane of chords, no part on a lane.
        let mut loaded = two_parts();
        assert_eq!(loaded.lanes.add(LaneShows::Chords), Some(Letter::A));
        loaded.lanes_changed();
        probe(&loaded, "a lane of chords alone");
        // A packaged song, curated and by channel, as it opens.
        #[rustfmt::skip]
        let midi: Arc<[u8]> = Arc::new([
            b'M', b'T', b'h', b'd', 0, 0, 0, 6, 0, 0, 0, 1, 0x01, 0xE0,
            b'M', b'T', b'r', b'k', 0, 0, 0, 21,
            0x00, 0x90, 60, 100,
            0x83, 0x60, 0x80, 60, 0,
            0x00, 0x91, 62, 100,
            0x0A, 0x81, 62, 0,
            0x00, 0xFF, 0x2F, 0x00,
        ]);
        let entry: Arc<SongEntry> = Arc::new(
            serde_json::from_str(
                r#"{"number": 1, "title": "Both",
                    "parts": [{"name": "Low", "selectors": [{"channel": 0}]},
                              {"name": "High", "selectors": [{"channel": 1}]}]}"#,
            )
            .expect("entry"),
        );
        for grouping in [Grouping::Curated, Grouping::ByChannel] {
            let mut loaded =
                Loaded::curated(Arc::clone(&midi), Arc::clone(&entry), grouping).expect("song");
            probe(&loaded, "a packaged song as it opens");
            assert_eq!(loaded.lanes.put_on_new(1), Ok(Letter::A));
            loaded.lanes_changed();
            loaded.lanes.sync_layout((1200.0, 600.0));
            probe(&loaded, "a packaged song with a lane");
        }
    }

    #[test]
    fn a_view_with_no_lane_puts_the_busiest_part_on_lane_a() {
        let mut loaded = two_parts();
        let empty = loaded.capture("Nothing".into());
        assert!(empty.lanes.is_empty());
        loaded.apply(&empty);
        assert_eq!(loaded.lanes.count(), 1);
        assert_eq!(loaded.lanes.part_lane(loaded.busiest), Some(Letter::A));
        assert!(loaded.shows(&empty), "as the view puts it, it shows it");
    }

    #[test]
    fn a_song_opens_as_it_was_left() {
        let mut loaded = two_parts();
        assert_eq!(loaded.lanes.put_on_new(1), Ok(Letter::A));
        assert_eq!(loaded.lanes.add(LaneShows::Chords), Some(B));
        loaded.lanes.edit(Letter::A, |lane| lane.i_play = true);
        loaded.lanes.sync_layout((1200.0, 600.0));
        loaded.muted[0] = true;
        loaded.set_part_color(1, Some((10, 20, 30)));
        loaded.chord_part = Some(0);
        loaded.drum_solo[DrumTrack::Snare as usize] = true;
        loaded.set_every(false);
        loaded.lanes_changed();
        let left = loaded.capture(String::new());
        let before = loaded.switches();

        // Kept in its file and read back when the song opens again.
        let dir = std::env::temp_dir().join(format!("pm-last-app-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let store = views::last::Store::at(dir.clone());
        let hash = pm_machine_core::prepared::song_hash(b"two parts");
        store
            .save(&hash, "Two parts", &left, 80, false)
            .expect("kept");
        let read = store.load(&hash).expect("read");
        let _ = std::fs::remove_dir_all(&dir);

        let mut again = two_parts();
        assert_eq!(read.speed, 80, "and the speed it played at");
        again.restore(&read.setup);
        assert!(!again.every(), "a setup with lanes opens on the Stage");
        assert_eq!(again.switches(), before);
        assert_eq!(
            again.capture(String::new()),
            left,
            "nothing changed to write"
        );
    }

    #[test]
    fn a_song_left_with_no_lane_opens_on_the_stage_with_its_switches() {
        let mut loaded = two_parts();
        loaded.solo[1] = true;
        loaded.lanes_changed();
        let left = loaded.capture(String::new());
        let mut again = two_parts();
        again.restore(&left);
        assert_eq!(
            again.lanes.count(),
            0,
            "no lane made for it, as a view would"
        );
        assert!(!again.every(), "on the Stage, the parts band over it");
        assert!(again.solo[1]);
        assert_eq!(again.capture(String::new()), left);
        // Reset still starts the song as new.
        again.reset();
        assert!(!again.solo[1]);
    }

    #[test]
    fn a_v2_view_applied_maps_its_roles_onto_lanes() {
        let loaded = two_parts();
        let captured = loaded.capture("Parts".into());
        let part = |i: usize, played: bool, muted: bool, lane: u8| {
            serde_json::json!({
                "name": captured.parts[i].name,
                "channels": captured.parts[i].channels,
                "played": played,
                "muted": muted,
                "lane": lane,
            })
        };
        let v2 = |parts: Vec<serde_json::Value>| {
            views::read_view(
                2,
                serde_json::json!({"name": "Old", "by_channel": true, "lanes": 2, "parts": parts}),
            )
            .expect("v2 view")
        };

        // I play and Shown, on two lanes: the first lane is the player's.
        let view = v2(vec![part(0, true, true, 0), part(1, true, false, 1)]);
        let mut loaded = two_parts();
        assert_eq!(loaded.apply(&view), 0);
        assert_eq!(loaded.lanes.part_lane(0), Some(Letter::A));
        assert_eq!(loaded.lanes.part_lane(1), Some(B));
        assert!(loaded.lanes.lane(Letter::A).is_some_and(|lane| lane.i_play));
        assert!(loaded.lanes.lane(B).is_some_and(|lane| !lane.i_play));
        assert_eq!(
            loaded.muted,
            [false, false],
            "I play silences, not the part's Mute"
        );
        assert!(!loaded.audible(0) && loaded.audible(1));

        // Heard and Off: on no lane, the Off part muted on its own; the busiest part goes on A.
        let view = v2(vec![part(0, false, false, 0), part(1, false, true, 0)]);
        let mut loaded = two_parts();
        loaded.apply(&view);
        assert_eq!(loaded.muted, [false, true]);
        assert_eq!(loaded.lanes.count(), 1);
        assert_eq!(loaded.lanes.part_lane(loaded.busiest), Some(Letter::A));
    }

    /// The two parts on lanes A and B and a lane of chords on C, standing as `text` says.
    fn three_lanes(text: &str) -> Loaded {
        let mut loaded = two_parts();
        assert_eq!(loaded.lanes.put_on_new(0), Ok(Letter::A));
        assert_eq!(loaded.lanes.put_on_new(1), Ok(B));
        assert_eq!(loaded.lanes.add(LaneShows::Chords), Some(Letter::ALL[2]));
        loaded
            .lanes
            .set_layout(pm_display::Layout::parse(text).expect("layout"));
        loaded
    }

    fn shape(text: &str) -> pm_display::Layout {
        pm_display::Layout::parse(text).expect("shape")
    }

    #[test]
    fn a_divider_dragged_shares_the_room_where_the_pointer_is_snapped() {
        let mut loaded = two_parts();
        assert_eq!(loaded.lanes.put_on_new(0), Ok(Letter::A));
        assert_eq!(loaded.lanes.put_on_new(1), Ok(B));
        loaded.lanes.sync_layout((1200.0, 600.0));
        assert_eq!(loaded.lanes.layout().to_text(), "A|B");
        let area = FRect::new(0.0, 0.0, 1200.0, 600.0);
        // Grabbed within reach of the room between the boxes, not off it.
        assert_eq!(loaded.divider_at(area, (606.0, 300.0), 8.0), Some(0));
        assert_eq!(loaded.divider_at(area, (590.0, 300.0), 8.0), Some(0));
        assert_eq!(loaded.divider_at(area, (500.0, 300.0), 8.0), None);
        // An upright divider: the pointer over it shows the left-right arrow.
        assert_eq!(loaded.divider_split(area, 0), Some(Split::Across));
        assert_eq!(loaded.divider_split(area, 1), None);
        // Dragged near a quarter, it snaps there.
        loaded.drag_divider(0, (310.0, 300.0), area);
        assert_eq!(loaded.lanes.layout().to_text(), "A:25|B");
        // A hidden lane's box closes up, and so does its divider.
        loaded.lanes.edit(B, |lane| lane.hidden = true);
        assert_eq!(loaded.divider_at(area, (300.0, 300.0), 8.0), None);
    }

    #[test]
    fn a_lane_dropped_on_an_edge_docks_there_and_on_the_middle_swaps() {
        let c = Letter::ALL[2];
        let area = FRect::new(0.0, 0.0, 1200.0, 600.0);
        // A, B and C side by side, 400 pixels each.
        let mut loaded = three_lanes("A|B|C");
        assert_eq!(
            loaded.drop_target(c, area, (900.0, 300.0)),
            None,
            "its own box"
        );
        let left_of_a = loaded.drop_target(c, area, (20.0, 300.0));
        assert_eq!(
            left_of_a,
            Some((Letter::A, LaneDrop::Edge(pm_display::Edge::Left)))
        );
        loaded.drop_lane(c, left_of_a.expect("target"));
        assert!(loaded.lanes.layout().same_shape(&shape("C|A|B")));

        let mut loaded = three_lanes("A|B|C");
        let middle_of_b = loaded.drop_target(Letter::A, area, (600.0, 300.0));
        assert_eq!(middle_of_b, Some((B, LaneDrop::Middle)));
        loaded.drop_lane(Letter::A, middle_of_b.expect("target"));
        assert!(loaded.lanes.layout().same_shape(&shape("B|A|C")));

        let mut loaded = three_lanes("A|B|C");
        let under_c = loaded.drop_target(Letter::A, area, (1000.0, 590.0));
        assert_eq!(under_c, Some((c, LaneDrop::Edge(pm_display::Edge::Bottom))));
        loaded.drop_lane(Letter::A, under_c.expect("target"));
        assert!(loaded.lanes.layout().same_shape(&shape("B|(C/A)")));
    }

    #[test]
    fn shapes_offers_the_shapes_for_the_lanes_shown_and_picks_one() {
        let c = Letter::ALL[2];
        let mut loaded = three_lanes("A|B|C");
        let (shapes, current) = loaded.shapes();
        assert_eq!(shapes.len(), 6, "every shape of three lanes");
        assert_eq!(current, Some(0), "one row, first");
        assert!(shapes[1].same_shape(&shape("A/B/C")), "then one column");
        loaded.set_shape(shapes[1].clone(), (1200.0, 600.0));
        assert_eq!(loaded.lanes.layout().to_text(), "A/B/C");
        assert_eq!(loaded.shapes().1, Some(1), "the one picked is checked");

        // A hidden lane is left out of the shapes, and keeps a box to come back to.
        let mut loaded = three_lanes("(A|B)/C");
        loaded.lanes.edit(c, |lane| lane.hidden = true);
        let (shapes, current) = loaded.shapes();
        assert_eq!(shapes.len(), 2);
        assert_eq!(current, Some(0), "A beside B, C left out");
        loaded.set_shape(shapes[1].clone(), (1200.0, 600.0));
        let layout = loaded.lanes.layout();
        assert!(layout.contains(c), "C keeps a box");
        let shown = |l: Letter| l != c;
        let rects = layout.rects(FRect::new(0.0, 0.0, 1200.0, 600.0), shown, 0.0);
        assert_eq!(rects.len(), 2);
        assert!(rects[0].1.y < rects[1].1.y, "A over B");

        // Its picture is the shape's boxes, from 0 to 1.
        let picture = shape_picture(&shape("A|B"), 2.0);
        assert_eq!(picture.len(), 2);
        assert!((picture[0].1.w - 0.5).abs() < 0.01 && (picture[1].1.x - 0.5).abs() < 0.01);
        assert!((picture[0].1.h - 1.0).abs() < 0.01);
    }
}
