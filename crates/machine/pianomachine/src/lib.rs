//! PianoMachine: plays MIDI and KAR songs as falling notes over a keyboard.
//!
//! ```text
//! pianomachine [--soundfont BANK.sf2] [--packages DIR]... [--play] [--part N,N] [--mute N,N]
//!              [--solo N,N] [--lanes N] [--lane C:N,N]... [--lyrics-lane C] [--lane-name C:NAME]...
//!              [--lane-type C:notes|chart|parts]...
//!              [--timelines] [--no-timelines] [--drums] [SONG.mid]
//! pianomachine --screenshot OUT.png|OUT.bmp [--packages DIR]... [--search TEXT]
//!              [--at SECONDS] [--part N,N] [--mute N,N] [--solo N,N] [--lanes N]
//!              [--lane C:N,N]... [--lane-name C:NAME]... [--lane-type C:TYPE]... [SONG.mid]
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
//! the bundled GeneralUser GS plays while Colombo downloads, and the app changes to it when it
//! has (`--no-download` turns that off). When a bank set does not load, the bundled one plays,
//! with a notice saying why. `--play` starts the song given at once. `--screenshot` draws one
//! frame into a PNG (for a name ending in `.png`) or else a BMP and exits, with no sound: the song
//! at `--at`, or the browser (searching `--search`) when no song is given.
//!
//! The song list's language chip, after the filters, opens the list of the languages the songs
//! are in, each with how many; one chosen shows only its songs, under every filter, and is
//! remembered. **Ctrl+Up** and **Ctrl+Down** step through them. `--song-language TAG` and
//! `--song-language-list` show one chosen and the list open in a screenshot.
//!
//! **H** or **?**, or a click on "H: keys" on the title line, opens the keys sheet over the song:
//! every key below, grouped, in pages turned with Left and Right or a click when the window is too
//! small for all of it; H, ? or Esc closes it, and while it is open it takes every key. `--keys
//! PAGE` draws it in a screenshot.
//!
//! Each part has three switches: **play** (the player plays it, so its notes are drawn), **mute**
//! (it is silent) and **solo** (while any part is soloed, only the soloed parts sound). The Parts
//! panel shows play and mute as one of four roles a click picks (*I play*, *Shown*, *Heard* and
//! *Off*; see `pm_display::parts`), and Solo beside them. A number key toggles play, Shift with it
//! mute, Ctrl with it solo. A song opens with no part played and every part falling (Show every
//! part), as the grid while that is on, in the Parts panel whatever was open before; the cursor
//! starts on the busiest part. A click on a part's row, or on one of its falling notes, puts
//! the cursor on it. Any part, past 9 too, is reached with the cursor: Page Up and Page Down move
//! it, opening the Parts panel and scrolling it into view, Enter toggles play, Shift+Enter mute and
//! Ctrl+Enter solo. `0` plays only the part in focus, Shift+`0` unmutes all and Ctrl+`0` unsolos
//! all. `--part`, `--mute` and `--solo` set them by part number, from 1, at the start. Tab opens
//! and closes the Parts panel.
//!
//! There can be **several lanes** side by side, so a part with many notes does not bury the
//! others. The Parts panel's Grid picker, three cells a side, lays them out: a cell is on where a
//! lane stands on it, a click on a cell with no lane fills the shape through it, which stands
//! them in that many rows of that many, and a click on a cell with a lane on it ends the shape
//! just before that cell, so a shape whose last row is short is picked in two clicks. The picker
//! stays open until the chip, or a click off it, closes it. Alt+`-` and Alt+`=` take one away and
//! add one, as many as the window has room for; taking one away takes the rightmost empty lane,
//! or puts the last lane's parts on the one before it. A part played has a lane chip in the
//! Parts panel, in its lane's color with several lanes: a click on it opens the lane
//! picker, the lanes there are as the grid stands them, each cell in its lane's color, and a
//! cell moves the part straight there; Alt with its number, or
//! Alt+Enter on the cursor, moves the part to the next lane instead, walking the lanes in use
//! and the first empty one after them; Alt+Shift with its number, or
//! Alt+Shift+Enter, or a right-click on its chip or its View, puts it alone on a
//! new lane and plays it, or on the last lane if no other part is played there. Only the parts played fall, on
//! whichever lane: each lane's keys run over only the notes of its own parts played, and a
//! lane with none played shows an octave, dimmed. Alt+`]`, or the Parts panel's Rotate, rotates
//! the lanes: every part moves to the next lane and the last lane's to the first, so the
//! lanes trade places (1 to 2, 2 to 3, 3 to 1); Alt+`[` rotates them the other way.
//! Alt+`0` moves every part back to the first lane; `--lanes N` and `--lane C:N,N` (parts on
//! lane R, from 1) set them at the start. A grid taller than one row says **how many lanes
//! stand on a row**: the rest wrap onto rows under it, each row a stage of its own
//! with its own keys. It is remembered, and `--lanes-per-row N|all` sets it at the start.
//! **R**, or Reset in the Parts panel, puts every part back as the song opened; the
//! first press only asks ("Sure?"), and a second within a few seconds confirms it.
//!
//! A song from a package, or sent by the Package Builder, opens with its curated parts; **C**, or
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
//! them, giving the row back to the notes. `--lyrics on|off` at the start. The Parts panel's
//! Lyrics line overrides **L** for this song: View puts the lyrics on a lane of their own, Off
//! draws none, and Default, how a song opens, leaves them to **L**.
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
//! The screen shows the parts played, with the parts on the other lanes beside them. Show every
//! part (All parts, in the title row) adds a lane of its own, numbered 0, left of the others, on
//! which every part falls; the other lanes show the roles as usual, which can be changed
//! meanwhile, and a second click takes the lane away. A right-click, or a long press on a touch
//! screen, shows that lane alone, the whole width. Starting it
//! also colors the notes by part until it ends, then puts the colors back. It can be a grid
//! instead (Shift+A, the View panel, `--every-grid on|off`): a box per kind of instrument, each
//! with its own keys, alone or in its place beside the others, where one lane is framed in its own
//! color.
//! **F1**, **F2** and **F4**, or the View panel's Colors, choose the color scheme: by pitch
//! class, by part, or by octave (a hue per octave, lighter from C to B); `--colors
//! pitch|part|octave` at the start. **F3**, or the View panel's Softer colors, draws
//! every note color at 45% of its brightness, for a screen that glares less;
//! `--soft-colors on|off` at the start. The View panel's Note strength, or
//! `--note-strength on|off`, has the falling notes say how hard they are struck, as the drum
//! tracks always do: a white triangle across the top of a strong note, and, where the colors are
//! the pitches', a soft note lifted toward white. The View panel's Darken sounding notes, or
//! `--dim-sounding on|off`, draws a note dark once it starts sounding, so the notes still to
//! play are the brightest on the screen; the key it lights keeps the note's full color. The
//! View panel's Chord keys in note colors, or `--chord-note-colors on|off`, has a lane of chords
//! light its keys in the notes' colors rather than in blue. The View panel's Note names on the
//! neck, or `--neck-names on|off`, letters the dots and open-string rings on a guitar or
//! ukulele lane's neck with their notes, apart from the note names on the falling notes (off at
//! first). The View panel's Chord bass key, or
//! `--chord-bass on|off`, has a lane of chords show a slash chord's bass under the chord (on at
//! first); a lane's Bass button in the Lanes panel, or `--lane-bass C:auto|on|off`, overrides it
//! for that lane. A lane of chords' instrument button, or `--lane-instrument C:keys|guitar|ukulele`,
//! draws its chords on a guitar's or a ukulele's strings in place of keys.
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
//! KEYS` and `--held-drums KEYS` draw keys and drum pads as held in a screenshot.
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
//! The title row's Practice, View and Settings open a panel at the side of the song, over the
//! notes. The Parts panel starts pinned beside them, and its Pin button moves it over them; the
//! pin and the slim panel are remembered.
//! **G** shows each part's timeline in the Parts panel in place of its roles, remembered.
//! **Ctrl+,** opens and closes Settings, and Escape closes the panel open. `--panel
//! practice|view|settings` draws one in a screenshot. See `pm_display::panels`.

mod audio;
mod backup;
mod bank;
mod browser;
mod favorites_menu;
mod fetch;
pub mod ioscfg;
mod language;
mod machine;
#[cfg(feature = "midi")]
mod midi;
mod opened;
mod pacing;
mod pick;
mod practice;
mod register;
mod settings;
mod song_folder;
mod song_language;
mod touch;
mod views;
mod views_menu;
mod words;

use std::path::{Path, PathBuf};

use crate::words::{say, say_hint, say_hint_with, say_with};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use pm_audio::{AudioOutput, Command};
use pm_display::battery::Battery;
use pm_display::{
    BrowserFrame, BrowserHit, BrowserLayout, BrowserView, ControlHit, Controls, DrumTrack,
    DrumTracks, HelpSection, HelpSheet, LyricsView, Overlay, PartLine, PlayedChords, Scheme,
    Screen, Shown, SongFilter, Text, draw_browser,
};
use pm_display::{
    ChoiceHit, ColorOpen, Every, FrameHit, FrameView, LaneBass, LaneInstrument, LaneLine, LaneOf,
    LaneType, LanesHit, LanesLayout, LanesView, LyricsLine, LyricsPlace, Notice, PanelId,
    PanelSection, PanelState, PartsHit, PartsLayout, PartsView, Role, RollChords, ScreenOn,
    SideHit, SidePanelLayout, SongFrame, Transport,
};
use pm_display::{GRID_SIDE, Grid as LaneGrid, SHARE_STEP};
use pm_pkg::{Catalog, Grouping, SongEntry};
use pm_song::{NO_PART, Parts, Song};
use rustysynth::SoundFont;
use sdl3::event::{Event, WindowEvent};
use sdl3::keyboard::{Keycode, Mod, Scancode};
use sdl3::mouse::{Cursor, MouseButton, SystemCursor};
use sdl3::render::FRect;
use sdl3::render::WindowCanvas;

use crate::audio::{Device, SongPlace, carry_on_commands, restore_commands};
use crate::browser::{Browser, Grid};
use crate::practice::{LoopSet, Practice, clock_time};
use crate::settings::{Settings, WindowRect};
use crate::views_menu::{Answer, FolderFor, Line, Menu};

/// How far the arrow keys move.
const SEEK_STEP_US: u64 = 5_000_000;

/// How much larger lyrics are than the rest of the text.
const LYRICS_SCALE: f32 = 1.6;

/// The most characters a lane's name takes.
const LANE_NAME_MAX: usize = 40;

/// How long a notice stays on the screen.
const NOTICE_FOR: Duration = Duration::from_millis(2_500);

/// How long Reset waits for the second click that confirms it: as long as its notice shows.
const RESET_CONFIRM_FOR: Duration = NOTICE_FOR;

/// How far the position must move while the seek bar is dragged before it is sought again.
const DRAG_SEEK_US: u64 = 50_000;

/// The text size, in points; multiplied by the display's scale.
const TEXT_PT: f32 = 20.0;

/// Whether text input brings up an on-screen keyboard, as it does on a tablet or a phone, so the
/// app turns it on only while something waits for typing (see `App::wants_text`).
const ON_SCREEN_KEYBOARD: bool = cfg!(any(target_os = "android", target_os = "ios"));

/// Whether the battery shows at the bottom right, as on a tablet or a phone, where the app hides
/// the system's status bar; a computer keeps its own.
const SHOWS_BATTERY: bool = cfg!(any(target_os = "android", target_os = "ios"));

/// How often the battery is read again: its level moves slowly, and iOS gives it in 5% steps.
const BATTERY_EVERY: Duration = Duration::from_secs(30);

/// Whether F10 opens the packages folder in a file manager, as KaraokeMachine's `FILE_MANAGER`:
/// nothing on iOS or Android takes a folder and shows it (`pm-osopen` would answer `NotFound`).
const FILE_MANAGER: bool = !cfg!(any(target_os = "android", target_os = "ios"));

/// Whether the song list offers to open a MIDI or KAR file with the system's file dialog: on iOS
/// and Android a file is opened from the Files app or shared to the app instead.
const SONG_FILE_DIALOG: bool = !cfg!(any(target_os = "android", target_os = "ios"));

/// Whether the song list offers Install: SDL's file dialog on a computer, and on iOS the document
/// picker the shell handed down, since SDL has no file dialog there.
fn install_offered() -> bool {
    SONG_FILE_DIALOG || ioscfg::has_package_picker()
}

/// The keys sheet, open on page `page`: every key of the song screen, by what it is for.
fn keys_sheet(page: usize) -> HelpSheet {
    let section = |title: &str, keys: &[(&str, &str)]| HelpSection {
        title: say(title),
        keys: keys
            .iter()
            .map(|&(keys, words)| (keys.into(), say(words)))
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
                ("Space", "keys-play-pause"),
                ("Left / Right", "keys-seek"),
                ("Home", "keys-home"),
                ("Esc", "keys-back"),
                ("H or ?", "keys-sheet"),
                ("Ctrl+L", "keys-language"),
                ("Ctrl+,", "keys-settings"),
            ],
        ),
        section(
            "keys-section-parts",
            &[
                ("1-9", "keys-play-part"),
                ("Shift+1-9", "keys-mute-part"),
                ("Ctrl+1-9", "keys-solo-part"),
                ("PgUp / PgDn", "keys-pick-part"),
                ("Enter", "keys-play-picked"),
                ("Shift / Ctrl+Enter", "keys-mute-solo-picked"),
                ("0", "keys-only-focus"),
                ("Shift+0", "keys-unmute-all"),
                ("Ctrl+0", "keys-unsolo-all"),
                ("R R", "keys-reset-parts"),
                ("C", "keys-grouping"),
                ("V", "keys-views"),
            ],
        ),
        section(
            "keys-section-lanes",
            &[
                ("Alt+1-9", "keys-next-lane"),
                ("Alt+Shift+1-9", "keys-new-lane"),
                ("Alt+Enter", "keys-picked-next-lane"),
                ("Alt+Shift+Enter", "keys-picked-new-lane"),
                ("Alt+- / Alt+=", "keys-fewer-more-lanes"),
                ("Alt+[ / Alt+]", "keys-rotate-lanes"),
                ("Alt+0", "keys-all-first-lane"),
                ("Alt+N", "keys-name-lane"),
            ],
        ),
        section(
            "keys-section-practice",
            &[
                ("- / =", "keys-speed"),
                ("Up / Down", "keys-transpose"),
                ("A / B", "keys-loop"),
                ("Backspace", "keys-clear-loop"),
                ("M", "keys-metronome"),
                ("Shift+M", "keys-count-in"),
                ("[ / ]", "keys-click-volume"),
            ],
        ),
        section(
            "keys-section-view",
            &[
                ("Tab", "keys-parts-panel"),
                ("Ctrl+Tab", "keys-clear-stage"),
                ("L", "keys-lyrics"),
                ("K", "keys-note-names"),
                ("Shift+K", "keys-repeated-names"),
                ("Z", "keys-auto-fit"),
                ("F1 / F2 / F4", "keys-colors"),
                ("F3", "keys-soft-colors"),
                ("G", "keys-part-timelines"),
                ("Shift+A", "keys-every-grid"),
                ("D", "keys-drums-always"),
                ("Ctrl+Shift+L", "keys-instrument-names"),
            ],
        ),
    ];
    if FILE_MANAGER {
        sections[0]
            .keys
            .push(("F10".into(), say("keys-packages-folder")));
    }
    #[cfg(feature = "midi")]
    sections.push(section(
        "keys-section-midi",
        &[
            ("O / I", "keys-next-port"),
            ("Shift+O / I", "keys-list-ports"),
            ("T", "keys-thru"),
            ("W", "keys-thin"),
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
                          [--midi-thru] [--midi-thin] [--midi-level PERCENT]; \
                          with --screenshot, [--held KEY,KEY] [--held-drums KEY,KEY] \
                          [--port-list out|in]";
#[cfg(not(feature = "midi"))]
const MIDI_USAGE: &str = "";

const USAGE: &str = "usage: pianomachine [--soundfont BANK.sf2 | --no-download] [--packages DIR]...                      [--play] \
                     [--part N,N] [--mute N,N] [--solo N,N] [--lanes N] [--lane C:N,N]... [--lyrics-lane C] \
                     [--lane-name C:NAME]... [--lane-type C:notes|chart|parts]... [--lane-bass C:auto|on|off]... [--lane-instrument C:keys|guitar|ukulele]... [--speed PERCENT] \
                     [--transpose N] \
                     [--loop A,B] [--metronome] [--no-count-in] [--click-volume PERCENT] \
                     [--lyrics on|off] [--chords on|off] [--roll-chords off|chart|detected|struck] [--beat-lines on|off] [--hit-line on|off] [--every-grid on|off] [--grid-speed on|off] [--seek-timeline on|off] [--lanes-per-row N|all] [--last-chord on|off] [--played-chord on|off] [--chord-split KEY] [--input-keyboard on|off] [--input-keys LOW:HIGH] [--note-timing MS] [--instrument-names translated|original] [--note-names on|off] [--repeated-names on|off] [--auto-fit on|off] \n                     [--timelines] [--no-timelines] [--drums] \
                     [--colors pitch|part|octave] [--soft-colors on|off] [--note-strength on|off] [--dim-sounding on|off] [--chord-note-colors on|off] [--neck-names on|off] [--chord-bass on|off] [--api | --api-port N | --no-api] [SONG.mid | PACKAGE.pmpkg]\n       \
                     pianomachine --screenshot OUT.png|OUT.bmp [--packages DIR]... [--search TEXT] [--song-language TAG] [--song-language-list] \
                     [--at SECONDS] [--part N,N] [--mute N,N] [--solo N,N] [--every off|beside|alone] [--lanes N] \
                     [--lanes-per-row N|all] [--lane C:N,N]... [--lane-name C:NAME]... [--lane-type C:TYPE]... [--lane-bass C:auto|on|off]... [--lane-instrument C:INSTRUMENT]... \
                     [--speed PERCENT] \
                     [--transpose N] [--loop A,B] [--keys PAGE] [--language-list] [--panel parts|practice|view|settings|none] [--panel-over] \
                     [SONG.mid | PACKAGE.pmpkg [--by-channel]]\n       \
                     pianomachine --register | --unregister   (.pmpkg packages open with this app)";

struct Args {
    soundfont: Option<PathBuf>,
    /// Whether, with no bank set, Colombo may be downloaded (not with `--no-download`).
    download: bool,
    /// Package folders from `--packages`, before `PM_PACKAGES` and the data folder's.
    packages: Vec<PathBuf>,
    /// The folder of loose MIDI and KAR files from `--song-folder`, read for this run instead of
    /// the folder remembered, and not remembered itself.
    song_folder: Option<PathBuf>,
    song: Option<PathBuf>,
    play: bool,
    screenshot: Option<PathBuf>,
    /// The search a browser screenshot shows.
    search: String,
    at_us: u64,
    /// Parts the player plays at the start, numbered from 0.
    part: Vec<usize>,
    /// Parts soloed at the start, numbered from 0.
    solo: Vec<usize>,
    /// How Show every part stands in a screenshot (`--every off|beside|alone`); `None` leaves it
    /// as a song opens.
    every: Option<Every>,
    /// How many lanes there are at the start (`--lanes`), at least as many as `lane` needs.
    lanes: u8,
    /// Parts on a lane other than the first at the start (`--lane`), as (part, lane),
    /// both numbered from 0.
    lane: Vec<(usize, u8)>,
    /// Lanes named at the start (`--lane-name`), as (lane, name), the lane numbered from 0.
    lane_names: Vec<(u8, String)>,
    /// What lanes show at the start (`--lane-type`), as (lane, type), the lane numbered from 0.
    lane_types: Vec<(u8, LaneType)>,
    /// Whether lanes of chords show a slash chord's bass at the start (`--lane-bass`), as
    /// (lane, setting), the lane numbered from 0.
    lane_bass: Vec<(u8, LaneBass)>,
    /// What lanes of chords are drawn as at the start (`--lane-instrument`), as
    /// (lane, instrument), the lane numbered from 0.
    lane_instruments: Vec<(u8, LaneInstrument)>,
    /// The lane the Lyrics line is on at the start (`--lyrics-lane`), from 0.
    lyrics_lane: Option<u8>,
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
    /// Whether the chords a song marks are drawn over its lyrics at the start (`--chords`).
    chords: bool,
    /// Which chords the lanes show at the start (`--roll-chords`).
    roll_chords: RollChords,
    /// Whether a line falls across the lanes at every beat at the start (`--beat-lines`).
    beat_lines: bool,
    /// Whether notes are played as they cross a line above the keys at the start (`--hit-line`).
    hit_line: bool,
    /// Whether All parts is a grid of a box per kind of instrument at the start
    /// (`--every-grid`).
    every_grid: bool,
    /// Whether the grid's boxes fall as fast as the whole stage at the start (`--grid-speed`).
    grid_speed: bool,
    /// Whether the combined timeline of the parts on the lanes is shown under the seek bar at the
    /// start (`--seek-timeline`).
    seek_timeline: bool,
    /// The shape the lanes stand in at the start: the lanes on each row, from the top, as
    /// remembered or as `--lanes-per-row` says the width of. Empty is one row.
    grid: Vec<u8>,
    /// How tall each row of [the grid](Self::grid) is drawn at the start, in percent, as
    /// remembered; empty is even.
    row_heights: Vec<u8>,
    /// Whether every lane is a box of the same width at the start, as remembered.
    equal_boxes: bool,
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
    /// Whether a lane of chords lights its keys in the notes' colors at the start
    /// (`--chord-note-colors`).
    chord_note_colors: bool,
    /// Whether a fretted lane's neck letters its dots with their notes at the start
    /// (`--neck-names`).
    neck_names: bool,
    /// Whether a lane of chords shows a slash chord's bass at the start (`--chord-bass`).
    chord_bass: bool,
    /// The port the API listens on, on the loopback address (`--api-port`); `None` takes
    /// [`pm_api::DEFAULT_PORT`].
    api_port: Option<u16>,
    /// Whether this run serves the API, whatever the settings say: `--api` and `--api-port` turn
    /// it on, `--no-api` off. `None` follows the setting.
    api: Option<bool>,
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
    /// The port list a screenshot shows open (`--port-list`).
    #[cfg(feature = "midi")]
    port_list: Option<pm_midi::Direction>,
    /// Whether a screenshot shows the language list open (`--language-list`).
    language_list: bool,
    /// The panel a screenshot shows open (`--panel`): Parts unless another is named, or none.
    panel: Option<PanelId>,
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
    /// Whether that panel lies over the notes rather than pinned beside them (`--panel-over`).
    panel_over: bool,
    /// The page of the keys sheet a screenshot shows open, from 0 (`--keys PAGE`, from 1).
    keys_page: Option<usize>,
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

/// Keys from a `--held` list such as `60,64,67`, one bit per key.
#[cfg(feature = "midi")]
fn held_keys(option: &str, list: Option<std::ffi::OsString>) -> Result<u128> {
    let list = list.with_context(|| format!("{option} needs key numbers"))?;
    list.to_string_lossy()
        .split(',')
        .filter(|k| !k.is_empty())
        .try_fold(0u128, |held, key| {
            let key: u8 = key
                .trim()
                .parse()
                .ok()
                .filter(|k| *k < 128)
                .with_context(|| format!("{option}: {key} is not a key from 0 to 127"))?;
            Ok(held | (1u128 << key))
        })
}

/// The parts a `--lane` puts on a lane, `C:N,N` such as `2:3,4` (parts 3 and 4 on lane 2), as
/// (part, lane), both numbered from 0.
fn lane_parts(given: Option<std::ffi::OsString>) -> Result<Vec<(usize, u8)>> {
    let given = given.context("--lane needs a lane and part numbers, such as 2:3,4")?;
    let given = given.to_string_lossy();
    let (lane, parts) = given
        .split_once(':')
        .context("--lane needs a lane and part numbers, such as 2:3,4")?;
    let lane: u8 = lane
        .trim()
        .parse()
        .ok()
        .filter(|r| (1..=Screen::MAX_LANES).contains(r))
        .with_context(|| {
            format!(
                "--lane: {lane} is not a lane from 1 to {}",
                Screen::MAX_LANES
            )
        })?;
    let parts = part_numbers("--lane", Some(parts.into()))?;
    Ok(parts.into_iter().map(|part| (part, lane - 1)).collect())
}

/// A lane and its name from `--lane-name`, such as `2:Left hand`, the lane numbered from 0.
fn lane_name(given: Option<std::ffi::OsString>) -> Result<(u8, String)> {
    let given = given.context("--lane-name needs a lane and a name, such as 2:Left hand")?;
    let given = given.to_string_lossy();
    let (lane, name) = given
        .split_once(':')
        .context("--lane-name needs a lane and a name, such as 2:Left hand")?;
    let lane: u8 = lane
        .trim()
        .parse()
        .ok()
        .filter(|r| (1..=Screen::MAX_LANES).contains(r))
        .with_context(|| {
            format!(
                "--lane-name: {lane} is not a lane from 1 to {}",
                Screen::MAX_LANES
            )
        })?;
    Ok((lane - 1, name.trim().to_owned()))
}

/// A lane and what it shows from `--lane-type`, such as `2:chart`, the lane numbered from 0.
fn lane_type(given: Option<std::ffi::OsString>) -> Result<(u8, LaneType)> {
    let wrong = "--lane-type needs a lane and notes, chart or parts, such as 2:chart";
    let given = given.context(wrong)?;
    let given = given.to_string_lossy();
    let (lane, kind) = given.split_once(':').context(wrong)?;
    let lane: u8 = lane
        .trim()
        .parse()
        .ok()
        .filter(|r| (1..=Screen::MAX_LANES).contains(r))
        .with_context(|| {
            format!(
                "--lane-type: {lane} is not a lane from 1 to {}",
                Screen::MAX_LANES
            )
        })?;
    let kind = LaneType::from_name(kind.trim()).context(wrong)?;
    Ok((lane - 1, kind))
}

/// A lane and whether it shows a slash chord's bass from `--lane-bass`, such as `2:off`, the
/// lane numbered from 0.
fn lane_bass(given: Option<std::ffi::OsString>) -> Result<(u8, LaneBass)> {
    let wrong = "--lane-bass needs a lane and auto, on or off, such as 2:off";
    let given = given.context(wrong)?;
    let given = given.to_string_lossy();
    let (lane, bass) = given.split_once(':').context(wrong)?;
    let lane: u8 = lane
        .trim()
        .parse()
        .ok()
        .filter(|r| (1..=Screen::MAX_LANES).contains(r))
        .with_context(|| {
            format!(
                "--lane-bass: {lane} is not a lane from 1 to {}",
                Screen::MAX_LANES
            )
        })?;
    let bass = LaneBass::from_name(bass.trim()).context(wrong)?;
    Ok((lane - 1, bass))
}

/// A lane and what it is drawn as, showing chords, from `--lane-instrument`, such as
/// `2:guitar`, the lane numbered from 0.
fn lane_instrument(given: Option<std::ffi::OsString>) -> Result<(u8, LaneInstrument)> {
    let wrong = "--lane-instrument needs a lane and keys, guitar or ukulele, such as 2:guitar";
    let given = given.context(wrong)?;
    let given = given.to_string_lossy();
    let (lane, instrument) = given.split_once(':').context(wrong)?;
    let lane: u8 = lane
        .trim()
        .parse()
        .ok()
        .filter(|r| (1..=Screen::MAX_LANES).contains(r))
        .with_context(|| {
            format!(
                "--lane-instrument: {lane} is not a lane from 1 to {}",
                Screen::MAX_LANES
            )
        })?;
    let instrument = LaneInstrument::from_name(instrument.trim()).context(wrong)?;
    Ok((lane - 1, instrument))
}

/// Part numbers from a `--part` or `--mute` list such as `1,3`, numbered from 0.
fn part_numbers(option: &str, list: Option<std::ffi::OsString>) -> Result<Vec<usize>> {
    let list = list.with_context(|| format!("{option} needs part numbers"))?;
    list.to_string_lossy()
        .split(',')
        .filter(|n| !n.is_empty())
        .map(|n| {
            n.trim()
                .parse::<usize>()
                .ok()
                .filter(|n| *n >= 1)
                .map(|n| n - 1)
                .with_context(|| format!("{option}: {n} is not a part number"))
        })
        .collect()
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
        packages: Vec::new(),
        song_folder: None,
        song: None,
        play: false,
        screenshot: None,
        search: String::new(),
        at_us: 0,
        part: Vec::new(),
        mute: Vec::new(),
        solo: Vec::new(),
        every: None,
        lanes: 1,
        lane: Vec::new(),
        lane_names: Vec::new(),
        lane_types: Vec::new(),
        lane_bass: Vec::new(),
        lane_instruments: Vec::new(),
        lyrics_lane: None,
        timelines: settings.display.part_timelines_under_names,
        translate_instruments: settings.display.translate_instruments,
        drums: settings.display.drums_always,
        by_channel: false,
        practice: Practice {
            metronome: settings.practice.metronome,
            count_in: settings.practice.count_in,
            click_volume: settings.practice.click_volume,
            ..Practice::default()
        },
        lyrics: settings.display.lyrics,
        lyrics_two_lines: settings.display.lyrics_two_lines,
        chords: settings.display.chords,
        roll_chords: settings.display.roll_chords(),
        beat_lines: settings.display.beat_lines,
        hit_line: settings.display.hit_line,
        every_grid: settings.display.every_grid,
        grid_speed: settings.display.grid_speed,
        seek_timeline: settings.display.seek_timeline,
        grid: if settings.display.grid.is_empty() {
            LaneGrid::of(Screen::MAX_LANES, settings.display.row_lanes)
                .rows()
                .to_vec()
        } else {
            settings.display.grid.clone()
        },
        row_heights: settings.display.row_heights.clone(),
        equal_boxes: settings.display.equal_boxes,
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
        chord_note_colors: settings.display.chord_note_colors,
        neck_names: settings.display.neck_names,
        chord_bass: settings.display.chord_bass,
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
        midi_level: pm_midi::Level::new(settings.midi.level),
        #[cfg(feature = "midi")]
        midi_in_channels: None,
        #[cfg(feature = "midi")]
        held: (0, 0),
        #[cfg(feature = "midi")]
        port_list: None,
        language_list: false,
        panel: Some(PanelId::Parts),
        parts_slim: None,
        panel_over: false,
        table: false,
        song_language: None,
        song_language_list: false,
        song_folder_list: false,
        keys_page: None,
    };
    let mut it = arguments.into_iter();
    while let Some(arg) = it.next() {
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
            Some("--part") => args.part = part_numbers("--part", it.next())?,
            Some("--mute") => args.mute = part_numbers("--mute", it.next())?,
            Some("--solo") => args.solo = part_numbers("--solo", it.next())?,
            Some("--every") => {
                args.every = Some(match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("off") => Every::Off,
                    Some("beside") => Every::Beside,
                    Some("alone") => Every::Alone,
                    _ => bail!("--every needs off, beside or alone"),
                });
            }
            Some("--lanes") => {
                args.lanes = it
                    .next()
                    .and_then(|s| s.to_str()?.parse().ok())
                    .filter(|n| (1..=Screen::MAX_LANES).contains(n))
                    .with_context(|| {
                        format!("--lanes needs a number from 1 to {}", Screen::MAX_LANES)
                    })?;
            }
            Some("--lane") => args.lane.extend(lane_parts(it.next())?),
            Some("--lyrics-lane") => {
                let lane: u8 = it
                    .next()
                    .and_then(|s| s.to_str()?.parse().ok())
                    .filter(|n| (1..=Screen::MAX_LANES).contains(n))
                    .with_context(|| {
                        format!("--lyrics-lane needs a lane from 1 to {}", Screen::MAX_LANES)
                    })?;
                args.lyrics_lane = Some(lane - 1);
            }
            Some("--lane-name") => args.lane_names.push(lane_name(it.next())?),
            Some("--lane-type") => args.lane_types.push(lane_type(it.next())?),
            Some("--lane-bass") => args.lane_bass.push(lane_bass(it.next())?),
            Some("--lane-instrument") => args.lane_instruments.push(lane_instrument(it.next())?),
            Some("--timelines") => args.timelines = true,
            Some("--no-timelines") => args.timelines = false,
            Some("--drums") => args.drums = true,
            Some("--by-channel") => args.by_channel = true,
            Some("--no-api") => args.api = Some(false),
            Some("--api") => args.api = Some(true),
            Some("--language-list") => args.language_list = true,
            Some("--panel-over") => args.panel_over = true,
            Some("--panel") => {
                args.panel = match it.next().and_then(|s| s.into_string().ok()).as_deref() {
                    Some("none") => None,
                    Some("parts") => Some(PanelId::Parts),
                    Some("lanes") => Some(PanelId::Lanes),
                    Some("slim") => {
                        args.parts_slim = Some(true);
                        Some(PanelId::Parts)
                    }
                    Some("practice") => Some(PanelId::Practice),
                    Some("view") => Some(PanelId::View),
                    Some("settings") => Some(PanelId::Settings),
                    _ => {
                        bail!("--panel needs parts, slim, lanes, practice, view, settings or none")
                    }
                };
            }
            Some("--locale") => {
                let tag = it.next().and_then(|s| s.into_string().ok());
                let tag = tag.filter(|t| pm_locale::Locale::best_match(t).is_some());
                args.locale = Some(tag.context("--locale needs en or pt-BR")?);
            }
            Some("--no-download") => args.download = false,
            Some("--api-port") => {
                let port: u16 = it
                    .next()
                    .and_then(|s| s.to_str()?.parse().ok())
                    .context("--api-port needs a port number")?;
                args.api_port = Some(port);
                args.api = Some(true);
            }
            Some("--metronome") => args.practice.metronome = true,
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
            Some("--chord-note-colors") => {
                args.chord_note_colors = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--chord-note-colors needs on or off"),
                };
            }
            Some("--neck-names") => {
                args.neck_names = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--neck-names needs on or off"),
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
                    .context("--roll-chords needs off, chart, detected or struck")?;
            }
            Some("--hit-line") => {
                args.hit_line = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--hit-line needs on or off"),
                };
            }
            Some("--every-grid") => {
                args.every_grid = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--every-grid needs on or off"),
                };
            }
            Some("--lanes-per-row") => {
                let value = it.next();
                let most = GRID_SIDE;
                let across = match value.as_ref().and_then(|s| s.to_str()) {
                    Some("all") => 0,
                    Some(count) => match count.parse() {
                        Ok(count) if (1..=most).contains(&count) => count,
                        _ => bail!("--lanes-per-row needs all, or a number from 1 to {most}"),
                    },
                    None => bail!("--lanes-per-row needs all, or a number from 1 to {most}"),
                };
                // A width, not a shape: the rows it stands in are the song's own lanes', found
                // again once a song is loaded.
                args.grid = LaneGrid::of(Screen::MAX_LANES, across).rows().to_vec();
            }
            Some("--grid-speed") => {
                args.grid_speed = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--grid-speed needs on or off"),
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
                    Some("on") => true,
                    Some("off") => false,
                    _ => bail!("--chords needs on or off"),
                };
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
            Some("--no-count-in") => args.practice.count_in = false,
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
            Some("--click-volume") => {
                args.practice.click_volume = it
                    .next()
                    .and_then(|s| s.to_str()?.trim_end_matches('%').parse().ok())
                    .filter(|p| pm_audio::CLICK_VOLUME_RANGE.contains(p))
                    .with_context(|| {
                        format!(
                            "--click-volume needs a percent from {} to {}",
                            pm_audio::CLICK_VOLUME_RANGE.start(),
                            pm_audio::CLICK_VOLUME_RANGE.end()
                        )
                    })?;
            }
            Some("--loop") => {
                let (a, b) = it
                    .next()
                    .as_ref()
                    .and_then(|s| s.to_str())
                    .and_then(practice::parse_loop)
                    .context("--loop needs A,B in seconds, B at least a quarter second after A")?;
                args.practice.loop_a = Some(a);
                args.practice.loop_b = Some(b);
            }
            Some("--transpose") => {
                args.practice.transpose = it
                    .next()
                    .and_then(|s| s.to_str()?.trim_start_matches('+').parse().ok())
                    .filter(|t: &i8| t.abs() <= practice::TRANSPOSE_MAX)
                    .with_context(|| {
                        format!(
                            "--transpose needs semitones from -{0} to {0}",
                            practice::TRANSPOSE_MAX
                        )
                    })?;
            }
            Some("--speed") => {
                args.practice.speed = it
                    .next()
                    .and_then(|s| s.to_str()?.trim_end_matches('%').parse().ok())
                    .filter(|p| pm_audio::SPEED_RANGE.contains(p))
                    .with_context(|| {
                        format!(
                            "--speed needs a percent from {} to {}",
                            pm_audio::SPEED_RANGE.start(),
                            pm_audio::SPEED_RANGE.end()
                        )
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
            Some("--port-list") => {
                args.port_list = match it.next().as_ref().and_then(|s| s.to_str()) {
                    Some("out") => Some(pm_midi::Direction::Out),
                    Some("in") => Some(pm_midi::Direction::In),
                    _ => bail!("--port-list needs out or in"),
                };
            }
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
                println!("{USAGE}{MIDI_USAGE}");
                std::process::exit(0);
            }
            Some(s) if s.starts_with("--") => bail!("unknown option {s}"),
            _ if args.song.is_none() => args.song = Some(arg.into()),
            _ => bail!("only one song can be given"),
        }
    }
    Ok(args)
}

/// The data folder: `%APPDATA%\PianoMachine` on Windows,
/// `~/Library/Application Support/PianoMachine` on macOS, `~/.local/share/pianomachine` on Linux,
/// and the container's Application Support folder on iOS ([`ioscfg`]). `PM_DATA` names another for
/// the run, so a trial run or a screenshot reads none of the person's packages.
fn data_dir() -> Option<PathBuf> {
    if let Some(dirs) = ioscfg::dirs() {
        return Some(dirs.support.clone());
    }
    if let Some(named) = std::env::var_os("PM_DATA").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(named));
    }
    let name = if cfg!(any(windows, target_os = "macos")) {
        "PianoMachine"
    } else {
        "pianomachine"
    };
    directories::BaseDirs::new().map(|dirs| dirs.data_dir().join(name))
}

/// The data folder's `packages` folder; on iOS the one in `Documents`, which the Files app shows,
/// so a package can be copied in by hand.
/// The folder of loose MIDI and KAR files to read: the first of the folders remembered, when it
/// is still a folder. A folder that has gone is left in the list and simply not read.
fn open_song_folder(settings: &settings::Settings) -> Option<PathBuf> {
    settings
        .song_folders
        .first()
        .map(PathBuf::from)
        .filter(|dir| dir.is_dir())
}

fn default_packages_dir() -> Option<PathBuf> {
    if let Some(dirs) = ioscfg::dirs() {
        return Some(dirs.documents.join("packages"));
    }
    data_dir().map(|dir| dir.join("packages"))
}

/// The data folder's `soundfonts` folder, where Colombo is downloaded to.
fn soundfonts_dir() -> Option<PathBuf> {
    data_dir().map(|dir| dir.join("soundfonts"))
}

/// Every folder packages are read from, and problems finding them. The data folder's is created
/// when missing, so there is somewhere to put packages.
fn package_dirs(args: &Args) -> (Vec<PathBuf>, Option<PathBuf>, Vec<String>) {
    let mut dirs = args.packages.clone();
    if let Some(list) = std::env::var_os("PM_PACKAGES").filter(|v| !v.is_empty()) {
        dirs.extend(std::env::split_paths(&list));
    }
    let mut problems = Vec::new();
    let default = default_packages_dir();
    match &default {
        Some(dir) => match std::fs::create_dir_all(dir) {
            Ok(()) => dirs.push(dir.clone()),
            Err(e) => problems.push(say_with(
                "folder-cannot-create",
                &[
                    ("folder", dir.display().to_string().into()),
                    ("error", e.to_string().into()),
                ],
            )),
        },
        None => problems.push(say("folder-none")),
    }
    (dirs, default, problems)
}

/// The playing position, smoothed between the audio thread's updates.
/// The song's time for the screen, moving smoothly between the audio thread's reports.
///
/// **The reports are uneven**: the audio thread reports once per buffer, when it fills one, and a
/// device fills them in bursts. An iPad's are longer than a desktop's, and it may fill two close
/// together and then none for a while. Snapping to each report made the falling notes jump a little
/// on every buffer, constantly. So what is shown runs on the wall clock at the song's speed, and is
/// steered a fraction of the way toward the reports each frame ([`STEER`], at most
/// [`STEER_MAX_US`]): a report early or late moves it a little over many frames, never back,
/// rather than at once.
///
/// **What is shown is what is heard**: a report is the position the audio thread has just
/// rendered, which the speakers play some tens of milliseconds later (42 ms on a desktop's own
/// output, more over Bluetooth). Shown as reported, the notes reached the keyboard before they were
/// heard. So the target runs behind the reports by the lag the audio thread measures, plus the
/// person's own note timing, and steering takes the screen there.
#[derive(Default)]
struct Clock {
    reported_us: u64,
    at: Option<Instant>,
    /// What was shown last, and when.
    shown: Option<(u64, Instant)>,
    /// When the song last started moving, and how many frames since: for the start's trace.
    started: Option<(Instant, u32)>,
    /// Whether the song has started moving and no report has come since: then nothing is carried
    /// forward. An iPad's audio took half a second to send its first report after Play, and
    /// carrying the time on through that ran the notes ahead and snapped them back, up and down.
    waiting: bool,
    /// Whether the last report went back from the one before: a seek or a loop, which is the
    /// only thing that moves what is shown back.
    went_back: bool,
}

/// How much of the gap between what is shown and the reports is closed each frame.
const STEER: i64 = 32;

/// The most a frame's step is changed by steering, in microseconds: about six percent of a 60 Hz
/// frame. Steering harder showed: on an iPad an eighth of the gap moved the song's time up to
/// 7 ms off the wall clock in one frame, which is a visible jump. The two clocks run at the same
/// rate, so a small, steady correction keeps up.
const STEER_MAX_US: i64 = 1_000;

/// A gap past which what is shown jumps to the reports at once: a seek or a loop, back only when
/// the reports went back.
const SNAP_US: i64 = 150_000;

/// The most time carried forward past the last report, should the reports stop.
const CARRY_US: u64 = 250_000;

impl Clock {
    /// The time to show at `now`, from the last report: `reported_us`, while `playing` at `speed`
    /// percent, `behind_us` of the wall clock behind the reports (less than none is ahead).
    fn now_at(
        &mut self,
        reported_us: u64,
        playing: bool,
        speed: u16,
        behind_us: i64,
        now: Instant,
    ) -> u64 {
        if reported_us != self.reported_us || self.at.is_none() {
            self.went_back = reported_us < self.reported_us;
            self.waiting = false;
            self.reported_us = reported_us;
            self.at = Some(now);
        }
        if !playing {
            self.shown = None;
            self.started = None;
            return reported_us;
        }
        if self.shown.is_none() {
            self.waiting = true;
        }
        let at_speed = |from: Instant| {
            now.saturating_duration_since(from).as_micros() as u64 * u64::from(speed) / 100
        };
        let carried = if self.waiting {
            0
        } else {
            self.at.map_or(0, at_speed).min(CARRY_US)
        };
        let behind = behind_us * i64::from(speed) / 100;
        let target = (reported_us + carried).saturating_add_signed(-behind);
        let shown = match self.shown {
            // Waiting for the music to move: so is what is shown, where it stopped; steering takes
            // it behind the reports once they move, rather than back at once.
            Some(_) if self.waiting => reported_us,
            Some((shown, then)) => {
                let ran = shown + at_speed(then);
                let gap = target as i64 - ran as i64;
                if gap > SNAP_US || (gap < -SNAP_US && self.went_back) {
                    target
                } else if gap < -SNAP_US {
                    // Ahead of the reports with no seek: wait for them rather than go back.
                    shown
                } else {
                    let steer = (gap / STEER).clamp(-STEER_MAX_US, STEER_MAX_US);
                    ran.saturating_add_signed(steer).max(shown)
                }
            }
            None => reported_us,
        };
        self.shown = Some((shown, now));
        // The first two seconds, frame by frame, at trace level: what jumps when a song starts.
        let (since, frames) = self.started.get_or_insert((now, 0));
        *frames += 1;
        if *frames <= 120 {
            tracing::trace!(
                target: "pianomachine::clock",
                ms = now.saturating_duration_since(*since).as_millis() as u64,
                reported_ms = reported_us / 1000,
                target_ms = target / 1000,
                shown_ms = shown / 1000,
                "clock"
            );
        }
        shown
    }
}

/// How evenly frames come, logged every [`FrameMeter::EVERY`] at debug level under
/// `pianomachine::frames`: for finding why the falling notes are not smooth on a device
/// (`RUST_LOG=info,pianomachine::frames=debug`).
///
/// Per frame: the time from one present to the next, the time spent on events and on drawing, and,
/// while a song plays, how far the song's time moved against the wall clock at the song's speed,
/// which is what a jump on screen is.
#[derive(Default)]
struct FrameMeter {
    since: Option<Instant>,
    last_present: Option<Instant>,
    last_song: Option<(u64, Instant)>,
    frames: u32,
    longest_us: u64,
    /// Frames more than 1.2 of a 60 Hz frame apart: a refresh likely missed.
    late: u32,
    events_us: u64,
    draw_us: u64,
    /// The largest gap between how far the song moved in a frame and how far it should have.
    step_off_us: u64,
}

impl FrameMeter {
    const EVERY: Duration = Duration::from_secs(5);

    fn frame(
        &mut self,
        start: Instant,
        events_done: Instant,
        drawn: Instant,
        song: Option<(u64, u16)>,
    ) {
        if !tracing::enabled!(target: "pianomachine::frames", tracing::Level::DEBUG) {
            return;
        }
        let now = Instant::now();
        let us = |d: Duration| d.as_micros() as u64;
        self.frames += 1;
        self.events_us = self.events_us.max(us(events_done - start));
        self.draw_us = self.draw_us.max(us(drawn - events_done));
        if let Some(last) = self.last_present {
            let gap = us(now - last);
            self.longest_us = self.longest_us.max(gap);
            if gap > 20_000 {
                self.late += 1;
            }
        }
        self.last_present = Some(now);
        match (song, self.last_song) {
            (Some((at, speed)), Some((was, then))) => {
                let moved = at.saturating_sub(was);
                let should = us(start - then) * u64::from(speed) / 100;
                self.step_off_us = self.step_off_us.max(moved.abs_diff(should));
                self.last_song = Some((at, start));
            }
            (Some((at, _)), None) => self.last_song = Some((at, start)),
            (None, _) => self.last_song = None,
        }
        let since = *self.since.get_or_insert(now);
        if now - since >= Self::EVERY {
            let secs = (now - since).as_secs_f32();
            tracing::debug!(
                target: "pianomachine::frames",
                fps = format_args!("{:.1}", self.frames as f32 / secs),
                longest_ms = format_args!("{:.1}", self.longest_us as f32 / 1000.0),
                late = self.late,
                events_ms = format_args!("{:.1}", self.events_us as f32 / 1000.0),
                draw_ms = format_args!("{:.1}", self.draw_us as f32 / 1000.0),
                song_step_off_ms = format_args!("{:.1}", self.step_off_us as f32 / 1000.0),
                "frames"
            );
            *self = Self {
                last_present: self.last_present,
                last_song: self.last_song,
                ..Self::default()
            };
        }
    }
}

/// What a song with curated parts was prepared from, to prepare it again grouped the other way.
/// A loose file has none: its parts are already by channel.
struct Curation {
    /// The song's MIDI file, as the package holds it.
    midi: Arc<[u8]>,
    /// Its entry: the curated parts, the fixes and the default transpose.
    entry: Arc<SongEntry>,
    /// How its notes are grouped now.
    grouping: Grouping,
}

/// A song ready to play: its notes, its parts, and each part's switches.
struct Loaded {
    song: Arc<Song>,
    parts: Arc<Parts>,
    /// What it was prepared from, when it has curated parts to switch from and back to.
    curation: Option<Curation>,
    /// Whether the player plays each part, by part number: its notes are drawn. A song opens with
    /// none played, every part falling instead, and every part can be taken off the screen, which then shows no notes.
    played: Vec<bool>,
    /// Whether every part falls for now (Show every part), whatever its role, on a lane of its
    /// own left of the others: the roles keep their values, and can be changed, while it lasts,
    /// and the other lanes show them as usual.
    play_all: bool,
    /// Whether, while [`Loaded::play_all`], the every lane is alone on the screen, the parts'
    /// own lanes hidden: a right-click on Show every part, or a long press on a touch screen.
    every_alone: bool,
    /// Whether each part is silent, by part number. The UI's copy; the audio thread reads
    /// [`pm_audio::Shared::mutes`].
    muted: Vec<bool>,
    /// Whether each part is soloed, by part number: while any is, the others and the notes in no
    /// part are silent too. [`App::sync_mutes`] gives the audio thread what results.
    solo: Vec<bool>,
    /// The lane each part's notes fall on, from 0, by part number: always below `lanes`.
    lane: Vec<u8>,
    /// The player's color override for each part, by part number; `None` uses the part's automatic
    /// kind shade.
    part_color: Vec<Option<pm_display::color::Rgb>>,
    /// How many lanes there are: from 1 to [`Screen::MAX_LANES`].
    lanes: u8,
    /// The lane the Lyrics line is on, from 0, always below `lanes`: alone there, with no
    /// part played on it, the lyrics are drawn on it rather than in the row above the notes.
    lyrics_lane: u8,
    /// Where the Lyrics line puts the lyrics: on their lane (View), where the View panel's
    /// switch puts them (Default), or nowhere (Off).
    lyrics_place: LyricsPlace,
    /// Each lane's name, by lane from 0; empty for none. At least `lanes` long: past them,
    /// the names of the lanes taken away, most recent first, which a lane added takes back, so
    /// a lane taken away by mistake comes back named. Never saved but in a view, and then only
    /// the lanes there are.
    lane_names: Vec<String>,
    /// Whether each lane is hidden on the stage without deleting it, by lane from 0.
    lane_hidden: Vec<bool>,
    /// What each lane shows, its parts' notes or chords, by lane from 0.
    lane_types: Vec<LaneType>,
    /// Whether each lane of chords shows a slash chord's bass, by lane from 0.
    lane_bass: Vec<LaneBass>,
    /// What each lane of chords is drawn as, by lane from 0.
    lane_instruments: Vec<LaneInstrument>,
    /// The part the parts list's cursor is on, once it has been moved.
    cursor: Option<usize>,
    /// Whether the cursor is on the Lyrics line rather than on a part: its row is lit and the
    /// screen frames the lane the lyrics have, while the part in focus is left as it was.
    lyrics_cursor: bool,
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
}

/// The shape `view` stands its lanes in: the grid it saved, or, for a view saved before the
/// grid was, the lanes a row it saved instead. Either way it is made to hold the view's own
/// lanes, so the grid and the count cannot disagree.
fn view_grid(view: &views::View) -> LaneGrid {
    let lanes = view.lanes.clamp(1, Screen::MAX_LANES);
    let grid = if view.grid.is_empty() {
        LaneGrid::of(lanes, view.row_lanes)
    } else {
        LaneGrid::new(&view.grid)
    };
    grid.with_shares(&view.row_heights)
        .with_equal(view.equal_boxes)
        .holding(lanes)
}

impl Loaded {
    fn new(song: Song, parts: Parts) -> Self {
        let count = parts.parts.len();
        let mut notes = vec![0usize; count];
        for (note, &part) in song.notes.iter().zip(&parts.note_part) {
            if let Some(n) = notes.get_mut(usize::from(part)).filter(|_| !note.drums) {
                *n += 1;
            }
        }
        // The first of the busiest, so a tie goes to the part listed first.
        let busiest = notes
            .iter()
            .enumerate()
            .rev()
            .max_by_key(|(_, n)| **n)
            .map_or(0, |(part, _)| part);
        let sings = singing_parts(&song, &parts);
        Self {
            song: Arc::new(song),
            parts: Arc::new(parts),
            curation: None,
            // A song opens with no part played and every part falling, beside the lanes: the
            // whole song first, then the parts the player picks.
            played: vec![false; count],
            play_all: true,
            every_alone: false,
            muted: vec![false; count],
            solo: vec![false; count],
            lane: vec![0; count],
            part_color: vec![None; count],
            lanes: 1,
            lyrics_lane: 0,
            lyrics_place: LyricsPlace::Default,
            lane_names: vec![String::new()],
            lane_hidden: vec![false],
            lane_types: vec![LaneType::Notes],
            lane_bass: vec![LaneBass::Auto],
            lane_instruments: vec![LaneInstrument::Keys],
            cursor: None,
            lyrics_cursor: false,
            busiest,
            sings,
            drum_muted: [false; DrumTrack::ALL.len()],
            drum_solo: [false; DrumTrack::ALL.len()],
            hash: None,
        }
    }

    /// Every part back as the song opened: none played, every part falling beside the lanes,
    /// none muted or soloed, one lane, and every drum track sounding. The cursor and the scroll
    /// stay.
    fn reset(&mut self) {
        self.set_every(Every::Beside);
        self.played.fill(false);
        for switches in [&mut self.muted, &mut self.solo] {
            switches.fill(false);
        }
        self.lane.fill(0);
        self.part_color.fill(None);
        self.lanes = 1;
        self.lyrics_lane = 0;
        self.lyrics_place = LyricsPlace::Default;
        self.lyrics_cursor = false;
        self.lane_names = vec![String::new()];
        self.lane_hidden = vec![false];
        self.lane_types = vec![LaneType::Notes];
        self.lane_bass = vec![LaneBass::Auto];
        self.lane_instruments = vec![LaneInstrument::Keys];
        self.drum_muted = [false; DrumTrack::ALL.len()];
        self.drum_solo = [false; DrumTrack::ALL.len()];
    }

    /// Moves `part` to the next lane, from the last lane there is back to the first; with
    /// `back`, to the one before. Every lane counts, empty or not: each one is drawn, so a
    /// step walks the lanes the player made. Never makes a lane: a click on the part's
    /// lane chip, or Alt with the part's number.
    fn step_lane(&mut self, part: usize, back: bool) {
        let round = self.lanes.max(1);
        let from = self.own_lane(part) % round;
        if let Some(lane) = self.lane.get_mut(part) {
            let step = if back { round - 1 } else { 1 };
            *lane = (from + step) % round;
        }
    }

    /// Puts `part` on `lane`, from 0: a cell of the lane picker. Never makes a lane, so a
    /// lane past the ones there are is let be, as [stepping](Loaded::step_lane) never
    /// reaches one.
    fn put_on_lane(&mut self, part: usize, lane: u8) {
        if lane < self.lanes
            && let Some(on) = self.lane.get_mut(part)
        {
            *on = lane;
        }
    }

    /// Puts the Lyrics line on `lane`, from 0: a cell of its lane picker.
    fn put_lyrics_on_lane(&mut self, lane: u8) {
        if lane < self.lanes {
            self.lyrics_lane = lane;
        }
    }

    /// Moves the Lyrics line to the next lane, from the last lane there is back to the
    /// first: **View** again, while the lyrics are on a lane of their own. Every lane
    /// counts, empty or not, as a part's step does.
    fn step_lyrics_lane(&mut self) {
        let round = self.lanes.max(1);
        self.lyrics_lane = (self.own_lyrics_lane() % round + 1) % round;
    }

    /// How many lanes are in use: one past the last lane anything stands on, parts and the
    /// Lyrics line alike, and at least one. The grid picker holds the lanes to this, so no
    /// lane a part is on is ever out of sight.
    fn lanes_in_use(&self) -> u8 {
        let lyrics = (!self.song.lyrics.is_empty()).then_some(self.lyrics_lane);
        self.lane
            .iter()
            .copied()
            .chain(lyrics)
            .max()
            .map_or(1, |last| last + 1)
            .min(self.lanes)
    }

    /// Makes the lanes `lanes`, from [the lanes in use](Loaded::lanes_in_use) to
    /// [`Screen::MAX_LANES`]: a cell of the Parts panel's grid picker. Refused, saying how many
    /// are in use, where the grid asked for has no room for them; `force` takes them away all the
    /// same, one at a time, so the parts on them move to the lane before as Alt+`-` does.
    fn set_lanes(&mut self, lanes: u8, force: bool) -> Result<(), String> {
        let lanes = lanes.clamp(1, Screen::MAX_LANES);
        let in_use = self.lanes_in_use();
        if lanes < in_use {
            if !force {
                return Err(say_with("lanes-grid-in-use", &[("count", in_use.into())]));
            }
            while self.lanes > lanes {
                self.remove_lane()?;
            }
            return Ok(());
        }
        self.lanes = lanes;
        self.pad_lane_names();
        self.pad_lane_hidden();
        self.pad_lane_types();
        Ok(())
    }

    /// The lane `part` falls on, from 0: the one it was put on, or the last lane where that
    /// is past the lanes there are, as the screen draws it. The picker keeps the lanes to
    /// [those in use](Loaded::lanes_in_use), so only the command line and a view put a part
    /// past them.
    fn own_lane(&self, part: usize) -> u8 {
        self.lane
            .get(part)
            .copied()
            .unwrap_or(0)
            .min(self.lanes - 1)
    }

    /// The lane the Lyrics line falls on, from 0, the same way.
    fn own_lyrics_lane(&self) -> u8 {
        self.lyrics_lane.min(self.lanes - 1)
    }

    /// Puts the Lyrics line alone on a lane, right of the others, where the lyrics are drawn
    /// in two rows: a right-click on its lane chip. When no part is played on the last
    /// lane, it goes there and no lane is made; refused, saying why, with as many lanes as
    /// there can be.
    fn lyrics_new_lane(&mut self) -> Result<(), String> {
        let last = self.lanes - 1;
        let taken = (0..self.lane.len()).any(|i| self.own_lane(i) == last && self.played[i]);
        if last == 0 || taken {
            self.add_lane()?;
        }
        self.lyrics_lane = self.lanes - 1;
        self.lyrics_place = LyricsPlace::Lane;
        Ok(())
    }

    /// Puts `part` alone on a new lane, right of the others, and plays it, as only a part
    /// played falls: Alt+Shift with the part's number, or a right-click on its lane chip or its
    /// View. When no other part is played on the last lane, the part goes
    /// there instead, and no lane is made. Refused, saying why, with as many lanes as there
    /// can be, or when the part is alone on the last lane and played already; alone there and
    /// not played, it is only played.
    fn new_lane(&mut self, part: usize) -> Result<(), String> {
        if part >= self.lane.len() {
            return Err(say_with("lanes-no-part", &[("part", (part + 1).into())]));
        }
        let lane = self.own_lane(part);
        let last = self.lanes - 1;
        let empty =
            !(0..self.lane.len()).any(|i| i != part && self.own_lane(i) == last && self.played[i]);
        if empty && last > 0 {
            if lane == last && self.played[part] {
                return Err(say_with("lanes-alone", &[("part", (part + 1).into())]));
            }
            self.lane[part] = last;
            self.set_played(part, true);
            return Ok(());
        }
        self.add_lane()?;
        self.lane[part] = self.lanes - 1;
        self.set_played(part, true);
        Ok(())
    }

    /// Moves every part to the next lane, the last lane's parts to the first, so each lane
    /// takes the place right of it (1 to 2, 2 to 3, 3 to 1) and the rightmost the first place;
    /// with `back`, the other way. An empty lane moves too. Refused with one lane.
    fn rotate_lanes(&mut self, back: bool) -> Result<(), String> {
        let lanes = self.lanes;
        if lanes <= 1 {
            return Err(say("lanes-nothing-to-rotate"));
        }
        let step = if back { lanes - 1 } else { 1 };
        // Rotating settles a part past the lanes onto the last one: it moves the lanes
        // drawn, so a part not on one of them has nothing to trade places with.
        for part in 0..self.lane.len() {
            self.lane[part] = (self.own_lane(part) + step) % lanes;
        }
        self.lyrics_lane = (self.own_lyrics_lane() + step) % lanes;
        // A name stays with its lane's parts.
        self.pad_lane_names();
        self.pad_lane_hidden();
        self.pad_lane_types();
        let names = &mut self.lane_names[..usize::from(lanes)];
        let hidden = &mut self.lane_hidden[..usize::from(lanes)];
        let types = &mut self.lane_types[..usize::from(lanes)];
        let bass = &mut self.lane_bass[..usize::from(lanes)];
        if back {
            names.rotate_left(1);
            hidden.rotate_left(1);
            types.rotate_left(1);
            bass.rotate_left(1);
        } else {
            names.rotate_right(1);
            hidden.rotate_right(1);
            types.rotate_right(1);
            bass.rotate_right(1);
        }
        let instruments = &mut self.lane_instruments[..usize::from(lanes)];
        if back {
            instruments.rotate_left(1);
        } else {
            instruments.rotate_right(1);
        }
        Ok(())
    }

    /// One lane more, with no part on it, right of the others; refused, saying why, with as
    /// many as there can be.
    fn add_lane(&mut self) -> Result<(), String> {
        if self.lanes >= Screen::MAX_LANES {
            return Err(say_with(
                "lanes-at-most",
                &[("count", Screen::MAX_LANES.into())],
            ));
        }
        self.lanes += 1;
        // The name of the lane last taken away, if any, is the new lane's.
        if self.lane_names.len() < usize::from(self.lanes) {
            self.lane_names.push(String::new());
        }
        self.pad_lane_hidden();
        self.lane_hidden[usize::from(self.lanes) - 1] = false;
        self.pad_lane_types();
        self.lane_types[usize::from(self.lanes) - 1] = LaneType::Notes;
        self.lane_bass[usize::from(self.lanes) - 1] = LaneBass::Auto;
        self.lane_instruments[usize::from(self.lanes) - 1] = LaneInstrument::Keys;
        Ok(())
    }

    /// The name of lane `lane`, from 0; empty for none.
    fn lane_name(&self, lane: u8) -> &str {
        self.lane_names
            .get(usize::from(lane))
            .filter(|_| lane < self.lanes)
            .map_or("", String::as_str)
    }

    /// Names lane `lane`, from 0; an empty `name` takes its name away. A lane past the
    /// lanes there are is left alone.
    fn name_lane(&mut self, lane: u8, name: &str) {
        if lane < self.lanes {
            self.pad_lane_names();
            self.lane_names[usize::from(lane)] = name.trim().to_owned();
        }
    }

    /// The lanes' names, one a lane.
    fn current_lane_names(&self) -> Vec<String> {
        (0..self.lanes)
            .map(|lane| self.lane_name(lane).to_owned())
            .collect()
    }

    /// Makes [`Loaded::lane_names`] at least as long as the lanes, with no name for those it
    /// lacked.
    fn pad_lane_names(&mut self) {
        let lanes = usize::from(self.lanes);
        if self.lane_names.len() < lanes {
            self.lane_names.resize(lanes, String::new());
        }
    }

    /// Makes [`Loaded::lane_hidden`] at least as long as the lanes, visible by default.
    fn pad_lane_hidden(&mut self) {
        let lanes = usize::from(self.lanes);
        if self.lane_hidden.len() < lanes {
            self.lane_hidden.resize(lanes, false);
        }
    }

    /// Whether lane `lane` (from 0) is hidden on the stage.
    fn lane_is_hidden(&self, lane: u8) -> bool {
        lane < self.lanes
            && self
                .lane_hidden
                .get(usize::from(lane))
                .copied()
                .unwrap_or(false)
    }

    /// The lanes' hidden flags, one per lane.
    fn current_lane_hidden(&self) -> Vec<bool> {
        (0..self.lanes)
            .map(|lane| self.lane_is_hidden(lane))
            .collect()
    }

    /// Makes [`Loaded::lane_types`], [`Loaded::lane_bass`] and [`Loaded::lane_instruments`] at
    /// least as long as the lanes, showing notes, the bass as the View panel says and on keys, by
    /// default.
    fn pad_lane_types(&mut self) {
        let lanes = usize::from(self.lanes);
        if self.lane_types.len() < lanes {
            self.lane_types.resize(lanes, LaneType::Notes);
        }
        if self.lane_bass.len() < lanes {
            self.lane_bass.resize(lanes, LaneBass::Auto);
        }
        if self.lane_instruments.len() < lanes {
            self.lane_instruments.resize(lanes, LaneInstrument::Keys);
        }
    }

    /// Whether lane `lane` (from 0), showing chords, shows a slash chord's bass.
    fn lane_bass(&self, lane: u8) -> LaneBass {
        if lane < self.lanes {
            self.lane_bass
                .get(usize::from(lane))
                .copied()
                .unwrap_or_default()
        } else {
            LaneBass::Auto
        }
    }

    /// Whether each lane shows a slash chord's bass, one per lane.
    fn current_lane_bass(&self) -> Vec<LaneBass> {
        (0..self.lanes).map(|lane| self.lane_bass(lane)).collect()
    }

    /// Sets whether lane `lane` (from 0) shows a slash chord's bass; a lane past the lanes there
    /// are is left alone.
    fn set_lane_bass(&mut self, lane: u8, bass: LaneBass) {
        if lane < self.lanes {
            self.pad_lane_types();
            self.lane_bass[usize::from(lane)] = bass;
        }
    }

    /// What lane `lane` (from 0), showing chords, is drawn as.
    fn lane_instrument(&self, lane: u8) -> LaneInstrument {
        if lane < self.lanes {
            self.lane_instruments
                .get(usize::from(lane))
                .copied()
                .unwrap_or_default()
        } else {
            LaneInstrument::Keys
        }
    }

    /// What each lane, showing chords, is drawn as, one per lane.
    fn current_lane_instruments(&self) -> Vec<LaneInstrument> {
        (0..self.lanes)
            .map(|lane| self.lane_instrument(lane))
            .collect()
    }

    /// Sets what lane `lane` (from 0), showing chords, is drawn as; a lane past the lanes there
    /// are is left alone.
    fn set_lane_instrument(&mut self, lane: u8, instrument: LaneInstrument) {
        if lane < self.lanes {
            self.pad_lane_types();
            self.lane_instruments[usize::from(lane)] = instrument;
        }
    }

    /// What lane `lane` (from 0) shows.
    fn lane_type(&self, lane: u8) -> LaneType {
        if lane < self.lanes {
            self.lane_types
                .get(usize::from(lane))
                .copied()
                .unwrap_or_default()
        } else {
            LaneType::Notes
        }
    }

    /// What each lane shows, one per lane.
    fn current_lane_types(&self) -> Vec<LaneType> {
        (0..self.lanes).map(|lane| self.lane_type(lane)).collect()
    }

    /// Whether the song's chord marks read as a chart, for a lane of chords to show.
    fn has_chart(&self) -> bool {
        pm_song::read_chart(&self.song.chord_marks).is_some()
    }

    /// Sets what lane `lane` (from 0) shows; a lane past the lanes there are is left alone.
    fn set_lane_type(&mut self, lane: u8, kind: LaneType) {
        if lane < self.lanes {
            self.pad_lane_types();
            self.lane_types[usize::from(lane)] = kind;
        }
    }

    /// Shows or hides lane `lane` (from 0) on the stage without deleting it.
    fn toggle_lane_hidden(&mut self, lane: u8) {
        if lane < self.lanes {
            self.pad_lane_hidden();
            let slot = &mut self.lane_hidden[usize::from(lane)];
            *slot = !*slot;
        }
    }

    /// The parts currently falling on lane `lane` (from 0), in part order.
    fn lane_parts(&self, lane: u8) -> Vec<usize> {
        (0..self.played.len())
            .filter(|&part| self.played[part] && self.own_lane(part) == lane)
            .collect()
    }

    /// Whether every part on lane `lane` is muted (`false` when the lane has no parts).
    fn lane_muted(&self, lane: u8) -> bool {
        let parts = self.lane_parts(lane);
        !parts.is_empty()
            && parts
                .iter()
                .all(|&p| self.muted.get(p).copied().unwrap_or(false))
    }

    /// Whether every part on lane `lane` is soloed (`false` when the lane has no parts).
    fn lane_solo(&self, lane: u8) -> bool {
        let parts = self.lane_parts(lane);
        !parts.is_empty()
            && parts
                .iter()
                .all(|&p| self.solo.get(p).copied().unwrap_or(false))
    }

    /// Mutes or unmutes every part on lane `lane`: if all are muted, unmutes them all;
    /// otherwise mutes them all.
    fn toggle_lane_mute(&mut self, lane: u8) {
        let parts = self.lane_parts(lane);
        if parts.is_empty() {
            return;
        }
        let mute = !self.lane_muted(lane);
        for part in parts {
            if let Some(slot) = self.muted.get_mut(part) {
                *slot = mute;
            }
        }
    }

    /// Solos or unsolos every part on lane `lane`: if all are soloed, unsolos them all;
    /// otherwise solos them all.
    fn toggle_lane_solo(&mut self, lane: u8) {
        let parts = self.lane_parts(lane);
        if parts.is_empty() {
            return;
        }
        let solo = !self.lane_solo(lane);
        for part in parts {
            if let Some(slot) = self.solo.get_mut(part) {
                *slot = solo;
            }
        }
    }

    /// One lane fewer: the rightmost with no part on it, or else the last, whose parts go to
    /// the one before it. Refused with one lane left.
    fn remove_lane(&mut self) -> Result<(), String> {
        if self.lanes <= 1 {
            return Err(say("lanes-at-least"));
        }
        // In a song with lyrics their lane is not empty: they may have it to themselves.
        let lyrics = (!self.song.lyrics.is_empty()).then_some(self.lyrics_lane);
        let gone = (0..self.lanes)
            .rev()
            .find(|r| !self.lane.contains(r) && Some(*r) != lyrics)
            .unwrap_or(self.lanes - 1);
        // An empty lane's place closes up; the last lane's parts join the one before it.
        for lane in self.lane.iter_mut().chain([&mut self.lyrics_lane]) {
            if *lane >= gone && *lane > 0 {
                *lane -= 1;
            }
        }
        self.lanes -= 1;
        // Its name waits past the lanes for the next lane added.
        self.lane_names.resize(
            self.lane_names.len().max(usize::from(gone) + 1),
            String::new(),
        );
        let name = self.lane_names.remove(usize::from(gone));
        self.lane_names.insert(usize::from(self.lanes), name);
        if usize::from(gone) < self.lane_hidden.len() {
            self.lane_hidden.remove(usize::from(gone));
        }
        self.pad_lane_hidden();
        if usize::from(gone) < self.lane_types.len() {
            self.lane_types.remove(usize::from(gone));
        }
        if usize::from(gone) < self.lane_bass.len() {
            self.lane_bass.remove(usize::from(gone));
        }
        if usize::from(gone) < self.lane_instruments.len() {
            self.lane_instruments.remove(usize::from(gone));
        }
        self.pad_lane_types();
        Ok(())
    }

    /// Sets the lanes as the command line gives them: `lanes` of them, or as many as the
    /// highest lane in `lane` or `lyrics` needs, each part of `lane`, (part, lane), on its
    /// lane, and the Lyrics line on `lyrics`.
    fn place_lanes(&mut self, lanes: u8, lane: &[(usize, u8)], lyrics: Option<u8>) {
        let needed = lane
            .iter()
            .map(|&(_, r)| r)
            .chain(lyrics)
            .map(|r| r + 1)
            .max()
            .unwrap_or(1);
        self.lanes = lanes.max(needed).clamp(1, Screen::MAX_LANES);
        self.lane_names = vec![String::new(); usize::from(self.lanes)];
        self.lane_hidden = vec![false; usize::from(self.lanes)];
        self.lane_types = vec![LaneType::Notes; usize::from(self.lanes)];
        self.lane_bass = vec![LaneBass::Auto; usize::from(self.lanes)];
        self.lane_instruments = vec![LaneInstrument::Keys; usize::from(self.lanes)];
        for &(part, r) in lane {
            if let Some(slot) = self.lane.get_mut(part) {
                *slot = r.min(self.lanes - 1);
            }
        }
        self.lyrics_lane = lyrics.unwrap_or(self.lyrics_lane).min(self.lanes - 1);
        if lyrics.is_some() {
            self.lyrics_place = LyricsPlace::Lane;
        }
    }

    /// The part in focus in focus mode: the cursor's, or before it has moved the busiest.
    fn focus(&self) -> usize {
        self.cursor.unwrap_or(self.busiest)
    }

    /// Starts or ends Show every part, in which every part falls whatever its role, on a lane of
    /// its own left of the others: the Show every part button. The roles are left as they are, and
    /// change as usual meanwhile on the other lanes.
    #[cfg(test)]
    fn toggle_play_all(&mut self) {
        self.set_every(if self.play_all {
            Every::Off
        } else {
            Every::Beside
        });
    }

    /// How Show every part stands.
    fn every(&self) -> Every {
        match (self.play_all, self.every_alone) {
            (false, _) => Every::Off,
            (true, false) => Every::Beside,
            (true, true) => Every::Alone,
        }
    }

    /// Puts Show every part in `every`.
    fn set_every(&mut self, every: Every) {
        self.play_all = every != Every::Off;
        self.every_alone = every == Every::Alone;
    }

    /// Solos or unsolos every part in the same instrument family as `part`: if all parts in that
    /// family are soloed, unsolos them all; otherwise solos them all. Parts in other families are
    /// left alone.
    fn toggle_solo_family(&mut self, part: usize) {
        let Some(kind) = self
            .parts
            .parts
            .get(part)
            .map(|p| pm_display::PartKind::of_program(p.program))
        else {
            return;
        };
        let all_solo = self
            .parts
            .parts
            .iter()
            .enumerate()
            .filter(|(_, p)| pm_display::PartKind::of_program(p.program) == kind)
            .all(|(i, _)| self.solo.get(i).copied().unwrap_or(false));
        let solo = !all_solo;
        for (i, p) in self.parts.parts.iter().enumerate() {
            if pm_display::PartKind::of_program(p.program) == kind
                && let Some(slot) = self.solo.get_mut(i)
            {
                *slot = solo;
            }
        }
    }

    /// Plays `part` and no other.
    fn play_only(&mut self, part: usize) {
        if part < self.played.len() {
            for (i, slot) in self.played.iter_mut().enumerate() {
                *slot = i == part;
            }
        }
    }

    /// Plays `part` and no other part on its lane, leaving the other lanes as they are: a
    /// right-click on its Play or Shown button. Brings it into focus.
    fn play_alone_in_lane(&mut self, part: usize) {
        if part >= self.played.len() {
            return;
        }
        let lane_of = |i: usize| self.own_lane(i);
        let lane = lane_of(part);
        let alone: Vec<bool> = (0..self.played.len())
            .map(|i| i == part || (self.played[i] && lane_of(i) != lane))
            .collect();
        self.played = alone;
        self.cursor = Some(part);
    }

    /// Plays the parts given (`--part`) and no other; none given, or none in the song, leaves the
    /// parts as they are.
    fn play_parts(&mut self, parts: &[usize]) {
        let count = self.played.len();
        let mut given = parts.iter().filter(|&&part| part < count);
        if let Some(&first) = given.next() {
            self.play_only(first);
            for &part in given {
                self.set_played(part, true);
            }
        }
    }

    /// Puts the cursor on `part`, and nothing more: a click on a part's name.
    fn pick(&mut self, part: usize) {
        if part < self.played.len() {
            self.cursor = Some(part);
            self.lyrics_cursor = false;
        }
    }

    /// Puts the cursor on the Lyrics line: a click on its row, in a song with lyrics. The part in
    /// focus stays as it was, as nobody plays the words.
    fn pick_lyrics(&mut self) {
        self.lyrics_cursor = !self.song.lyrics.is_empty();
    }

    /// Plays `part` or stops; false for a part there is not. The last part played can be taken
    /// off the screen too, which then shows no notes. Playing a part brings it into focus.
    fn set_played(&mut self, part: usize, played: bool) -> bool {
        if part >= self.played.len() {
            return false;
        }
        self.played[part] = played;
        if played {
            self.cursor = Some(part);
            self.lyrics_cursor = false;
        }
        true
    }

    /// `part`'s role: whether it is played and whether it is muted.
    fn role(&self, part: usize) -> Option<Role> {
        Some(Role::of(*self.played.get(part)?, *self.muted.get(part)?))
    }

    /// A loose file read from `bytes`, curated as the Package Builder suggests
    /// ([`pm_pkg::spec::suggested_entry`]), so it can be switched to parts by channel as a packaged
    /// song can; by channel at once if those parts cannot be prepared.
    fn suggested(song: Song, bytes: Vec<u8>, title: String) -> Self {
        let midi: Arc<[u8]> = bytes.into();
        let entry = Arc::new(pm_pkg::spec::suggested_entry(song.clone(), title));
        match Self::curated(Arc::clone(&midi), entry, Grouping::Curated) {
            Ok(loaded) => loaded,
            Err(e) => {
                tracing::warn!("no suggested parts, by channel: {e}");
                let mut loaded = Self::loose(song);
                loaded.hash = Some(views::song_hash(&midi).into());
                loaded
            }
        }
    }

    /// A loose file, with one automatic part per channel.
    fn loose(song: Song) -> Self {
        let parts = Parts::automatic(&song);
        Self::new(song, parts)
    }

    /// A song with curated parts, prepared from `midi` and `entry` with its notes grouped as
    /// `grouping` says; it can be prepared again grouped the other way.
    fn curated(
        midi: Arc<[u8]>,
        entry: Arc<SongEntry>,
        grouping: Grouping,
    ) -> Result<Self, pm_pkg::PackageError> {
        let prepared = pm_pkg::prepare_as(&midi, &entry, grouping)?;
        Ok(Self::prepared(prepared, midi, entry, grouping))
    }

    /// As [`Loaded::curated`], for a song already prepared from `midi` and `entry`. Its parts are
    /// listed by GM family whatever order the package saved them in ([`Parts::by_family`]).
    fn prepared(
        prepared: pm_pkg::LoadedSong,
        midi: Arc<[u8]>,
        entry: Arc<SongEntry>,
        grouping: Grouping,
    ) -> Self {
        let mut loaded = Self::new(prepared.song, prepared.parts.by_family());
        loaded.hash = Some(views::song_hash(&midi).into());
        loaded.curation = Some(Curation {
            midi,
            entry,
            grouping,
        });
        loaded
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
        (scheme, soft_colors, note_strength, dim_sounding, chord_note_colors, chord_bass): (
            Scheme,
            bool,
            bool,
            bool,
            bool,
            bool,
        ),
        (held, held_drums): (u128, u128),
        drums_always: bool,
        (note_names, repeated_names, neck_names, auto_fit): (bool, bool, bool, bool),
    ) -> Shown<'a> {
        Shown {
            spotlight: None,
            lyrics,
            lyrics_lane: (self.lyrics_place == LyricsPlace::Lane).then_some(self.lyrics_lane),
            scheme,
            soft_colors,
            note_strength,
            dim_sounding,
            chord_note_colors,
            chord_bass,
            roll_chords: RollChords::Off,
            beat_lines: false,
            hit_line: false,
            every_grid: false,
            grid_speed: false,
            grid: LaneGrid::of(self.lanes, 0),
            of_row: None,
            last_chord: false,
            played_chords: None,
            input_keys: None,
            song: &self.song,
            parts: &self.parts,
            // Alone, the every lane takes the whole width, as with no part played.
            played: if self.every() == Every::Alone {
                &[]
            } else {
                &self.played
            },
            lane: &self.lane,
            lanes: self.lanes,
            lane_hidden: &self.lane_hidden,
            lane_types: &self.lane_types,
            lane_bass: &self.lane_bass,
            lane_instruments: &self.lane_instruments,
            lane_own: &[],
            every: self.play_all,
            note_names,
            repeated_names,
            neck_names,
            muted: &self.muted,
            solo: &self.solo,
            loop_marks: [practice.loop_a, practice.loop_b],
            transpose: practice.transpose,
            held,
            held_drums,
            drums_always,
            auto_fit,
            muted_tracks: DrumTrack::ALL.map(|track| !self.drum_audible(track)),
            solo_tracks: self.drum_solo,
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

    /// The parts list at `now_us`: each part's switches, its part color softened with `soft`
    /// (shown in the Parts panel and on its kind picture whatever color scheme is in use), and
    /// whether a note of it sounds.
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
                    played: self.played[i],
                    muted: self.muted[i],
                    solo: self.solo[i],
                    lane: self.own_lane(i),
                    // The screen says which parts miss their lane: see `App::parts_lines`.
                    off_lane: false,
                    color: Some(color),
                    icon_color: color,
                    sounding: Some(sounding[i]),
                    sings: self.sings[i],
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

    /// Whether a syllable of the lyrics is being sung at `now_us`, lighting the Lyrics line's
    /// light: a syllable shorter than a drum pad's flash counts for that long, as a note does.
    fn singing(&self, now_us: u64) -> bool {
        let Some(line) = self.song.lyric_line_at(now_us) else {
            return false;
        };
        self.song.lyrics[line].syllables.iter().any(|s| {
            let lasts = s.end_us.max(s.start_us + DrumTracks::FLASH_US);
            s.start_us <= now_us && now_us < lasts
        })
    }

    /// Whether the drums of `track` sound as switched: not muted, and soloed if any track is.
    fn drum_audible(&self, track: DrumTrack) -> bool {
        let soloing = self.drum_solo.contains(&true);
        !self.drum_muted[track as usize] && (!soloing || self.drum_solo[track as usize])
    }

    /// Whether `part` sounds as switched: not muted, and soloed if any part is.
    fn audible(&self, part: usize) -> bool {
        let soloing = self.solo.contains(&true);
        !self.muted.get(part).copied().unwrap_or(false)
            && (!soloing || self.solo.get(part).copied().unwrap_or(false))
    }

    /// The parts as they are set now, as a view called `name`, standing in the shape `grid`
    /// says, which is the app's rather than the song's.
    fn capture(&self, name: String, grid: LaneGrid) -> views::View {
        views::View {
            name,
            // A loose file's parts are by channel.
            by_channel: self.grouping().is_none_or(|g| g == Grouping::ByChannel),
            lanes: self.lanes,
            row_lanes: 0,
            grid: grid.rows().to_vec(),
            row_heights: grid.saved_shares(),
            equal_boxes: grid.equal(),
            lane_names: if self.current_lane_names().iter().all(String::is_empty) {
                Vec::new()
            } else {
                self.current_lane_names()
            },
            lane_hidden: if self.current_lane_hidden().iter().all(|&h| !h) {
                Vec::new()
            } else {
                self.current_lane_hidden()
            },
            lane_types: if self.current_lane_types().iter().all(|t| !t.chords()) {
                Vec::new()
            } else {
                self.current_lane_types()
                    .iter()
                    .map(|t| t.name().to_owned())
                    .collect()
            },
            lane_bass: if self
                .current_lane_bass()
                .iter()
                .all(|&b| b == LaneBass::Auto)
            {
                Vec::new()
            } else {
                self.current_lane_bass()
                    .iter()
                    .map(|b| b.name().to_owned())
                    .collect()
            },
            lane_instruments: if self
                .current_lane_instruments()
                .iter()
                .all(|&i| i == LaneInstrument::Keys)
            {
                Vec::new()
            } else {
                self.current_lane_instruments()
                    .iter()
                    .map(|i| i.name().to_owned())
                    .collect()
            },
            parts: self
                .parts
                .parts
                .iter()
                .enumerate()
                .map(|(i, part)| views::PartSetting {
                    name: part.name.clone(),
                    channels: views::channels(part),
                    played: self.played[i],
                    muted: self.muted[i],
                    solo: self.solo[i],
                    lane: self.own_lane(i),
                    color: self.part_color[i],
                })
                .collect(),
            lyrics_lane: self.lyrics_lane,
            lyrics_place: self.lyrics_place.into(),
            drum_muted: self.drum_muted.to_vec(),
            drum_solo: self.drum_solo.to_vec(),
        }
    }

    /// The switches as they are: what a view keeps of them.
    fn switches(&self) -> Switches {
        Switches {
            played: self.played.clone(),
            muted: self.muted.clone(),
            solo: self.solo.clone(),
            lane: self.lane.clone(),
            part_color: self.part_color.clone(),
            lanes: self.lanes,
            lyrics_lane: self.lyrics_lane,
            lyrics_place: self.lyrics_place,
            lane_names: self.current_lane_names(),
            lane_hidden: self.current_lane_hidden(),
            lane_types: self.current_lane_types(),
            lane_bass: self.current_lane_bass(),
            lane_instruments: self.current_lane_instruments(),
            drum_muted: self.drum_muted,
            drum_solo: self.drum_solo,
        }
    }

    /// The switches `view` gives this song, finding each part by what it is (see
    /// [`views::match_parts`]): a part of the song the view does not find is neither played,
    /// muted nor soloed, on the first lane, and the busiest is played when the view plays none.
    /// Also how many of the view's parts the song no longer has.
    fn switches_of(&self, view: &views::View) -> (Switches, usize) {
        let found = views::match_parts(&view.parts, &self.parts.parts);
        let count = self.parts.parts.len();
        let lanes = view.lanes.clamp(1, Screen::MAX_LANES);
        let defaults = self.default_part_colors();
        let mut switches = Switches {
            played: vec![false; count],
            muted: vec![false; count],
            solo: vec![false; count],
            lane: vec![0; count],
            part_color: vec![None; count],
            lanes,
            lyrics_lane: view.lyrics_lane.min(lanes - 1),
            lyrics_place: view.lyrics_place.into(),
            lane_names: (0..usize::from(lanes))
                .map(|r| view.lane_names.get(r).cloned().unwrap_or_default())
                .collect(),
            lane_hidden: (0..usize::from(lanes))
                .map(|r| view.lane_hidden.get(r).copied().unwrap_or(false))
                .collect(),
            lane_types: (0..usize::from(lanes))
                .map(|r| {
                    view.lane_types
                        .get(r)
                        .and_then(|name| LaneType::from_name(name))
                        .unwrap_or_default()
                })
                .collect(),
            lane_bass: (0..usize::from(lanes))
                .map(|r| {
                    view.lane_bass
                        .get(r)
                        .and_then(|name| LaneBass::from_name(name))
                        .unwrap_or_default()
                })
                .collect(),
            lane_instruments: (0..usize::from(lanes))
                .map(|r| {
                    view.lane_instruments
                        .get(r)
                        .and_then(|name| LaneInstrument::from_name(name))
                        .unwrap_or_default()
                })
                .collect(),
            drum_muted: [false; DrumTrack::ALL.len()],
            drum_solo: [false; DrumTrack::ALL.len()],
        };
        for (setting, part) in view.parts.iter().zip(&found) {
            if let Some(part) = *part {
                switches.played[part] = setting.played;
                switches.muted[part] = setting.muted;
                switches.solo[part] = setting.solo;
                switches.lane[part] = setting.lane.min(lanes - 1);
                switches.part_color[part] = setting
                    .color
                    .filter(|&rgb| defaults.get(part).copied() != Some(rgb));
            }
        }
        if !switches.played.contains(&true)
            && let Some(slot) = switches.played.get_mut(self.busiest)
        {
            *slot = true;
        }
        for (tracks, saved) in [
            (&mut switches.drum_muted, &view.drum_muted),
            (&mut switches.drum_solo, &view.drum_solo),
        ] {
            if saved.len() == tracks.len() {
                tracks.copy_from_slice(saved);
            }
        }
        (switches, found.iter().filter(|f| f.is_none()).count())
    }

    /// Sets the parts as `view` has them (see [`Loaded::switches_of`]), ending the Play all mode.
    /// Says how many of the view's parts the song no longer has. The grouping is the caller's.
    fn apply(&mut self, view: &views::View) -> usize {
        let (switches, missing) = self.switches_of(view);
        self.set_every(Every::Off);
        Switches {
            played: self.played,
            muted: self.muted,
            solo: self.solo,
            lane: self.lane,
            part_color: self.part_color,
            lanes: self.lanes,
            lyrics_lane: self.lyrics_lane,
            lyrics_place: self.lyrics_place,
            lane_names: self.lane_names,
            lane_hidden: self.lane_hidden,
            lane_types: self.lane_types,
            lane_bass: self.lane_bass,
            lane_instruments: self.lane_instruments,
            drum_muted: self.drum_muted,
            drum_solo: self.drum_solo,
        } = switches;
        missing
    }

    /// Whether the parts are still as `view` put them: the same grouping and the same switches.
    fn shows(&self, view: &views::View) -> bool {
        let by_channel = self.grouping().is_none_or(|g| g == Grouping::ByChannel);
        by_channel == view.by_channel && self.switches() == self.switches_of(view).0
    }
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

/// The switches of a song's parts that a view keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Switches {
    played: Vec<bool>,
    muted: Vec<bool>,
    solo: Vec<bool>,
    lane: Vec<u8>,
    part_color: Vec<Option<pm_display::color::Rgb>>,
    lanes: u8,
    lyrics_lane: u8,
    lyrics_place: LyricsPlace,
    /// One a lane.
    lane_names: Vec<String>,
    /// One a lane.
    lane_hidden: Vec<bool>,
    /// One a lane.
    lane_types: Vec<LaneType>,
    /// One a lane.
    lane_bass: Vec<LaneBass>,
    /// One a lane.
    lane_instruments: Vec<LaneInstrument>,
    drum_muted: [bool; DrumTrack::ALL.len()],
    drum_solo: [bool; DrumTrack::ALL.len()],
}

/// Sets `mutes` to the parts of `loaded` that are silent as switched, and the notes in no part.
fn set_mutes(mutes: &pm_audio::Mutes, loaded: &Loaded) {
    for part in 0..loaded.muted.len() {
        // Part numbers fit in a byte: `Parts` holds at most `MAX_PARTS`.
        mutes.set(part as u8, !loaded.audible(part));
    }
    mutes.set(NO_PART, !loaded.audible(usize::from(NO_PART)));
    for key in 0..128 {
        mutes.set_drum_key(key, !loaded.drum_audible(DrumTrack::of_key(key)));
    }
}

/// What Ctrl+Tab closed (a side panel and/or All parts) so the next Ctrl+Tab restores it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct ClearedStage {
    panel: Option<PanelId>,
    every: Every,
    every_colors: bool,
}

/// The outcome of Ctrl+Tab: clear what is open and save it, restore what the previous Ctrl+Tab
/// closed, or fall back to Tab (open the Parts panel) when nothing was saved.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum StageToggle {
    Clear,
    Restore(ClearedStage),
    OpenParts,
}

impl ClearedStage {
    /// Decides what Ctrl+Tab does given the current panel, All parts state, whether All parts
    /// changed the note colors, and what the previous Ctrl+Tab saved.
    fn step(
        saved: &mut Option<Self>,
        panel: Option<PanelId>,
        every: Every,
        every_colors: bool,
    ) -> StageToggle {
        if panel.is_some() || every != Every::Off {
            *saved = Some(Self {
                panel,
                every,
                every_colors,
            });
            StageToggle::Clear
        } else if let Some(prev) = saved.take() {
            StageToggle::Restore(prev)
        } else {
            StageToggle::OpenParts
        }
    }
}

struct App {
    audio: Option<AudioOutput>,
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
    /// Whether the panels are pinned beside the notes rather than over them; the Parts panel's
    /// pin sets it for all of them.
    panels_pinned: bool,
    /// Whether the Parts panel is slim (its header's width button): names, each with a button
    /// that opens its controls in place of the name. Kept while the panel is closed.
    parts_slim: bool,
    /// The parts whose controls the slim panel shows on a line under them.
    parts_opened: Vec<usize>,
    /// Whether the Lanes panel is slim (its header's width button): narrower width, with each
    /// unfolded part's controls opening on a line under its name. Kept while the panel is closed.
    lanes_slim: bool,
    /// The lanes whose parts list is unfolded in the Lanes panel, by lane index from 0.
    lanes_opened: Vec<u8>,
    /// The parts whose controls the slim Lanes panel shows on a line under them.
    lanes_parts_opened: Vec<usize>,
    /// The part whose lane picker is open in the Lanes panel, if any.
    lanes_part_picker: Option<usize>,
    /// Whether the Parts panel's grid picker is open under its chip. A click on a cell leaves it
    /// open, the chip and a click anywhere else close it, and it is never kept past the song or
    /// the panel.
    parts_grid_open: bool,
    /// Whose lane chip has the lane picker open under it: a click on a cell moves what the
    /// chip stands for to that lane and closes it, as does a click anywhere else. Never kept
    /// past the song or the panel.
    parts_lane_open: Option<LaneOf>,
    /// Which part's number has the color picker open under it: stays open while dragging or
    /// picking colors so changes show live, and closes on a click anywhere off it. Never kept
    /// past the song or the panel.
    parts_color_open: Option<ColorPickerState>,
    /// Whether the Parts panel shows each part's timeline in place of its roles (G), remembered.
    timelines: bool,
    /// When the screen is kept from sleeping (Settings, on a tablet or a phone), remembered.
    screen_on: ScreenOn,
    /// Whether the row of drum pads is shown across the foot of the screen whenever the song has
    /// drums; otherwise only the all-parts grid keeps a row, across its own foot.
    drums_always: bool,
    /// Problems with sound, shown on both screens until they are fixed.
    problems: Vec<String>,
    /// That the bundled bank plays because none is set: shown on the browser only, so the song's
    /// screen keeps its own hints.
    bank_notice: Vec<String>,
    /// Why the last song did not open; cleared when one does.
    song_problem: Option<String>,
    catalog: Catalog,
    /// What the thread checking the catalog's songs finds, song by song, until it is done.
    checks: Option<Receiver<(usize, pm_pkg::Checked)>>,
    /// Where the data folder's packages go, for the hint when there are none, and where a package
    /// opened from outside is copied to.
    packages_dir: Option<PathBuf>,
    /// Every folder the catalog is read from, to read again when a package is added.
    package_dirs: Vec<PathBuf>,
    /// What the last package opened from outside came to, shown on the browser.
    added: Option<String>,
    browser: Browser,
    /// Whether the browser is shown rather than the song.
    browsing: bool,
    text: Text,
    /// Points to pixels, and whether the screen is touched: the widgets' sizes.
    scale: pm_display::ui::Scale,
    /// The practice aids as set.
    practice: Practice,
    /// The lyrics' font, larger than [`App::text`].
    lyric_text: Text,
    /// Whether lyrics are drawn.
    lyrics_shown: bool,
    /// Whether the lyrics above the notes take two lines, one above the other (the View panel).
    lyrics_two_lines: bool,
    /// Whether the chords a song marks are drawn over its lyrics (the View panel).
    chords_shown: bool,
    /// Which chords the lanes show (the View panel).
    roll_chords: RollChords,
    /// Whether a line falls across the lanes at every beat (the View panel).
    beat_lines: bool,
    /// Whether notes are played as they cross a line above the keys (the View panel).
    hit_line: bool,
    /// Whether All parts is a grid of a box per kind of instrument (the View panel,
    /// Shift+A).
    every_grid: bool,
    /// Whether the grid's boxes fall as fast as the whole stage, each showing less ahead (the
    /// View panel).
    grid_speed: bool,
    /// Whether the combined timeline of the parts on the lanes is shown under the seek bar (the
    /// View panel).
    seek_timeline: bool,
    /// The shape the lanes stand in (the Parts panel): the lanes on each row, from the top.
    /// It is the app's rather than the song's, as the lanes a row were. Read through
    /// [`App::shape`], which keeps it holding the lanes the song has.
    lanes_grid: LaneGrid,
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
    /// Whether the note colors are softened, in every scheme (F3).
    soft_colors: bool,
    /// Whether the falling notes say how hard they are struck (the View panel).
    note_strength: bool,
    /// Whether a note goes dark once it starts sounding, so the notes still to play stand out
    /// (the View panel).
    dim_sounding: bool,
    /// Whether a lane of chords lights its keys in the notes' colors (the View panel).
    chord_note_colors: bool,
    /// Whether a fretted lane's neck letters its dots and rings with their notes (the View
    /// panel).
    neck_names: bool,
    /// Whether a lane of chords shows a slash chord's bass where the lane does not say (the
    /// View panel).
    chord_bass: bool,
    /// The scheme to go back to when the Play all mode ends, if a left-click on the Play all
    /// button began it and turned the colors to by part; `None` if it is off or a right-click
    /// began it.
    scheme_before_play_all: Option<Scheme>,
    /// When Reset (its button, or **R**) was asked for once, waiting [`RESET_CONFIRM_FOR`] for the
    /// second that confirms it.
    reset_asked: Option<Instant>,
    /// The switches as the person last set them in the app, which [`App::remember`] writes. Not
    /// this run's: a command line switch changes the run and not these.
    settings: Settings,
    /// A short notice and when it was given, shown for [`NOTICE_FOR`].
    notice: Option<(String, Instant)>,
    /// The part whose number was last clicked in the Parts panel and when: it is picked out on
    /// every lane for [`pm_display::view::SPOTLIGHT_FOR`], the other parts fading back.
    spotlight: Option<(usize, Instant)>,
    /// While the seek bar is dragged, the last position sought.
    dragging: Option<u64>,
    /// While the room between two rows of lanes is dragged, the row above it, from 0: the two
    /// rows share the height anew as it moves, remembered when it is let go.
    row_drag: Option<usize>,
    /// While the song list's scroll bar is dragged, how far below the thumb's top it was taken,
    /// in pixels.
    scroll_grab: Option<f32>,
    /// A finger down over something that scrolls, until it is lifted: see [`touch`].
    touch: Option<touch::Press>,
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
    /// `None` once it leaves the window.
    pointer: Option<(f32, f32)>,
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
    /// The page of the keys sheet shown, from 0, while it is open.
    keys_page: Option<usize>,
    /// The list of languages open to pick from (Ctrl+L), if it is: over either screen, and over
    /// any other list.
    language_list: Option<language::LanguageList>,
    /// The list of the songs' languages, opened from the song list's language chip, if it is.
    song_language_list: Option<song_language::SongLanguageList>,
    /// The folders list, while it is open: where a folder of loose MIDI and KAR files is chosen,
    /// and the folders read before are offered again.
    song_folder_list: Option<song_folder::SongFolderList>,
    /// Whether the system's folder dialog has been asked for and not yet shown.
    song_folder_wanted: bool,
    /// The folder dialog's answer, while it is open.
    song_folder_pick: Option<std::sync::mpsc::Receiver<Option<PathBuf>>>,
    /// The folder of loose MIDI and KAR files read into the catalog, when one is open: what
    /// `--song-folder` named, or the folder remembered, until another is opened or it is closed.
    song_folder: Option<PathBuf>,
    /// What the API asks of the main loop, while it serves.
    orders: Option<Receiver<machine::Order>>,
    /// The API serving, while it is on; dropping it stops listening.
    api: Option<pm_api::Server>,
    /// The port the API listens on when it is turned on.
    api_port: u16,
    /// Colombo downloading, while the bundled bank plays.
    fetch: Option<fetch::Downloader>,
    /// The window's size in pixels as last seen, to tell whether another lane has room.
    frame_size: (f32, f32),
    /// Where the song views are kept.
    views: views::Store,
    /// The views of the song open.
    song_views: views::SongViews,
    /// The view last put back on the song open, marked in the list.
    applied_view: Option<usize>,
    /// The Views list, or the question an import asks, while it is open.
    views_menu: Option<Menu>,
    /// The favorites folders' list, opened by a song's star, while it is open.
    favorites_menu: Option<favorites_menu::Menu>,
    /// A favorites file to ask for, which the main loop does with the system's dialog: `true` to
    /// export into, `false` to import from.
    favorites_file_wanted: Option<bool>,
    /// The favorites file dialog open, and whether it is for exporting.
    favorites_file_pick: Option<(bool, Receiver<Option<PathBuf>>)>,
    /// Whether the song list asked for a MIDI or KAR file, which the main loop asks the system's
    /// dialog for.
    song_file_wanted: bool,
    /// The song file dialog open.
    song_file_pick: Option<Receiver<Option<PathBuf>>>,
    /// Whether the song list asked to install packages, which the main loop asks the system's
    /// file dialog for.
    package_file_wanted: bool,
    /// Whether the package file dialog is open; its callback clears it, on whatever thread SDL
    /// answers on.
    package_file_open: Arc<std::sync::atomic::AtomicBool>,
    /// A file picked from the song list, with its scores, until it is opened or put away.
    preview: Option<pick::Preview>,
    /// The lane whose name is being typed, from 0, and the text so far: a click on its label
    /// or Alt+N. It takes every key until Enter keeps it or Esc drops it.
    lane_naming: Option<(u8, String)>,
    /// On a touch screen, whether the browser's search box was tapped, which shows the on-screen
    /// keyboard ([`ON_SCREEN_KEYBOARD`]).
    search_typing: bool,
    /// The Settings list (Ctrl+`,`), while it is open: under the language list it opens.
    /// How far the side panel's rows are scrolled down, in pixels.
    panel_scroll: f32,
    /// Whether the finger on the screen pressed on the side panel, so a drag scrolls it.
    drag_on_panel: bool,
    /// The sound bank playing, by name.
    bank_name: String,
    /// A folder to ask for, which the main loop does with the system's dialog.
    folder_wanted: Option<FolderFor>,
    /// The folder dialog open, and what its answer is for.
    folder_pick: Option<(FolderFor, Receiver<Option<PathBuf>>)>,
    /// Whether the recommended bank's download is offered in a notice, as on a device, which asks
    /// before downloading it.
    download_offered: bool,
    /// Whether a bank file is to be asked for, which the main loop does with the system's dialog.
    bank_wanted: bool,
    /// The bank file dialog open.
    bank_pick: Option<Receiver<Option<PathBuf>>>,
    /// A bank being read, which plays once read.
    bank_load: Option<bank::Loading>,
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

    /// Shows how Colombo's download is going, and changes to it once it has loaded.
    fn poll_fetch(&mut self) {
        let Some(downloader) = &self.fetch else {
            return;
        };
        if let Some(soundfont) = downloader.take() {
            self.fetch = None;
            if self.settings.soundfont.is_some() {
                // A bank file was chosen while it downloaded: that one stays, and Default plays
                // the one downloaded.
                return;
            }
            if let Some(audio) = &mut self.audio
                && let Err(e) = audio.set_soundfont(&soundfont)
            {
                tracing::error!("Colombo refused: {e}");
                self.bank_notice = vec![say_with(
                    "bank-download-refused",
                    &[
                        ("bank", fetch::COLOMBO.title.into()),
                        ("error", e.to_string().into()),
                    ],
                )];
                return;
            }
            // An output opened later builds its synthesizer from this one.
            self.soundfont = Some(soundfont);
            fetch::COLOMBO.title.clone_into(&mut self.bank_name);
            self.bank_notice.clear();
            self.notify(say_with(
                "bank-now-playing",
                &[("bank", fetch::COLOMBO.title.into())],
            ));
            return;
        }
        let status = downloader.status();
        let mut notice = vec![say_with(
            "bank-bundled-for-now",
            &[("bank", pm_bank::NAME.into())],
        )];
        notice.extend(status.line(&fetch::COLOMBO));
        if matches!(status, fetch::Fetching::Failed(_)) {
            notice.push(say_with(
                "bank-next-start",
                &[("bank", fetch::COLOMBO.title.into())],
            ));
            self.fetch = None;
        }
        self.bank_notice = notice;
    }

    /// Shows `loaded`, titled `title` by `artist`, and hands it to the audio thread, paused at the
    /// start.
    fn show(&mut self, loaded: Loaded, title: String, artist: Option<String>) {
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
        self.practice.for_new_song();
        self.screen = Screen::for_song(&loaded.song, &loaded.parts, 0).with_lyrics(
            self.lyrics_font(),
            self.chords_shown,
            self.lyrics_two_lines,
        );
        self.device.seek(0);
        if let Some(audio) = &mut self.audio {
            audio.shared().mutes.clear();
            audio.send(Command::Load(
                Arc::clone(&loaded.song),
                Arc::clone(&loaded.parts),
                self.song_number,
            ));
        }
        // The same song shown again, grouped the other way, keeps the view it was put back from.
        let same_song = self
            .loaded
            .as_ref()
            .is_some_and(|before| before.hash.is_some() && before.hash == loaded.hash);
        self.song_views = loaded
            .hash
            .as_deref()
            .map(|hash| self.views.load(hash))
            .unwrap_or_default();
        if !same_song {
            self.applied_view = None;
            // A new song opens with the Parts panel, whatever was open over the last one: its
            // parts are what is set up first.
            self.panel = Some(PanelId::Parts);
            self.panel_scroll = 0.0;
            self.cleared_stage = None;
        }
        self.views_menu = None;
        self.loaded = Some(loaded);
        // The song's own Lyrics line decides the row the screen keeps for its lyrics.
        self.refresh_lyrics();
        self.parts_opened.clear();
        self.lanes_opened.clear();
        self.lanes_parts_opened.clear();
        self.lanes_part_picker = None;
        self.parts_grid_open = false;
        self.parts_lane_open = None;
        self.parts_color_open = None;
        self.restore_scheme();
        self.every_colors();
        self.reset_asked = None;
        self.title = title;
        self.artist = artist;
        self.clock = Clock::default();
        self.song_problem = None;
        self.added = None;
        self.browsing = false;
    }

    /// Opens a file handed to the app from outside: a package is added to the catalog, anything
    /// else played as a loose song. See [`opened`].
    fn open(&mut self, path: &Path) {
        if opened::is_package(path) {
            self.add_package(path);
        } else {
            self.load(path);
        }
    }

    /// Adds the package at `path` (copying it into the packages folder unless the catalog reads it
    /// already), reads the catalog again and shows the browser.
    fn add_package(&mut self, path: &Path) {
        self.browsing = true;
        match opened::place_package(path, &self.package_dirs, self.packages_dir.as_deref()) {
            Ok((package, placed)) => {
                tracing::info!(package = %path.display(), ?placed, "package opened");
                self.catalog = Catalog::scan_with(&self.package_dirs, self.song_folder.as_deref());
                let language = self.browser.language.take();
                self.browser = Browser::new(
                    &self.catalog,
                    std::mem::take(&mut self.browser.recent),
                    std::mem::take(&mut self.browser.folders),
                );
                self.browser.set_language(
                    &self.catalog,
                    language.or_else(|| self.settings.song_language.clone()),
                );
                self.check_songs();
                let songs = package.manifest.songs.len();
                self.added = Some(say_with(
                    "songs-added",
                    &[
                        ("package", package.manifest.package.name.as_str().into()),
                        ("count", songs.into()),
                    ],
                ));
                self.song_problem = None;
            }
            Err(why) => {
                tracing::warn!(package = %path.display(), "{why}");
                self.added = None;
                self.song_problem = Some(why);
            }
        }
    }

    /// Opens a loose MIDI or KAR file.
    fn load(&mut self, path: &Path) {
        let name = path.file_name().map_or_else(
            || path.display().to_string(),
            |n| n.to_string_lossy().into(),
        );
        // A loose file has no title but its name, shown without its extension.
        let title = path
            .file_stem()
            .map_or_else(|| name.clone(), |n| n.to_string_lossy().into_owned());
        let read = std::fs::read(path)
            .map_err(pm_song::SongError::from)
            .and_then(|bytes| Song::from_bytes(&bytes).map(|song| (song, bytes)));
        match read {
            Ok((song, bytes)) => {
                let loaded = Loaded::suggested(song, bytes, title.clone());
                self.show(loaded, title, None);
            }
            Err(e) => {
                tracing::warn!(file = %path.display(), "cannot play: {e}");
                self.song_problem = Some(say_with(
                    "songs-cannot-play",
                    &[("name", name.into()), ("error", e.to_string().into())],
                ));
            }
        }
    }

    /// Opens the selected song of the browser.
    fn open_selected(&mut self) {
        let Some(index) = self.browser.selected_song() else {
            return;
        };
        let song = &self.catalog.songs[index];
        let package = &self.catalog.packages[song.package];
        let (title, artist, key) = (song.title.clone(), song.artist.clone(), song.key.clone());
        // A loose file from a folder has no curated parts: it opens with the parts the Package
        // Builder would suggest, as a file picked on its own does.
        let folder = package.folder;
        let loaded = package.read(song.number).and_then(|(midi, entry)| {
            if folder {
                let song =
                    Song::from_bytes(&midi).map_err(|source| pm_pkg::PackageError::Song {
                        number: entry.number,
                        source,
                    })?;
                return Ok(Loaded::suggested(song, midi, entry.title.clone()));
            }
            Loaded::curated(midi.into(), Arc::new(entry), Grouping::Curated)
        });
        match loaded {
            Ok(loaded) => {
                self.show(loaded, title, artist);
                self.song_key = Some(key);
                if self.browser.opened(&self.catalog, index) {
                    let recent = self.browser.recent.clone();
                    self.remember(|s| s.recent = recent);
                }
            }
            Err(e) => {
                tracing::warn!(package = %package.path.display(), song = song.number, "cannot play: {e}");
                self.song_problem = Some(say_with(
                    "songs-cannot-play",
                    &[
                        ("name", song.title.as_str().into()),
                        ("error", e.to_string().into()),
                    ],
                ));
            }
        }
    }

    /// Does what the API asked since the last frame; says whether a song was sent, so the window
    /// can come forward.
    fn take_orders(&mut self) -> bool {
        let mut shown = false;
        while let Some(order) = self.orders.as_ref().and_then(|o| o.try_recv().ok()) {
            match order {
                machine::Order::Play {
                    loaded,
                    midi,
                    entry,
                    title,
                } => {
                    tracing::info!(title, "playing a song sent to the API");
                    let loaded = Loaded::prepared(loaded, midi, entry, Grouping::Curated);
                    self.show(loaded, title, None);
                    self.send(Command::Play);
                    shown = true;
                }
            }
        }
        shown
    }

    /// A song's star, or Ctrl+D, for song `index` of the catalog: with the list filtered to a
    /// favorites folder, puts the song in it or takes it out; else opens the folders' list to
    /// choose, where folders are also made.
    fn toggle_favorite(&mut self, index: usize) {
        match self.browser.folder_shown() {
            Some(folder) => self.file_favorite(index, folder),
            None => self.open_favorites(index),
        }
    }

    /// Puts song `index` of the catalog in favorites folder `folder`, or takes it out; remembers
    /// it and says so.
    fn file_favorite(&mut self, index: usize, folder: usize) {
        let Some(now_in) = self.browser.toggle_favorite(&self.catalog, index, folder) else {
            return;
        };
        let name = self.browser.folders[folder].name.clone();
        self.remember_folders();
        let key = if now_in {
            "favorites-added"
        } else {
            "favorites-removed"
        };
        self.notify(say_with(key, &[("name", name.into())]));
    }

    /// Remembers the favorites folders as they are now.
    fn remember_folders(&mut self) {
        let folders = self.browser.folders.clone();
        self.remember(|s| s.favorite_folders = folders);
    }

    /// The title row's star: stars the song open, or takes its star away.
    fn toggle_song_favorite(&mut self) {
        let index = self
            .song_key
            .as_ref()
            .and_then(|key| self.catalog.songs.iter().position(|s| &s.key == key));
        if let Some(index) = index {
            self.toggle_favorite(index);
        }
    }

    /// Back to the browser, pausing the song.
    fn back_to_browser(&mut self) {
        self.send(Command::Pause);
        self.browsing = true;
    }

    /// Whether the player plays `part`: its notes are drawn. It still sounds unless muted.
    /// Playing a part brings it into focus.
    fn set_played(&mut self, part: usize, played: bool) -> bool {
        self.loaded
            .as_mut()
            .is_some_and(|loaded| loaded.set_played(part, played))
    }

    /// The part Enter acts on: the part in focus, which the cursor shows from the start.
    fn cursor_part(&self) -> Option<usize> {
        let loaded = self.loaded.as_ref()?;
        Some(loaded.focus()).filter(|&part| part < loaded.played.len())
    }

    fn toggle_played(&mut self, part: usize) {
        let played = self
            .loaded
            .as_ref()
            .and_then(|l| l.played.get(part).copied());
        if let Some(played) = played {
            self.set_played(part, !played);
        }
    }

    /// Starts or ends the Play all mode. A start with `part_colors` (a left-click) also colors the
    /// notes by part, until the mode ends; a right-click leaves the colors. Ending it puts back the
    /// colors a left-click changed, whatever was chosen meanwhile.
    fn set_every(&mut self, every: Every, part_colors: bool) {
        let Some(loaded) = &mut self.loaded else {
            return;
        };
        let was = loaded.play_all;
        loaded.set_every(every);
        if !loaded.play_all {
            self.restore_scheme();
        } else if part_colors && !was {
            self.scheme_before_play_all = Some(self.scheme);
            self.scheme = Scheme::Part;
        }
    }

    /// A click or a tap on Show every part in the title row: on beside the lanes, or off when it
    /// is on.
    fn every_click(&mut self) {
        let Some(now) = self.loaded.as_ref().map(Loaded::every) else {
            return;
        };
        let next = if now == Every::Off {
            Every::Beside
        } else {
            Every::Off
        };
        self.set_every(next, true);
    }

    /// A finger held down at `(x, y)`, in pixels, long enough to be a long press: on Show every
    /// part, on the slim panel's role button, and on a part's View or lane chip it is the
    /// right-click there, and on the Parts
    /// button in the top bar it clears or restores panels and All parts (same as Ctrl+Tab).
    /// Whether it acted, so lifting the finger clicks nothing.
    fn long_press(&mut self, (x, y): (f32, f32)) -> bool {
        if self.browsing || self.list_open() || self.loaded.is_none() {
            return false;
        }
        let frame = self.song_frame();
        // The panel takes the press where it lies, as a right-click there does, so a press on a
        // part's row never reaches the screen under it.
        if self.keys_page.is_none()
            && self.views_menu.is_none()
            && self.favorites_menu.is_none()
            && let Some(parts) = self.parts_panel(&frame)
            && parts.covers(x, y)
        {
            match parts.hit(x, y) {
                Some(PartsHit::Open(part)) => {
                    self.toggle_solo(part);
                    return true;
                }
                Some(PartsHit::Solo(part)) => {
                    self.toggle_solo_family(part);
                    return true;
                }
                Some(PartsHit::Number(part)) => {
                    self.close_grid();
                    self.parts_lane_open = None;
                    let color_was = self.parts_color_open.take().map(|s| s.part);
                    self.open_color_picker(part, color_was);
                    return true;
                }
                // A part's View or its lane chip: the part alone on a new lane, as a
                // right-click does.
                Some(hit @ (PartsHit::Role(_, Role::Shown) | PartsHit::Lane(_))) => {
                    self.parts_right_click(hit);
                    return true;
                }
                _ => return false,
            }
        }
        if self.keys_page.is_none()
            && self.views_menu.is_none()
            && self.favorites_menu.is_none()
            && let Some(lanes) = self.lanes_panel(&frame)
            && lanes.covers(x, y)
        {
            match lanes.hit(x, y) {
                Some(LanesHit::PartOpen(part)) => {
                    self.toggle_solo(part);
                    return true;
                }
                Some(LanesHit::PartSolo(part)) => {
                    self.toggle_solo_family(part);
                    return true;
                }
                _ => return false,
            }
        }
        if self.keys_page.is_none()
            && self.views_menu.is_none()
            && self.favorites_menu.is_none()
            && let Some(side) = self.side_panel(&frame)
            && side.covers(x, y)
        {
            return side.hit(x, y).is_some_and(|hit| self.side_right_click(hit));
        }
        match frame.hit(x, y) {
            Some(FrameHit::Every) => {
                self.every_right_click();
                true
            }
            Some(FrameHit::Panel(PanelId::Parts)) => {
                self.finish_lane_naming(true);
                self.clear_stage();
                true
            }
            _ => false,
        }
    }

    /// A right-click, or a long press on a touch screen, on Show every part: the every lane
    /// alone, or off when it is alone.
    fn every_right_click(&mut self) {
        let Some(now) = self.loaded.as_ref().map(Loaded::every) else {
            return;
        };
        let next = if now == Every::Alone {
            Every::Off
        } else {
            Every::Alone
        };
        self.set_every(next, true);
    }

    /// Puts back the colors a left-click on the Play all button changed, as its mode ends, and
    /// remembers them again, in case a choice made meanwhile was remembered.
    /// Colors the notes by part while every part falls, as a click that starts it does, the
    /// colors before kept for its end: a song opens, or its parts are reset, with every part
    /// falling.
    fn every_colors(&mut self) {
        if self.loaded.as_ref().is_some_and(|l| l.play_all) && self.scheme_before_play_all.is_none()
        {
            self.scheme_before_play_all = Some(self.scheme);
            self.scheme = Scheme::Part;
        }
    }

    fn restore_scheme(&mut self) {
        if let Some(scheme) = self.scheme_before_play_all.take() {
            self.scheme = scheme;
            self.remember(|s| s.display.set_scheme(scheme));
        }
    }

    /// Plays only the part in focus: `0`.
    fn play_focus_only(&mut self) {
        if let Some(loaded) = &mut self.loaded {
            loaded.play_only(loaded.focus());
        }
    }

    /// Mutes or unmutes `part`.
    fn set_muted(&mut self, part: usize, muted: bool) {
        let Some(slot) = self.loaded.as_mut().and_then(|l| l.muted.get_mut(part)) else {
            return;
        };
        *slot = muted;
        self.sync_mutes();
    }

    /// Solos or unsolos `part`.
    fn set_solo(&mut self, part: usize, solo: bool) {
        let Some(slot) = self.loaded.as_mut().and_then(|l| l.solo.get_mut(part)) else {
            return;
        };
        *slot = solo;
        self.sync_mutes();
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
        self.sync_mutes();
    }

    fn unsolo_all(&mut self) {
        if let Some(loaded) = &mut self.loaded {
            loaded.solo.fill(false);
        }
        self.sync_mutes();
    }

    /// Tells the audio thread which parts are silent: the muted ones, and while a part is soloed,
    /// every part not soloed and the notes in no part.
    fn sync_mutes(&self) {
        if let (Some(loaded), Some(audio)) = (&self.loaded, &self.audio) {
            set_mutes(&audio.shared().mutes, loaded);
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
                self.chord_note_colors,
                self.chord_bass,
            ),
            (0, 0),
            self.drums_always,
            (
                self.note_names,
                self.repeated_names,
                self.neck_names,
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

    /// Moves `part` to the next lane, or with `back` the one before.
    fn step_lane(&mut self, part: usize, back: bool) {
        if let Some(loaded) = &mut self.loaded {
            loaded.step_lane(part, back);
        }
    }

    /// Changes the lanes with `change`, which says why when it refuses. The window's width
    /// never refuses a lane: the keys narrow to share it.
    fn change_lanes(&mut self, change: impl FnOnce(&mut Loaded) -> Result<(), String>) {
        let Some(loaded) = &mut self.loaded else {
            return;
        };
        let before = loaded.lanes;
        if let Err(why) = change(loaded) {
            return self.notify(why);
        }
        let lanes = loaded.lanes;
        // A right-click on the Lyrics line's chip puts the lyrics on a lane of their own.
        self.refresh_lyrics();
        if lanes != before {
            self.set_lanes_grid(self.lanes_grid.holding(lanes));
            self.notify(say_with("lanes-count", &[("count", lanes.into())]));
        }
    }

    /// Moves every part one lane to the right, the last lane's parts to the first, so the
    /// lanes trade places: 1 to 2, 2 to 3, 3 to 1; with `back`, the other way. See
    /// [`Loaded::rotate_lanes`].
    fn rotate_lanes(&mut self, back: bool) {
        let Some(loaded) = &mut self.loaded else {
            return;
        };
        match loaded.rotate_lanes(back) {
            Ok(()) if back => self.notify(say("lanes-rotated-left")),
            Ok(()) => self.notify(say("lanes-rotated-right")),
            Err(why) => self.notify(why),
        }
    }

    /// Moves every part back to the first lane, keeping the lanes.
    fn one_lane(&mut self) {
        if let Some(loaded) = &mut self.loaded {
            loaded.lane.fill(0);
        }
        self.notify(say("lanes-all-first"));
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
        self.sync_part_colors();
        self.refresh_lyrics();
        self.restore_scheme();
        self.every_colors();
        self.sync_mutes();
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
        // What is shown is what is heard: behind the reports by the lag the audio measures, and
        // the person's note timing.
        let heard_lag = shared.heard_lag_us.load(Ordering::Relaxed) as i64;
        let behind = heard_lag + i64::from(self.note_timing_ms) * 1_000;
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
        self.audio = Some(audio);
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

    /// Whether the song's lyrics are drawn as things stand: the Lyrics line's place decides
    /// it, and under [`LyricsPlace::Default`] the View panel's switch (**L**) does.
    fn lyrics_on(&self) -> bool {
        let place = self
            .loaded
            .as_ref()
            .map_or(LyricsPlace::Default, |l| l.lyrics_place);
        match place {
            LyricsPlace::Lane => true,
            LyricsPlace::Default => self.lyrics_shown,
            LyricsPlace::Off => false,
        }
    }

    /// The Lyrics line's place chosen in the Parts panel. View again, while the lyrics are on
    /// their lane already, steps that lane, as a part's View steps its own.
    fn set_lyrics_place(&mut self, place: LyricsPlace) {
        let Some(loaded) = &mut self.loaded else {
            return;
        };
        if loaded.lyrics_place == place {
            if place == LyricsPlace::Lane {
                loaded.step_lyrics_lane();
            }
            return;
        }
        loaded.lyrics_place = place;
        self.refresh_lyrics();
    }

    /// The row the screen keeps for the lyrics, after what draws them changed.
    fn refresh_lyrics(&mut self) {
        let font = self.lyrics_on().then_some(&self.lyric_text);
        self.screen
            .set_lyrics(font, self.chords_shown, self.lyrics_two_lines);
    }

    /// The lyrics' font while they are shown, for the row the screen keeps for them.
    fn lyrics_font(&self) -> Option<&Text> {
        self.lyrics_on().then_some(&self.lyric_text)
    }

    /// How lyrics are drawn, if they are.
    fn lyrics_view(&self) -> Option<LyricsView<'_>> {
        self.lyrics_on().then_some(LyricsView {
            font: &self.lyric_text,
            chords: self.chords_shown,
            two_lines: self.lyrics_two_lines,
        })
    }

    /// Fits the screen's keyboard to the song as transposed now.
    fn refit_screen(&mut self) {
        if let Some(loaded) = &self.loaded {
            self.screen = Screen::for_song(&loaded.song, &loaded.parts, self.practice.transpose)
                .with_lyrics(self.lyrics_font(), self.chords_shown, self.lyrics_two_lines);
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
        if let Some(command) = changes.command {
            self.send(command);
        }
        for notice in changes.notices {
            self.notify(notice);
        }
    }

    /// Shows the packages folder in the system's file manager (F10, on either screen), made first
    /// if it is not there, as KaraokeMachine's F10 does. A failure is said where the person looks:
    /// the song list's line, or the song screen's notice.
    ///
    /// On the event loop rather than KaraokeMachine's thread: the opener (`start`, `open`,
    /// `xdg-open`) hands the folder over and returns at once, and audio plays on its own thread.
    fn open_packages_folder(&mut self) {
        let Some(dir) = self.packages_dir.clone() else {
            return self.say_failure(say("folder-none"));
        };
        let opened = std::fs::create_dir_all(&dir).and_then(|()| pm_osopen::open(&dir));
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

    /// Says `why` something asked for failed: on the song list's line, or as the song screen's
    /// notice.
    fn say_failure(&mut self, why: String) {
        if self.browsing {
            self.added = None;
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
        if let Some(list) = &self.language_list {
            return Some(list.view());
        }
        if let Some(menu) = &self.favorites_menu {
            return Some(menu.view(&self.browser.folders));
        }
        if let Some(list) = &self.song_language_list {
            return Some(list.view());
        }
        if let Some(list) = &self.song_folder_list {
            return Some(list.view());
        }
        if let Some(preview) = &self.preview {
            return Some(preview.view());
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
        let by = -steps;
        if let Some(list) = &mut self.language_list {
            list.move_by(by);
            return true;
        }
        if let Some(menu) = &mut self.favorites_menu {
            if menu.naming.is_none() {
                menu.move_by(by, self.browser.folders.len());
            }
            return true;
        }
        if let Some(list) = &mut self.song_language_list {
            list.move_by(by);
            return true;
        }
        if let Some(list) = &mut self.song_folder_list {
            list.move_by(by);
            return true;
        }
        if let Some(preview) = &mut self.preview {
            preview.move_by(by);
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

    /// Starts the API and says whether it listens.
    ///
    /// A port in use is another PianoMachine holding it: the app says so and works without the
    /// API, as it does when the API was never asked for.
    fn start_api(&mut self) -> bool {
        if self.api.is_some() {
            return true;
        }
        let (machine, orders) = machine::Machine::new();
        match pm_api::Server::start(self.api_port, Arc::new(machine)) {
            Ok(server) => {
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
        self.api = None;
        self.orders = None;
    }

    /// The Settings switch: starts or stops the API, and remembers how it was left.
    ///
    /// A port in use leaves the setting off, so the switch shows what is true rather than what was
    /// asked for; `start_api` has already said why.
    fn toggle_api(&mut self) {
        let was_on = self.api.is_some();
        let on = if was_on {
            self.stop_api();
            false
        } else {
            self.start_api()
        };
        self.remember(|s| s.api.on = on);
        if on {
            self.notify(say_with("notice-api-on", &[("port", self.api_port.into())]));
        } else if was_on {
            self.notify(say("notice-api-off"));
        }
    }

    /// A left click while the language list is open, at `(x, y)` in a frame `size`: a line
    /// chooses, outside closes it. Returns whether the list was open to take it.
    fn language_click(&mut self, size: (f32, f32), x: f32, y: f32) -> bool {
        let Some(list) = &self.language_list else {
            return false;
        };
        let view = list.view();
        let hit = if self.browsing {
            pm_display::browser_choice_hit(&self.text, (size, self.scale), &view, x, y)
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
        messages.extend(self.bank_notice.iter().cloned());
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
        // The cursor's lane is framed while the Parts panel shows the cursor.
        let on_lyrics = self.loaded.as_ref().is_some_and(|l| l.lyrics_cursor);
        let parts_cursor = self
            .loaded
            .as_ref()
            .filter(|_| self.panel == Some(PanelId::Parts) && !on_lyrics)
            .map(Loaded::focus);
        Overlay {
            help: self.keys_page.map(keys_sheet),
            parts,
            parts_cursor,
            lyrics_cursor: on_lyrics && self.panel == Some(PanelId::Parts),
            choices: self.choices(),
            locale: words::locale(),
            lane_names: self.lane_names_shown(),
            lane_naming: self.lane_naming.as_ref().map(|(lane, _)| *lane),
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
        if let Some(offer) = self.download_offer() {
            notices.push((
                Notice {
                    text: offer,
                    actions: vec![say("notice-download"), say("notice-not-now")],
                    problem: false,
                },
                vec![NoticeAction::Download, NoticeAction::NotNow],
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
    fn song_frame(&self) -> SongFrame {
        let (tags, connected) = self.midi_tags();
        let notices: Vec<Notice> = self.notices().into_iter().map(|(n, _)| n).collect();
        let (now_us, playing) = self.shown_position;
        let seek_timeline = self
            .seek_timeline
            .then(|| {
                let bins = SongFrame::seek_timeline_bins(self.frame_size.0, self.scale);
                self.loaded
                    .as_ref()
                    .map(|l| self.screen.combined_timeline(&l.song, &l.played, bins))
            })
            .flatten();
        let view = FrameView {
            title: &self.title,
            artist: self.artist.as_deref(),
            favorite: self
                .song_key
                .as_ref()
                .map(|key| self.browser.is_favorite(key)),
            midi: &tags,
            midi_connected: connected,
            panel: self.panel,
            every: self.loaded.as_ref().map_or(Every::Off, Loaded::every),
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
            side: self.side_width(),
            battery: self.battery.0,
            seek_timeline: seek_timeline.as_deref(),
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
            FrameHit::Every => self.every_click(),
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
                        NoticeAction::Download => self.start_download(),
                        NoticeAction::NotNow => self.decline_download(),
                    }
                }
            }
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
        let open = self.panel == Some(id);
        self.panel = if open { None } else { Some(id) };
        self.panel_scroll = 0.0;
        self.lanes_part_picker = None;
        if self.panel == Some(PanelId::Parts)
            && let Some(part) = self.loaded.as_ref().map(Loaded::focus)
        {
            self.show_part(part);
        }
    }

    /// Ctrl+Tab: clears everything except the lanes (any open side panel and All parts), saving
    /// what was closed so the next Ctrl+Tab restores it. When nothing is open, restores what the
    /// previous Ctrl+Tab closed; if none, opens the Parts panel, as Tab does.
    fn clear_stage(&mut self) {
        let every = self.loaded.as_ref().map_or(Every::Off, Loaded::every);
        let every_colors = self.scheme_before_play_all.is_some();
        match ClearedStage::step(&mut self.cleared_stage, self.panel, every, every_colors) {
            StageToggle::Clear => {
                self.panel = None;
                self.panel_scroll = 0.0;
                self.close_grid();
                self.parts_lane_open = None;
                self.parts_color_open = None;
                self.lanes_part_picker = None;
                if every != Every::Off {
                    self.set_every(Every::Off, false);
                }
            }
            StageToggle::Restore(prev) => {
                if let Some(id) = prev.panel {
                    self.toggle_panel(id);
                }
                if prev.every != Every::Off {
                    self.set_every(prev.every, prev.every_colors);
                }
            }
            StageToggle::OpenParts => self.toggle_panel(PanelId::Parts),
        }
    }

    /// The panel open at the side: its width in a window as last seen, and whether it lies over
    /// the notes.
    fn side_width(&self) -> Option<(f32, bool)> {
        if self.side_open() {
            return Some((
                SidePanelLayout::width(self.scale, self.frame_size.0),
                self.parts_over(),
            ));
        }
        if self.panel == Some(PanelId::Lanes) && self.loaded.is_some() {
            return Some((
                LanesLayout::width(self.scale, self.lanes_slim, self.frame_size.0),
                self.parts_over(),
            ));
        }
        if self.panel != Some(PanelId::Parts) || self.loaded.is_none() {
            return None;
        }
        let lines = self.parts_lines();
        let body_h =
            self.frame_size.1 - SongFrame::title_h(self.scale) - SongFrame::bar_h(self.scale);
        let width = PartsLayout::width_for(
            self.scale,
            (self.frame_size.0, body_h),
            &self.parts_view(&lines),
        );
        Some((width, self.parts_over()))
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
            .map_or_else(Controls::default, |loaded| {
                controls(
                    &self.practice,
                    (
                        self.lyrics_shown,
                        self.note_names,
                        self.repeated_names,
                        self.neck_names,
                        self.auto_fit,
                    ),
                    (self.chords_shown, self.roll_chords, self.beat_lines),
                    self.drums_always,
                    (
                        self.scheme,
                        self.soft_colors,
                        self.note_strength,
                        self.dim_sounding,
                        self.chord_note_colors,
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
            click_volume: self.practice.click_volume,
            lyrics_two_lines: self.lyrics_two_lines,
            last_chord: self.last_chord,
            hit_line: self.hit_line,
            every_grid: self.every_grid,
            grid_speed: self.grid_speed,
            seek_timeline: self.seek_timeline,
            played_chord: self.played_chord_setting(),
            input_keyboard: self.input_keyboard_setting(),
            screen_on: SCREEN_ON_CHOICE.then_some(self.screen_on),
            bank: self.bank_name.clone(),
            note_timing_ms: self.note_timing_ms,
            bank_status: self
                .fetch
                .as_ref()
                .and_then(|d| d.status().line(&fetch::COLOMBO)),
            bank_choices: self.bank_choices(),
            midi,
            language: words::locale().endonym().to_owned(),
            translate_instruments: self.settings.display.translate_instruments,
            views_folder: self.views_folder().map(|f| views::short_path(&f)),
            views_folder_choice: VIEWS_FOLDER_CHOICE,
            api: API_CHOICE.then(|| self.api.is_some()),
            folded: self.settings.display.folded_sections(),
        }
    }

    /// The side panel open, laid out in `frame`; `None` with none open.
    fn side_panel(&self, frame: &SongFrame) -> Option<SidePanelLayout> {
        let id = self.panel.filter(|_| self.side_open())?;
        Some(SidePanelLayout::new(
            &self.text,
            (self.scale, words::locale()),
            frame.body,
            (id, self.parts_over()),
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
        lines
    }

    /// The Parts panel's view of `lines`.
    fn parts_view<'a>(&'a self, lines: &'a [PartLine]) -> PartsView<'a> {
        let loaded = self.loaded.as_ref();
        PartsView {
            parts: lines,
            lyrics: loaded
                .filter(|l| !l.song.lyrics.is_empty())
                .map(|l| LyricsLine {
                    place: l.lyrics_place,
                    shown: self.lyrics_on(),
                    lane: l.lyrics_lane,
                    // A part played on their lane keeps it: the lyrics go back to the row
                    // above the notes, and the chip is struck.
                    off_lane: Screen::lyrics_off_lane(lines, l.lyrics_lane),
                    cursor: l.lyrics_cursor,
                    sounding: Some(l.singing(self.shown_position.0)),
                }),
            cursor: loaded.filter(|l| !l.lyrics_cursor).map(Loaded::focus),
            reset_armed: self.reset_armed(),
            by_channel: loaded
                .and_then(Loaded::grouping)
                .map(|g| g == Grouping::ByChannel),
            lanes: loaded.map_or(1, |l| l.lanes),
            grid: self.shape(),
            grid_open: self.parts_grid_open,
            lane_open: self.parts_lane_open,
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
            opened: &self.parts_opened,
        }
    }

    /// Whether the panel open lies over the notes rather than beside them.
    fn parts_over(&self) -> bool {
        !self.panels_pinned
    }

    /// The Parts panel laid out in `frame`, when it is open.
    fn parts_panel(&self, frame: &SongFrame) -> Option<PartsLayout> {
        if self.panel != Some(PanelId::Parts) || self.loaded.is_none() {
            return None;
        }
        let lines = self.parts_lines();
        Some(PartsLayout::new(
            &self.text,
            (self.scale, words::locale()),
            frame.body,
            &self.parts_view(&lines),
            self.parts_over(),
            self.panel_scroll,
        ))
    }

    /// A click on the Parts panel's `hit`, at window pixels `(wx, wy)` inside `parts`.
    fn parts_click(&mut self, hit: PartsHit, parts: &PartsLayout, (wx, wy): (f32, f32)) {
        // A cell leaves the grid picker open, so a shape takes as many clicks as it needs; every
        // other click closes it, the chip itself included, as does a click anywhere off it.
        if !matches!(
            hit,
            PartsHit::Grid { .. }
                | PartsHit::GridOpen
                | PartsHit::RowHeight { .. }
                | PartsHit::RowsEven
                | PartsHit::EqualBoxes
        ) {
            self.close_grid();
        }
        // The lane picker asks one question and takes one answer, so every click closes it,
        // its own cells included.
        let lane_was = self.parts_lane_open.take();
        // The color picker stays open while dragging the field/hue bar or clicking presets/Default
        // so the player sees the color change live; any other click closes it.
        if !matches!(
            hit,
            PartsHit::ColorField(_) | PartsHit::ColorHue(_) | PartsHit::ColorPick { .. }
        ) {
            self.parts_color_open = None;
        }
        match hit {
            PartsHit::GridOpen => {
                if self.parts_grid_open {
                    self.close_grid();
                } else {
                    self.parts_grid_open = true;
                }
            }
            PartsHit::GridClose => {}
            PartsHit::Close => self.panel = None,
            PartsHit::Pin => {
                self.panels_pinned = !self.panels_pinned;
                let pinned = self.panels_pinned;
                self.remember(|s| s.display.panels_pinned = pinned);
            }
            PartsHit::Timelines => self.toggle_timelines(),
            PartsHit::Slim => {
                self.parts_slim = !self.parts_slim;
                let slim = self.parts_slim;
                self.remember(|s| s.display.parts_slim = slim);
            }
            // A part's Play or Shown button clicked while it already has that role steps its
            // lane, as Alt with its number does: the quick way one lane on, where its chip
            // opens the picker and names the lane to go to.
            PartsHit::Role(part, role @ (Role::Play | Role::Shown))
                if self
                    .loaded
                    .as_ref()
                    .is_some_and(|l| l.role(part) == Some(role)) =>
            {
                self.step_lane(part, false);
            }
            PartsHit::Role(part, role) => self.set_role(part, role),
            PartsHit::Lyrics(place) => self.set_lyrics_place(place),
            PartsHit::SelectLyrics => {
                if let Some(loaded) = &mut self.loaded {
                    loaded.pick_lyrics();
                }
            }
            PartsHit::LyricsLane => self.open_lane_picker(LaneOf::Lyrics, lane_was),
            PartsHit::Solo(part) => self.toggle_solo(part),
            PartsHit::Open(part) => {
                if let Some(at) = self.parts_opened.iter().position(|&p| p == part) {
                    self.parts_opened.remove(at);
                } else {
                    self.parts_opened.push(part);
                }
            }
            PartsHit::OpenEvery => {
                let count = self.loaded.as_ref().map_or(0, |l| l.parts.parts.len());
                let every = (0..count).all(|p| self.parts_opened.contains(&p));
                self.parts_opened = if every {
                    Vec::new()
                } else {
                    (0..count).collect()
                };
            }
            PartsHit::Lane(part) => self.open_lane_picker(LaneOf::Part(part), lane_was),
            PartsHit::LanePick { of, lane } => self.put_on_lane(of, lane),
            PartsHit::LaneClose => {}
            PartsHit::Number(part) => {
                self.spotlight = Some((part, Instant::now()));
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
            PartsHit::ColorClose => {}
            PartsHit::Select(part) => {
                if let Some(loaded) = &mut self.loaded {
                    loaded.pick(part);
                }
            }
            PartsHit::ByChannel => self.toggle_grouping(),
            PartsHit::Reset => self.reset_parts(),
            PartsHit::Rotate => self.control(ControlHit::RotateLanes),
            PartsHit::Grid { row, col } => self.grid_cell(row, col, false),
            PartsHit::RowHeight { row, taller } => {
                let step = i16::from(SHARE_STEP);
                let delta = if taller { step } else { -step };
                let grid = self
                    .shape()
                    .step_share(usize::from(row.saturating_sub(1)), delta);
                self.set_lanes_grid(grid);
            }
            PartsHit::RowsEven => self.set_lanes_grid(self.shape().with_shares(&[])),
            PartsHit::EqualBoxes => {
                let shape = self.shape();
                self.set_lanes_grid(shape.with_equal(!shape.equal()));
            }
        }
    }

    /// Gives `part` `role`: whether it is played and whether it is muted. The last part played can
    /// be taken off the screen too: the screen then shows no notes.
    fn set_role(&mut self, part: usize, role: Role) {
        let (played, muted) = role.switches();
        self.set_played(part, played);
        self.set_muted(part, muted);
        if let Some(loaded) = &mut self.loaded {
            loaded.pick(part);
        }
    }

    /// A right-click on the Parts panel's `hit`: on a cell of the grid picker, lays the lanes
    /// out in that shape even where parts stand past it, which a left-click refuses; on a part's
    /// lane chip or View button, puts it alone on a new lane (or on the last if no part is
    /// played there) and plays it; on a part's Play button, gives the part that role and takes
    /// every other part on its lane off the screen, keeping whether each is heard; on a part's
    /// Solo button, solos or unsolos every part in the same instrument family; on the slim
    /// panel's role button, which a left-click opens the part's line with, turns the part's Solo
    /// on or off. Any other button does nothing.
    fn parts_right_click(&mut self, hit: PartsHit) {
        // A cell is an edit like any other, and leaves the picker open.
        if !matches!(hit, PartsHit::Grid { .. }) {
            self.close_grid();
        }
        self.parts_lane_open = None;
        let color_was = self.parts_color_open.take().map(|s| s.part);
        if self.loaded.is_none() {
            return;
        }
        let part = match hit {
            PartsHit::Grid { row, col } => return self.grid_cell(row, col, true),
            PartsHit::Lane(part) | PartsHit::Role(part, Role::Shown) => {
                return self.change_lanes(|loaded| loaded.new_lane(part));
            }
            PartsHit::LyricsLane => {
                return self.change_lanes(Loaded::lyrics_new_lane);
            }
            PartsHit::Number(part) => return self.open_color_picker(part, color_was),
            // The one button a row of the slim panel ends in: Solo is otherwise two clicks away,
            // behind the line the button opens.
            PartsHit::Open(part) => return self.toggle_solo(part),
            PartsHit::Solo(part) => return self.toggle_solo_family(part),
            PartsHit::Role(part, Role::Play) => part,
            _ => return,
        };
        let (_, muted) = Role::Play.switches();
        if let Some(loaded) = &mut self.loaded {
            loaded.play_alone_in_lane(part);
        }
        self.set_muted(part, muted);
    }

    /// The Lanes panel laid out in `frame`, when it is open.
    fn lanes_panel(&self, frame: &SongFrame) -> Option<LanesLayout> {
        if self.panel != Some(PanelId::Lanes) {
            return None;
        }
        let loaded = self.loaded.as_ref()?;
        let lines = self.parts_lines();
        let names = self.lane_names_shown();
        let lanes: Vec<LaneLine> = (0..loaded.lanes)
            .map(|col| LaneLine {
                name: names.get(usize::from(col)).cloned().unwrap_or_default(),
                naming: self.lane_naming.as_ref().is_some_and(|(c, _)| *c == col),
                hidden: loaded.lane_is_hidden(col),
                muted: loaded.lane_muted(col),
                solo: loaded.lane_solo(col),
                kind: loaded.lane_type(col),
                bass: loaded.lane_bass(col),
                instrument: loaded.lane_instrument(col),
                parts: loaded.lane_parts(col),
            })
            .collect();
        let view = LanesView {
            lanes: &lanes,
            parts: &lines,
            cursor: loaded.cursor,
            grid: self.shape(),
            opened: &self.lanes_opened,
            slim: self.lanes_slim,
            parts_opened: &self.lanes_parts_opened,
            lane_open: self.lanes_part_picker,
            has_chart: loaded.has_chart(),
        };
        Some(LanesLayout::new(
            &self.text,
            (self.scale, words::locale()),
            frame.body,
            &view,
            self.parts_over(),
            self.panel_scroll,
        ))
    }

    /// A click on the Lanes panel's `hit`.
    fn lanes_click(&mut self, hit: LanesHit) {
        let picker_was = self.lanes_part_picker.take();
        match hit {
            LanesHit::Close => self.panel = None,
            LanesHit::Views => self.open_views(),
            LanesHit::Pin => {
                self.panels_pinned = !self.panels_pinned;
                let pinned = self.panels_pinned;
                self.remember(|s| s.display.panels_pinned = pinned);
            }
            LanesHit::Slim => {
                self.lanes_slim = !self.lanes_slim;
                let slim = self.lanes_slim;
                self.remember(|s| s.display.lanes_slim = slim);
            }
            LanesHit::OpenEvery => {
                let count = self.loaded.as_ref().map_or(0, |l| l.lanes);
                let every = (0..count).all(|c| self.lanes_opened.contains(&c));
                self.lanes_opened = if every {
                    Vec::new()
                } else {
                    (0..count).collect()
                };
            }
            LanesHit::ToggleOpen(col) => {
                if let Some(at) = self.lanes_opened.iter().position(|&c| c == col) {
                    self.lanes_opened.remove(at);
                } else {
                    self.lanes_opened.push(col);
                }
            }
            LanesHit::ToggleHidden(col) => {
                if let Some(loaded) = &mut self.loaded {
                    loaded.toggle_lane_hidden(col);
                }
            }
            LanesHit::Mute(col) => {
                if let Some(loaded) = &mut self.loaded {
                    loaded.toggle_lane_mute(col);
                    self.sync_mutes();
                }
            }
            LanesHit::Solo(col) => {
                if let Some(loaded) = &mut self.loaded {
                    loaded.toggle_lane_solo(col);
                    self.sync_mutes();
                }
            }
            LanesHit::Rename(col) => self.start_lane_naming(col),
            LanesHit::Type(col, kind) => {
                if let Some(loaded) = &mut self.loaded {
                    loaded.set_lane_type(col, kind);
                }
            }
            LanesHit::Bass(col, bass) => {
                if let Some(loaded) = &mut self.loaded {
                    loaded.set_lane_bass(col, bass);
                }
            }
            LanesHit::Instrument(col, instrument) => {
                if let Some(loaded) = &mut self.loaded {
                    loaded.set_lane_instrument(col, instrument);
                }
            }
            LanesHit::PartRole(part, role @ (Role::Play | Role::Shown))
                if self
                    .loaded
                    .as_ref()
                    .is_some_and(|l| l.role(part) == Some(role)) =>
            {
                self.step_lane(part, false);
            }
            LanesHit::PartRole(part, role) => self.set_role(part, role),
            LanesHit::PartOpen(part) => {
                if let Some(at) = self.lanes_parts_opened.iter().position(|&p| p == part) {
                    self.lanes_parts_opened.remove(at);
                } else {
                    self.lanes_parts_opened.push(part);
                }
            }
            LanesHit::PartSolo(part) => self.toggle_solo(part),
            LanesHit::PartLane(part) => {
                if picker_was != Some(part) {
                    self.lanes_part_picker = Some(part);
                }
            }
            LanesHit::PartLanePick { part, lane } => {
                self.put_on_lane(LaneOf::Part(part), lane);
            }
            LanesHit::PartLaneClose => {}
            LanesHit::PartNumber(part) => {
                self.spotlight = Some((part, Instant::now()));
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

    /// A right-click on the Lanes panel's `hit`, mirroring the Parts panel's right-click
    /// shortcuts for part rows.
    fn lanes_right_click(&mut self, hit: LanesHit) {
        self.lanes_part_picker = None;
        if self.loaded.is_none() {
            return;
        }
        match hit {
            LanesHit::PartLane(part) | LanesHit::PartRole(part, Role::Shown) => {
                self.change_lanes(|loaded| loaded.new_lane(part));
            }
            LanesHit::PartSolo(part) => self.toggle_solo_family(part),
            LanesHit::PartOpen(part) => self.toggle_solo(part),
            LanesHit::PartRole(part, Role::Play) => {
                let (_, muted) = Role::Play.switches();
                if let Some(loaded) = &mut self.loaded {
                    loaded.play_alone_in_lane(part);
                }
                self.set_muted(part, muted);
            }
            _ => {}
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
            SideHit::LyricsTwoLines => self.toggle_lyrics_two_lines(),
            SideHit::LastChord => self.toggle_last_chord(),
            SideHit::HitLine => self.toggle_hit_line(),
            SideHit::EveryGrid => self.toggle_every_grid(),
            SideHit::GridSpeed => self.toggle_grid_speed(),
            SideHit::SeekTimeline => self.toggle_seek_timeline(),
            SideHit::PlayedChord => self.toggle_played_chord(),
            SideHit::InputKeyboard => self.toggle_input_keyboard(),
            SideHit::InputSize(larger) => self.step_input_size(larger),
            SideHit::ChordSplit(up) => self.step_chord_split(up),
            SideHit::NoteTiming(later) => self.step_note_timing(later),
            SideHit::ScreenOn(choice) => self.choose_screen_on(choice),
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
            | SideHit::Thru
            | SideHit::Thin
            | SideHit::MidiLevel(_) => {}
            SideHit::Language => {
                self.language_list =
                    Some(language::LanguageList::new(self.settings.locale.as_deref()));
            }
            SideHit::InstrumentNames(translated) => {
                if translated != self.settings.display.translate_instruments {
                    self.toggle_instrument_names();
                }
            }
            SideHit::ViewsFolder => self.want_folder(FolderFor::Choose),
            SideHit::Api => self.toggle_api(),
            SideHit::Bluetooth => ioscfg::show_bluetooth_pairing(),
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
    fn draw_song(&mut self, canvas: &mut WindowCanvas, now_us: u64) -> Result<(), sdl3::Error> {
        let overlay = self.overlay();
        let frame = self.song_frame();
        let held = self.held();
        self.name_played_chord(held.0);
        let (r, g, b) = pm_display::ui::theme::STAGE;
        canvas.set_draw_color(sdl3::pixels::Color::RGB(r, g, b));
        canvas.clear();
        let spotlight = self.spotlight.and_then(|(part, since)| {
            pm_display::view::spotlight_strength(since.elapsed()).map(|strength| (part, strength))
        });
        if spotlight.is_none() {
            self.spotlight = None;
        }
        let shown = self.loaded.as_ref().map(|l| Shown {
            spotlight,
            roll_chords: self.roll_chords,
            beat_lines: self.beat_lines,
            hit_line: self.hit_line,
            every_grid: self.every_grid,
            grid_speed: self.grid_speed,
            grid: self.shape(),
            last_chord: self.last_chord,
            played_chords: self.played_chord.then_some(PlayedChords {
                left: self.played_chord_names.0.as_deref(),
                right: self.played_chord_names.1.as_deref(),
            }),
            input_keys: self.input_range(),
            ..l.shown(
                &self.practice,
                self.lyrics_view(),
                (
                    self.scheme,
                    self.soft_colors,
                    self.note_strength,
                    self.dim_sounding,
                    self.chord_note_colors,
                    self.chord_bass,
                ),
                held,
                self.drums_always,
                (
                    self.note_names,
                    self.repeated_names,
                    self.neck_names,
                    self.auto_fit,
                ),
            )
        });
        self.screen
            .draw(canvas, &self.text, shown, now_us, &overlay, frame.stage)?;
        frame.draw(canvas, &self.text, self.pointer)?;
        frame.draw_notices(canvas, &self.text, self.pointer)?;
        if let Some(side) = self.side_panel(&frame) {
            side.draw(canvas, &self.text, self.pointer)?;
        }
        if let Some(parts) = self.parts_panel(&frame) {
            parts.draw(canvas, &self.text, self.pointer)?;
        }
        if let Some(lanes) = self.lanes_panel(&frame) {
            lanes.draw(canvas, &self.text, self.pointer)?;
        }
        self.screen
            .draw_over(canvas, &self.text, &overlay, frame.stage)
    }

    /// The lanes' names as the screen draws them: the one being typed as typed so far.
    fn lane_names_shown(&self) -> Vec<String> {
        let mut names = self
            .loaded
            .as_ref()
            .map_or_else(Vec::new, Loaded::current_lane_names);
        if let Some((lane, typed)) = &self.lane_naming
            && let Some(name) = names.get_mut(usize::from(*lane))
        {
            name.clone_from(typed);
        }
        names
    }

    /// Starts typing the name of lane `lane`, from 0, from the name it has.
    fn start_lane_naming(&mut self, lane: u8) {
        let Some(loaded) = &self.loaded else {
            return;
        };
        if lane >= loaded.lanes {
            return;
        }
        self.lane_naming = Some((lane, loaded.lane_name(lane).to_owned()));
        self.notify(say_hint_with(
            "lanes-naming",
            "lanes-naming-touch",
            &[("lane", (u32::from(lane) + 1).into())],
        ));
    }

    /// Ends typing a lane's name: with `keep`, the text typed is its name, and empty takes its
    /// name away.
    fn finish_lane_naming(&mut self, keep: bool) {
        let Some((lane, typed)) = self.lane_naming.take() else {
            return;
        };
        if keep && let Some(loaded) = &mut self.loaded {
            loaded.name_lane(lane, &typed);
        }
    }

    /// A key pressed while a lane's name is typed: it takes every key.
    fn lane_naming_key(&mut self, key: Keycode) {
        match key {
            Keycode::Return | Keycode::KpEnter => self.finish_lane_naming(true),
            Keycode::Escape => self.finish_lane_naming(false),
            Keycode::Backspace => {
                if let Some((_, typed)) = &mut self.lane_naming {
                    typed.pop();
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

    /// Moves the cursor by `delta` parts, from the part in focus, opening the Parts panel and
    /// scrolling it to keep the cursor in view.
    fn move_part_cursor(&mut self, delta: isize) {
        let Some(loaded) = &mut self.loaded else {
            return;
        };
        let count = loaded.played.len();
        let Some(last) = count.checked_sub(1) else {
            return;
        };
        // The cursor starts from the part in focus, which it shows from the start.
        let cursor = loaded.focus().saturating_add_signed(delta).min(last);
        self.show_part(cursor);
    }

    /// Puts the cursor on `part`, opening the Parts panel and scrolling it to keep the part in
    /// view: Page Up and Page Down, and a part picked on the stage ([`Self::pick_from_stage`]).
    fn show_part(&mut self, cursor: usize) {
        let Some(loaded) = &mut self.loaded else {
            return;
        };
        if cursor >= loaded.played.len() {
            return;
        }
        loaded.cursor = Some(cursor);
        loaded.lyrics_cursor = false;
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
    /// label, or a click in its lane): with the Lanes panel open the part is selected there, its
    /// lane unfolded to show it, and the panel stays; otherwise the Parts panel opens on it. The
    /// cursor is the one both panels share, so Parts shows it when the person switches to it.
    fn pick_from_stage(&mut self, part: usize) {
        if self.panel != Some(PanelId::Lanes) {
            self.show_part(part);
            return;
        }
        let Some(loaded) = &mut self.loaded else {
            return;
        };
        if part >= loaded.played.len() {
            return;
        }
        loaded.pick(part);
        let lane = loaded.own_lane(part);
        if !self.lanes_opened.contains(&lane) {
            self.lanes_opened.push(lane);
        }
    }

    /// Whether typed text is wanted now. Always on a desktop, where typing searches the browser
    /// at once. On a tablet, turning text input on shows the on-screen keyboard over half the
    /// screen, so only while the search box has been tapped or a name is being typed.
    fn wants_text(&self) -> bool {
        !ON_SCREEN_KEYBOARD
            || self.lane_naming.is_some()
            || self.views_menu.as_ref().is_some_and(Menu::renaming)
            || self.naming_folder()
            || (self.browsing
                && self.search_typing
                && self.language_list.is_none()
                && self.song_language_list.is_none()
                && self.song_folder_list.is_none()
                && self.preview.is_none())
    }

    /// The song list's layout in a frame of `canvas`.
    fn browser_layout(&self, canvas: &WindowCanvas) -> BrowserLayout {
        let (w, h) = canvas.output_size().unwrap_or((1280, 720));
        // The folder of loose files is always the last package and gets a chip of its own, so it
        // is left out of the packages' chips.
        let packages: Vec<String> = self
            .catalog
            .packages
            .iter()
            .filter(|p| !p.folder)
            .map(|p| p.manifest.package.name.clone())
            .collect();
        let folder = self
            .catalog
            .folder()
            .map(|i| self.catalog.packages[i].manifest.package.name.clone());
        let folders: Vec<String> = self
            .browser
            .folders
            .iter()
            .map(|f| f.name.clone())
            .collect();
        // The chip only once a song has a language to choose by.
        let language = self
            .catalog
            .songs
            .iter()
            .any(|s| s.language.is_some())
            .then(|| song_language::chip_label(self.browser.language.as_deref()));
        BrowserLayout::new(
            &self.text,
            &BrowserFrame {
                size: (w as f32, h as f32),
                scale: self.scale,
                folders: &folders,
                packages: &packages,
                language: language.as_deref(),
                locale: words::locale(),
                table: self.settings.display.song_table,
                open_file: SONG_FILE_DIALOG,
                open_folder: SONG_FILE_DIALOG,
                install: install_offered(),
                folder: folder.as_deref(),
            },
            self.loaded.is_some(),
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

    /// What the song list says when it shows no song.
    fn browser_empty(&self) -> String {
        if self.catalog.songs.is_empty() {
            return if ON_SCREEN_KEYBOARD {
                say("songs-none-files")
            } else {
                match &self.packages_dir {
                    Some(dir) => say_with(
                        "songs-none-in",
                        &[("folder", dir.display().to_string().into())],
                    ),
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

    fn draw_browser(&self, canvas: &mut WindowCanvas) -> Result<(), sdl3::Error> {
        let layout = self.browser_layout(canvas);
        let grid = Grid {
            cols: layout.cols,
            rows: layout.rows,
        };
        let (rows, selected) = self.browser.rows(&self.catalog, grid);
        let mut messages = self.messages();
        messages.extend(self.added.iter().cloned());
        messages.extend(self.catalog.problems.iter().cloned());
        // A notice given here, such as what a favorites import added, for as long as the song's
        // screen shows one.
        if let Some((notice, at)) = &self.notice
            && at.elapsed() < NOTICE_FOR
        {
            messages.push(notice.clone());
        }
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
        let keys = if self.scale.touch {
            String::new()
        } else {
            let back = if self.loaded.is_some() {
                format!("  {}", say("songs-back"))
            } else {
                String::new()
            };
            format!("    {}{back}", say("songs-keys"))
        };
        let footer = format!("{count}{unplayable}{keys}");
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
        let empty = self.browser_empty();
        let choices = self.choices();
        draw_browser(
            canvas,
            &self.text,
            (&layout, words::locale()),
            &BrowserView {
                query: &self.browser.query,
                typing: self.wants_text()
                    && self.language_list.is_none()
                    && self.song_language_list.is_none()
                    && self.song_folder_list.is_none()
                    && self.preview.is_none(),
                filter: self.browser.filter,
                language: self.browser.language.is_some(),
                rows: &rows,
                total: self.browser.results.len(),
                first: self.browser.first,
                scrolling: self.scroll_grab.is_some(),
                selected,
                subtitle: &subtitle,
                empty: &empty,
                footer: &footer,
                messages: &messages,
                back: self.loaded.is_some(),
                choices: choices.as_ref(),
                pointer: self.pointer,
                battery: self.battery.0,
            },
        )
    }

    /// A click on the song list at `(x, y)`, laid out as `layout`.
    fn browser_click(&mut self, layout: &BrowserLayout, x: f32, y: f32) {
        if let Some(preview) = &self.preview {
            let view = preview.view();
            let hit = pm_display::browser_choice_hit(
                &self.text,
                (layout.size(), self.scale),
                &view,
                x,
                y,
            );
            match hit {
                ChoiceHit::Item(line) => self.pick_preview(line),
                ChoiceHit::Outside => self.preview = None,
                ChoiceHit::Inside => {}
            }
            return;
        }
        if let Some(list) = &self.song_language_list {
            let view = list.view();
            let hit = pm_display::browser_choice_hit(
                &self.text,
                (layout.size(), self.scale),
                &view,
                x,
                y,
            );
            match hit {
                ChoiceHit::Item(line) => self.pick_song_language(line),
                ChoiceHit::Outside => self.song_language_list = None,
                ChoiceHit::Inside => {}
            }
            return;
        }
        if let Some(list) = &self.song_folder_list {
            let view = list.view();
            let hit = pm_display::browser_choice_hit(
                &self.text,
                (layout.size(), self.scale),
                &view,
                x,
                y,
            );
            match hit {
                ChoiceHit::Item(line) => self.pick_song_folder(line),
                ChoiceHit::Outside => self.song_folder_list = None,
                ChoiceHit::Inside => {}
            }
            return;
        }
        let in_view = self
            .browser
            .results
            .len()
            .saturating_sub(self.browser.first)
            .min(layout.in_view());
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
                    self.open_selected();
                }
            }
            Some(BrowserHit::Star(cell)) => {
                if let Some(&index) = self.browser.results.get(self.browser.first + cell) {
                    self.toggle_favorite(index);
                }
            }
            Some(BrowserHit::Scrollbar) => self.press_scrollbar(layout, y),
            Some(BrowserHit::Back) => self.browsing = false,
            Some(BrowserHit::OpenFile) => self.want_song_file(),
            Some(BrowserHit::Folders) => self.open_song_folder_list(),
            Some(BrowserHit::Install) => self.want_package_file(),
            Some(BrowserHit::Table(table)) => self.remember(|s| s.display.song_table = table),
            Some(BrowserHit::Language) => {
                self.song_language_list = Some(song_language::SongLanguageList::new(
                    self.catalog.languages(),
                    self.browser.language.as_deref(),
                ));
            }
        }
    }

    /// A press on the song list's scroll bar at height `y`: takes the thumb where it was pressed,
    /// or, pressed off it, by its middle, moving it there at once.
    fn press_scrollbar(&mut self, layout: &BrowserLayout, y: f32) {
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

    /// The song list's scroll bar, taken, dragged to height `y`.
    fn drag_scrollbar(&mut self, layout: &BrowserLayout, y: f32) {
        let Some(grab) = self.scroll_grab else {
            return;
        };
        let grid = Grid {
            cols: layout.cols,
            rows: layout.rows,
        };
        let line = layout.scroll_line_at(self.browser.results.len(), y, grab);
        let now = self.browser.first / layout.cols.max(1);
        self.browser.scroll_by(line as isize - now as isize, grid);
    }

    /// Chooses line `line` of the songs' languages, remembers it and closes the list.
    fn pick_song_language(&mut self, line: usize) {
        let Some(list) = self.song_language_list.take() else {
            return;
        };
        let Some(language) = list.choice(line) else {
            return;
        };
        self.set_song_language(language);
    }

    /// Shows only the songs in `language`, or every song, and remembers it.
    fn set_song_language(&mut self, language: Option<String>) {
        self.browser.set_language(&self.catalog, language);
        self.remember_song_language();
    }

    /// Remembers the song list's language, as it is now.
    fn remember_song_language(&mut self) {
        let language = self.browser.language.clone();
        self.remember(|s| s.song_language = language);
    }

    /// A key pressed in the song list while its languages' list is open: it takes every key.
    fn song_language_key(&mut self, key: Keycode) {
        let Some(list) = &mut self.song_language_list else {
            return;
        };
        match key {
            Keycode::Up => list.move_by(-1),
            Keycode::Down => list.move_by(1),
            Keycode::PageUp | Keycode::Home => list.move_by(isize::MIN / 2),
            Keycode::PageDown | Keycode::End => list.move_by(isize::MAX / 2),
            Keycode::Return | Keycode::KpEnter => {
                let line = list.selected();
                self.pick_song_language(line);
            }
            Keycode::Escape => self.song_language_list = None,
            _ => {}
        }
    }

    /// Opens the folders list, where a folder of loose MIDI and KAR files is chosen and the
    /// folders read before are offered again.
    fn open_song_folder_list(&mut self) {
        self.preview = None;
        self.song_folder_list = Some(song_folder::SongFolderList::new(
            &song_folder::listed(&self.settings.song_folders, self.song_folder.as_deref()),
            self.song_folder.is_some(),
        ));
    }

    /// Does what line `line` of the folders list says, and closes it.
    fn pick_song_folder(&mut self, line: usize) {
        let Some(list) = &self.song_folder_list else {
            return;
        };
        let Some(choice) = list.choice(line) else {
            return;
        };
        self.song_folder_list = None;
        match choice {
            song_folder::Choice::Choose => self.want_song_folder(),
            song_folder::Choice::Open(folder) => self.open_song_folder(&folder),
            song_folder::Choice::Close => self.close_song_folder(),
        }
    }

    /// A key pressed in the song list while the folders list is open: it takes every key.
    fn song_folder_key(&mut self, key: Keycode) {
        let Some(list) = &mut self.song_folder_list else {
            return;
        };
        match key {
            Keycode::Up => list.move_by(-1),
            Keycode::Down => list.move_by(1),
            Keycode::PageUp | Keycode::Home => list.move_by(isize::MIN / 2),
            Keycode::PageDown | Keycode::End => list.move_by(isize::MAX / 2),
            Keycode::Return | Keycode::KpEnter => {
                let line = list.selected();
                self.pick_song_folder(line);
            }
            Keycode::Escape => self.song_folder_list = None,
            _ => {}
        }
    }

    /// Asks for the system's folder dialog, which the next frame shows.
    fn want_song_folder(&mut self) {
        self.preview = None;
        if self.song_folder_pick.is_none() {
            self.song_folder_wanted = true;
        }
    }

    /// Shows the system's folder dialog, when one was asked for, in the folder read last, else the
    /// documents folder.
    fn ask_song_folder(&mut self, window: &sdl3::video::Window) {
        if !std::mem::take(&mut self.song_folder_wanted) {
            return;
        }
        let (answer, answered) = std::sync::mpsc::channel();
        let callback: sdl3::dialog::DialogCallback = Box::new(move |picked, _| {
            let _ = answer.send(picked.ok().and_then(|folders| folders.into_iter().next()));
        });
        let start = self
            .settings
            .song_folders
            .first()
            .map(PathBuf::from)
            .filter(|dir| dir.is_dir())
            .or_else(|| {
                directories::UserDirs::new()
                    .and_then(|dirs| dirs.document_dir().map(Path::to_path_buf))
                    .filter(|dir| dir.is_dir())
            });
        sdl3::dialog::show_open_folder_dialog(start, false, window, callback);
        self.song_folder_pick = Some(answered);
    }

    /// Reads the folder the dialog gave, once it has answered; a cancelled dialog does nothing.
    fn poll_song_folder(&mut self) {
        let Some(answered) = &self.song_folder_pick else {
            return;
        };
        let picked = match answered.try_recv() {
            Ok(picked) => picked,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => None,
        };
        self.song_folder_pick = None;
        if let Some(folder) = picked {
            self.open_song_folder(&folder);
        }
    }

    /// Reads `folder`'s loose MIDI and KAR files into the catalog, shows them under the folder's
    /// filter, and remembers it as the folder open, so the next run opens it again.
    fn open_song_folder(&mut self, folder: &Path) {
        self.browsing = true;
        self.preview = None;
        let folders = song_folder::remembered(&self.settings.song_folders, folder);
        self.remember(|s| s.song_folders = folders);
        self.song_folder = Some(folder.to_path_buf());
        self.rescan_catalog();
        match self.catalog.folder() {
            Some(package) => {
                let count = self.catalog.packages[package].manifest.songs.len();
                if count == 0 {
                    self.notify(song_folder::no_songs(folder));
                } else {
                    self.notify(say_with(
                        "song-folder-opened",
                        &[
                            ("folder", views::short_path(folder).into()),
                            ("count", count.into()),
                        ],
                    ));
                }
                self.browser.set_filter(&self.catalog, SongFilter::Folder);
            }
            // The folder could not be read; `rescan_catalog` has already said why.
            None => self.browser.set_filter(&self.catalog, SongFilter::All),
        }
    }

    /// Takes the folder of loose files out of the catalog and forgets that it was open, keeping it
    /// in the folders list to open again.
    fn close_song_folder(&mut self) {
        let Some(closed) = self.song_folder.take() else {
            return;
        };
        // It stays in the folders list to open again, no longer at the front of it, so the next
        // run does not open it on its own.
        let closed = closed.to_string_lossy().into_owned();
        let mut folders = self.settings.song_folders.clone();
        folders.retain(|f| *f != closed);
        folders.push(closed);
        self.remember(|s| s.song_folders = folders);
        self.rescan_catalog();
        if self.browser.filter == SongFilter::Folder {
            self.browser.set_filter(&self.catalog, SongFilter::All);
        } else {
            self.browser.set_filter(&self.catalog, self.browser.filter);
        }
    }

    /// Reads the packages and the folder of loose files again, keeps the problems found, and
    /// starts checking the songs afresh.
    fn rescan_catalog(&mut self) {
        self.catalog = Catalog::scan_with(&self.package_dirs, self.song_folder.as_deref());
        self.problems.extend(self.catalog.problems.iter().cloned());
        self.checks = None;
        self.check_songs();
    }

    /// Checks whether each song of the catalog plays, on a thread, so the browser can mark those
    /// that do not before they are opened; [`App::collect_checks`] records what it finds.
    fn check_songs(&mut self) {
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

    /// Records what the check of the songs has found since the last frame.
    fn collect_checks(&mut self) {
        let Some(checks) = &self.checks else {
            return;
        };
        loop {
            match checks.try_recv() {
                Ok((index, checked)) => self.catalog.set_checked(index, checked),
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    tracing::info!(unplayable = self.catalog.unplayable(), "songs checked");
                    self.checks = None;
                    break;
                }
            }
        }
    }

    /// A key pressed in the song list, with `keymod` held. Returns `false` to quit.
    fn browser_key(&mut self, key: Keycode, keymod: Mod, grid: Grid) -> bool {
        let ctrl = keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD | Mod::LGUIMOD | Mod::RGUIMOD);
        let shift = keymod.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD);
        let line = grid.cols.max(1) as isize;
        let page = line * grid.rows.max(1) as isize;
        if self.song_language_list.is_some() {
            self.song_language_key(key);
            return true;
        }
        if self.song_folder_list.is_some() {
            self.song_folder_key(key);
            return true;
        }
        if self.preview.is_some() {
            self.preview_key(key);
            return true;
        }
        match key {
            Keycode::Escape if !self.browser.query.is_empty() => {
                self.browser.set_query(&self.catalog, String::new());
            }
            Keycode::Escape => return false,
            Keycode::Backspace => self.browser.backspace(&self.catalog),
            Keycode::Left if ctrl => self.browser.step_filter(&self.catalog, true),
            Keycode::Right if ctrl => self.browser.step_filter(&self.catalog, false),
            Keycode::Up if ctrl => {
                self.browser.step_language(&self.catalog, true);
                self.remember_song_language();
            }
            Keycode::Down if ctrl => {
                self.browser.step_language(&self.catalog, false);
                self.remember_song_language();
            }
            Keycode::O if ctrl && shift && SONG_FILE_DIALOG => self.open_song_folder_list(),
            Keycode::O if ctrl && SONG_FILE_DIALOG => self.want_song_file(),
            Keycode::I if ctrl && install_offered() => self.want_package_file(),
            Keycode::D if ctrl => {
                if let Some(index) = self.browser.selected_song() {
                    self.toggle_favorite(index);
                }
            }
            Keycode::Left => self.browser.move_by(-1, grid),
            Keycode::Right => self.browser.move_by(1, grid),
            Keycode::Up => self.browser.move_by(-line, grid),
            Keycode::Down => self.browser.move_by(line, grid),
            Keycode::PageUp => self.browser.move_by(-page, grid),
            Keycode::PageDown => self.browser.move_by(page, grid),
            Keycode::Home => self.browser.move_by(isize::MIN / 2, grid),
            Keycode::End => self.browser.move_by(isize::MAX / 2, grid),
            Keycode::Return | Keycode::KpEnter => self.open_selected(),
            Keycode::Tab if self.loaded.is_some() => self.browsing = false,
            _ => {}
        }
        true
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
            self.lane_naming_key(key);
            return;
        }
        if self.keys_page.is_some() {
            self.keys_sheet_key(key, size);
            return;
        }
        if self.views_menu.is_some() {
            self.views_key(key);
            return;
        }
        if let Some(up) = click_volume_key(key, scancode) {
            if alt {
                return self.rotate_lanes(!up);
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
        let (now, _) = self.position();
        match key {
            Keycode::H | Keycode::Slash | Keycode::Question => self.keys_page = Some(0),
            Keycode::Comma if ctrl => self.toggle_panel(PanelId::Settings),
            Keycode::Escape
                if matches!(
                    self.panel,
                    Some(PanelId::Practice | PanelId::View | PanelId::Settings)
                ) =>
            {
                self.panel = None;
            }
            Keycode::Escape => self.back_to_browser(),
            Keycode::Space => self.control(ControlHit::PlayPause),
            Keycode::Left => self.send(Command::Seek(now.saturating_sub(SEEK_STEP_US))),
            Keycode::Right => self.send(Command::Seek(now + SEEK_STEP_US)),
            Keycode::Home => self.send(Command::Seek(self.practice.home())),
            Keycode::A if shift => self.toggle_every_grid(),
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
            Keycode::W => {
                if let Some(notice) = self.midi.as_mut().map(midi::MidiState::toggle_thin) {
                    self.notify(notice);
                }
            }
            Keycode::F1 => self.control(ControlHit::Scheme(Scheme::PitchClass)),
            Keycode::F2 => self.control(ControlHit::Scheme(Scheme::Part)),
            Keycode::F3 => self.control(ControlHit::SoftColors),
            Keycode::F4 => self.control(ControlHit::Scheme(Scheme::Octave)),
            Keycode::R => self.reset_parts(),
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
            Keycode::_0 | Keycode::Kp0 if alt => self.one_lane(),
            Keycode::_0 | Keycode::Kp0 if ctrl => self.unsolo_all(),
            Keycode::_0 | Keycode::Kp0 if shift => self.unmute_all(),
            Keycode::_0 | Keycode::Kp0 => self.play_focus_only(),
            Keycode::Tab if ctrl => self.clear_stage(),
            Keycode::Tab => self.toggle_panel(PanelId::Parts),
            Keycode::PageUp => self.move_part_cursor(-1),
            Keycode::PageDown => self.move_part_cursor(1),
            Keycode::Return | Keycode::KpEnter => {
                if let Some(part) = self.cursor_part() {
                    if alt && shift {
                        self.change_lanes(|loaded| loaded.new_lane(part));
                    } else if alt {
                        self.step_lane(part, false);
                    } else if ctrl {
                        self.toggle_solo(part);
                    } else if shift {
                        self.toggle_muted(part);
                    } else {
                        self.toggle_played(part);
                    }
                }
            }
            Keycode::N if alt => {
                let lane = self
                    .loaded
                    .as_ref()
                    .map(|l| l.lane.get(l.focus()).copied().unwrap_or(0));
                if let Some(lane) = lane {
                    self.start_lane_naming(lane);
                }
            }
            Keycode::G => self.toggle_timelines(),
            Keycode::D => self.toggle_drums_always(),
            Keycode::Minus | Keycode::KpMinus if alt => self.control(ControlHit::FewerLanes),
            Keycode::Equals | Keycode::Plus | Keycode::KpPlus if alt => {
                self.control(ControlHit::MoreLanes);
            }
            Keycode::Minus | Keycode::KpMinus => self.control(ControlHit::Slower),
            Keycode::Equals | Keycode::Plus | Keycode::KpPlus => self.control(ControlHit::Faster),
            key => match part_key(key) {
                Some(part) if alt && shift => self.change_lanes(|loaded| loaded.new_lane(part)),
                Some(part) if alt => self.step_lane(part, false),
                Some(part) if ctrl => self.toggle_solo(part),
                Some(part) if shift => self.toggle_muted(part),
                Some(part) => self.toggle_played(part),
                None => {}
            },
        }
    }

    /// Pauses the song, if it plays.
    fn pause(&mut self) {
        if self.position().1 {
            self.send(Command::Pause);
        }
    }

    /// A practice aid changed, by its key or by its row in a panel.
    fn control(&mut self, hit: ControlHit) {
        let (now, playing) = self.position();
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
            ControlHit::FewerLanes => self.change_lanes(Loaded::remove_lane),
            ControlHit::MoreLanes => self.change_lanes(Loaded::add_lane),
            ControlHit::RotateLanes => self.rotate_lanes(false),
            ControlHit::Chords => self.toggle_chords(),
            ControlHit::RollChords => self.step_roll_chords(true),
            ControlHit::SoftColors => self.toggle_soft_colors(),
            ControlHit::NoteStrength => self.toggle_note_strength(),
            ControlHit::DimSounding => self.toggle_dim_sounding(),
            ControlHit::ChordNoteColors => self.toggle_chord_note_colors(),
            ControlHit::NeckNames => self.toggle_neck_names(),
            ControlHit::ChordBass => self.toggle_chord_bass(),
            ControlHit::BeatLines => self.toggle_beat_lines(),
            ControlHit::DrumTracks => self.toggle_drums_always(),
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
            ControlHit::LoopA => {
                let command = self.practice.set_a(now);
                self.send(command);
                self.notify(say_hint_with(
                    "notice-loop-a",
                    "notice-loop-a-touch",
                    &[("at", clock_time(now).into())],
                ));
            }
            ControlHit::LoopB => match self.practice.set_b(now) {
                LoopSet::Set(commands) => {
                    for command in commands {
                        self.send(command);
                    }
                }
                LoopSet::Refused(why) => self.notify(say(why)),
            },
            ControlHit::ClearLoop => {
                let command = self.practice.clear_loop();
                self.send(command);
            }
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
        if self.favorites_menu.is_some() {
            return;
        }
        let frame = self.song_frame();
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
        if frame.covers(x, y) {
            if frame.hit(x, y) == Some(FrameHit::Every) {
                self.every_right_click();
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
            {
                self.delete_view(line);
            }
            return;
        }
        #[cfg(feature = "midi")]
        if self.port_list.is_some() {
            return;
        }
        // A part's picture in a lane's label solos the part, or unsolos it.
        if let Some(part) = self.screen.icon_hit(x, y) {
            self.toggle_solo(part);
            return;
        }
        if let Some(track) = self.pad_hit(size, x, y) {
            self.toggle_drum_solo(track);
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
            // A click off the panel closes any open picker, as a click off it inside does.
            self.close_grid();
            self.parts_lane_open = None;
            self.parts_color_open = None;
        }
        if let Some(lanes) = self.lanes_panel(&frame) {
            if lanes.covers(wx, wy) {
                if let Some(hit) = lanes.hit(wx, wy) {
                    self.lanes_click(hit);
                }
                return;
            }
            self.lanes_part_picker = None;
        }
        if frame.covers(wx, wy) {
            return;
        }
        // A part's picture in a lane's label picks the part, as its notes do; the rest of the
        // label names the lane.
        if let Some(part) = self.screen.icon_hit(x, y) {
            self.pick_from_stage(part);
            return;
        }
        if let Some(lane) = self.screen.lane_label_hit(x, y) {
            self.start_lane_naming(lane);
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
    /// window's pixels: over the panel open at the side, it scrolls it.
    fn song_wheel(&mut self, _window: (f32, f32), (x, y): (f32, f32), steps: isize) {
        let frame = self.song_frame();
        if self.on_panel(&frame, x, y) {
            let line = self.text.small().line_height() * 3.0;
            self.scroll_panel(-(steps as f32) * line);
        }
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
        self.drag_on_panel = self.on_panel(&frame, x, y);
        let on_color_drag = self
            .parts_panel(&frame)
            .and_then(|parts| parts.hit(x, y))
            .is_some_and(|hit| matches!(hit, PartsHit::ColorField(_) | PartsHit::ColorHue(_)));
        let waits = frame.hit(x, y) != Some(FrameHit::Seek) && !on_color_drag;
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
        self.language_list.is_some()
            || self.song_language_list.is_some()
            || self.song_folder_list.is_some()
            || self.preview.is_some()
            || self.views_menu.is_some()
            || self.favorites_menu.is_some()
    }

    /// The pixels a dragging finger moves for one line of what it scrolls, with `layout` the song
    /// list's.
    fn drag_line(&self, layout: &BrowserLayout) -> f32 {
        if self.browsing && !self.list_open() {
            layout.row_height()
        } else {
            self.text.line_height() + 8.0
        }
    }

    /// A finger dragged `lines` lines, down when positive: scrolls the open list, the song list
    /// (`rows` in view) or the panel open at the side, when the finger pressed on it.
    fn drag_scroll(&mut self, _window: (f32, f32), grid: Grid, lines: isize) {
        if self.choices_wheel(lines) {
            // An open list took it.
        } else if self.browsing {
            self.browser.scroll_by(-lines, grid);
        } else if self.drag_on_panel {
            let line = self.text.line_height() + 8.0;
            self.scroll_panel(-(lines as f32) * line);
        }
    }

    /// The room between two rows of lanes at `(x, y)`, in the window's pixels, as the row above
    /// it from 0: a press there drags it. Only on the stage itself, with nothing open over it.
    fn row_divider_at(&self, (x, y): (f32, f32)) -> Option<usize> {
        if self.browsing
            || self.list_open()
            || self.loaded.is_none()
            || self.screen.rows_drawn() < 2
        {
            return None;
        }
        let frame = self.song_frame();
        if frame.hit(x, y).is_some() || frame.covers(x, y) || self.on_panel(&frame, x, y) {
            return None;
        }
        let stage = frame.stage;
        // A finger is less exact than a pointer, and the room is only a few pixels tall.
        let slop = self.scale.pt(if self.scale.touch { 10.0 } else { 4.0 });
        self.screen.row_divider_hit(x - stage.x, y - stage.y, slop)
    }

    /// The room between two rows of lanes, taken by [`App::row_drag`], dragged to `y` in the
    /// window's pixels: the two rows share their height so that it stands there. Remembered only
    /// when it is let go ([`App::drop_row`]), not at every step.
    fn drag_row(&mut self, y: f32) {
        let Some(divider) = self.row_drag else {
            return;
        };
        let stage = self.song_frame().stage;
        let Some(at) = self.screen.row_divider_at(divider, y - stage.y) else {
            return;
        };
        let grid = self.shape().with_divider(divider, at);
        self.lanes_grid = grid;
    }

    /// The room between two rows of lanes let go: the shares it left the rows are remembered.
    fn drop_row(&mut self) {
        if self.row_drag.take().is_some() {
            self.set_lanes_grid(self.lanes_grid);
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
    /// Downloads the recommended bank.
    Download,
    /// Offers the download no more in this run.
    NotNow,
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

    /// The note colors softened, or at full brightness (F3, or the View panel's Softer colors),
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

    /// The shape the lanes stand in, holding the lanes the song has; [one
    /// lane](LaneGrid::default) with no song open.
    fn shape(&self) -> LaneGrid {
        match &self.loaded {
            Some(loaded) => self.lanes_grid.holding(loaded.lanes),
            None => self.lanes_grid,
        }
    }

    /// Closes the grid picker.
    fn close_grid(&mut self) {
        self.parts_grid_open = false;
    }

    /// Opens the lane picker under `of`'s chip, over the rows; `was`, whose picker was open as
    /// the click came in, closes it again where the same chip is clicked twice, as the grid
    /// chip's second click closes the grid picker.
    fn open_lane_picker(&mut self, of: LaneOf, was: Option<LaneOf>) {
        if was != Some(of) {
            self.parts_lane_open = Some(of);
        }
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

    /// A click on a cell of the lane picker: what the chip stands for goes to that lane.
    fn put_on_lane(&mut self, of: LaneOf, lane: u8) {
        let Some(loaded) = &mut self.loaded else {
            return;
        };
        match of {
            LaneOf::Part(part) => loaded.put_on_lane(part, lane),
            LaneOf::Lyrics => loaded.put_lyrics_on_lane(lane),
        }
    }

    /// A click on the cell at `row` and `lane` of the grid picker, both from 1: it lights a
    /// cell with no lane on it, and puts out a cell with a lane on it. See [`Grid::toggle`].
    fn grid_cell(&mut self, row: u8, col: u8, force: bool) {
        if self.loaded.is_none() {
            return;
        }
        let cell = (row.saturating_sub(1), col.saturating_sub(1));
        self.set_grid(self.shape().toggle(cell), force);
    }

    /// Stands the lanes in `grid`, remembered. Refused, saying how many lanes are in use,
    /// where there is no room for them; `force` (a right-click) takes them away all the same, as
    /// Alt+`-` does.
    fn set_grid(&mut self, grid: LaneGrid, force: bool) {
        let count = grid.lanes();
        let laid_out = {
            let Some(loaded) = &mut self.loaded else {
                return;
            };
            let moved = count < loaded.lanes_in_use();
            match loaded.set_lanes(count, force) {
                Ok(()) => Ok((loaded.lanes, moved)),
                Err(why) => Err(why),
            }
        };
        let (count, moved) = match laid_out {
            Ok(both) => both,
            Err(why) => return self.notify(why),
        };
        // The lanes the song ended up with are what the shape has to hold, whatever the cell
        // asked for.
        self.set_lanes_grid(grid.holding(count));
        // The shape itself is said by the picker, the chip and the screen, all three of them
        // drawing it as it is picked, so nothing is said about it. Parts moving off a lane is
        // the one thing a click can do that none of them shows.
        if moved {
            self.notify(say("lanes-grid-moved"));
        }
    }

    /// The shape the lanes stand in, remembered.
    fn set_lanes_grid(&mut self, grid: LaneGrid) {
        self.lanes_grid = grid;
        let rows = grid.rows().to_vec();
        let heights = grid.saved_shares();
        let equal = grid.equal();
        self.remember(move |s| {
            s.display.grid = rows.clone();
            s.display.row_heights = heights.clone();
            s.display.equal_boxes = equal;
        });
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

    /// The chords a song marks drawn over its lyrics, or not (the View panel),
    /// remembered.
    fn toggle_chords(&mut self) {
        self.chords_shown = !self.chords_shown;
        let on = self.chords_shown;
        self.remember(|s| s.display.chords = on);
        self.refresh_lyrics();
        let has_chords = self
            .loaded
            .as_ref()
            .is_some_and(|l| !l.song.chord_marks.is_empty());
        self.notify(say(match (on, has_chords || self.loaded.is_none()) {
            (true, true) => "notice-chords-on",
            (true, false) => "notice-no-chords",
            (false, _) => "notice-chords-off",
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

    /// Each part's timeline in the Parts panel in place of its roles, or the roles (G),
    /// remembered.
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

/// The favorites folders' list: see [`favorites_menu`].
impl App {
    /// Opens the favorites folders' list for song `index` of the catalog, on the first folder it
    /// is in.
    fn open_favorites(&mut self, index: usize) {
        let Some(key) = self.catalog.songs.get(index).map(|s| s.key.clone()) else {
            return;
        };
        let mut menu = favorites_menu::Menu::new(key);
        menu.selected = self
            .browser
            .folders
            .iter()
            .position(|f| f.songs.contains(&menu.key))
            .unwrap_or(0);
        self.favorites_menu = Some(menu);
    }

    /// Whether a folder's name is being typed in the favorites folders' list.
    fn naming_folder(&self) -> bool {
        self.favorites_menu
            .as_ref()
            .is_some_and(|menu| menu.naming.is_some())
    }

    /// Text typed while a folder's name is.
    fn type_folder_name(&mut self, text: &str) {
        if let Some(menu) = &mut self.favorites_menu {
            menu.type_text(text);
        }
    }

    /// A key pressed on either screen while the favorites folders' list may be open. Returns
    /// whether the key was taken: the open list takes every key.
    fn favorites_key(&mut self, key: Keycode) -> bool {
        let folders = self.browser.folders.len();
        let Some(menu) = &mut self.favorites_menu else {
            return false;
        };
        if menu.naming.is_some() {
            match key {
                Keycode::Return | Keycode::KpEnter => self.finish_folder_name(true),
                Keycode::Escape => self.finish_folder_name(false),
                Keycode::Backspace => menu.backspace(),
                _ => {}
            }
            return true;
        }
        match key {
            Keycode::Up => menu.move_by(-1, folders),
            Keycode::Down => menu.move_by(1, folders),
            Keycode::PageUp | Keycode::Home => menu.move_by(isize::MIN / 2, folders),
            Keycode::PageDown | Keycode::End => menu.move_by(isize::MAX / 2, folders),
            Keycode::Return | Keycode::KpEnter => {
                let line = menu.selected;
                self.favorites_pick(line);
            }
            Keycode::Escape => self.favorites_menu = None,
            Keycode::F2 if menu.selected < folders => {
                let name = self.browser.folders[menu.selected].name.clone();
                menu.start_naming(Some(name));
            }
            Keycode::Delete if menu.selected < folders => {
                let line = menu.selected;
                self.delete_folder(line);
            }
            _ => {}
        }
        true
    }

    /// A left click while the favorites folders' list is open, at `(x, y)` in a frame `size`: a
    /// line picks, outside closes it. Returns whether the list was open to take it.
    fn favorites_click(&mut self, size: (f32, f32), x: f32, y: f32) -> bool {
        let Some(menu) = &self.favorites_menu else {
            return false;
        };
        let view = menu.view(&self.browser.folders);
        let hit = if self.browsing {
            pm_display::browser_choice_hit(&self.text, (size, self.scale), &view, x, y)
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
        true
    }

    /// Line `line` of the favorites folders' list chosen, by Enter or a click: a folder puts the
    /// song in it or takes it out and closes the list; New folder starts typing its name.
    fn favorites_pick(&mut self, line: usize) {
        let folders = self.browser.folders.len();
        let Some(menu) = &mut self.favorites_menu else {
            return;
        };
        match favorites_menu::line(line, folders) {
            Some(favorites_menu::Line::Folder(folder)) => {
                let key = menu.key.clone();
                self.favorites_menu = None;
                if let Some(index) = self.catalog.songs.iter().position(|s| s.key == key) {
                    self.file_favorite(index, folder);
                }
            }
            Some(favorites_menu::Line::New) => {
                menu.selected = folders;
                menu.start_naming(None);
            }
            Some(favorites_menu::Line::Export) => self.want_favorites_file(true),
            Some(favorites_menu::Line::Import) => self.want_favorites_file(false),
            None => {}
        }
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
                let key = menu.key.clone();
                let folder = self.browser.add_folder(&typed);
                self.favorites_menu = None;
                match self.catalog.songs.iter().position(|s| s.key == key) {
                    Some(index) => self.file_favorite(index, folder),
                    None => self.remember_folders(),
                }
            }
            favorites_menu::Naming::Rename(_) => {
                let folder = menu.selected;
                if self.browser.rename_folder(folder, &typed) {
                    self.remember_folders();
                }
            }
        }
    }

    /// Asks the system for a favorites file to export into (`export`) or import from, closing the
    /// list.
    fn want_favorites_file(&mut self, export: bool) {
        self.favorites_menu = None;
        if self.favorites_file_pick.is_none() {
            self.favorites_file_wanted = Some(export);
        }
    }

    /// Shows the system's file dialog for a favorites file, when one was asked for: a save dialog
    /// to export, named for today, or an open one to import.
    fn ask_favorites_file(&mut self, window: &sdl3::video::Window) {
        let Some(export) = self.favorites_file_wanted.take() else {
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
        let documents = directories::UserDirs::new()
            .and_then(|dirs| dirs.document_dir().map(Path::to_path_buf))
            .filter(|dir| dir.is_dir());
        let shown = if export {
            let name = backup::Document::of(&[], &self.catalog).filename();
            let start = documents.map_or_else(|| PathBuf::from(&name), |dir| dir.join(&name));
            sdl3::dialog::show_save_file_dialog(&filters, Some(start), window, callback)
        } else {
            sdl3::dialog::show_open_file_dialog(&filters, documents, false, window, callback)
        };
        match shown {
            Ok(()) => self.favorites_file_pick = Some((export, answered)),
            Err(e) => tracing::warn!("no file dialog: {e:?}"),
        }
    }

    /// Exports or imports the favorites with the file the dialog gave, once it has answered; a
    /// cancelled dialog does nothing.
    fn poll_favorites_file(&mut self) {
        let Some((export, answered)) = &self.favorites_file_pick else {
            return;
        };
        let picked = match answered.try_recv() {
            Ok(picked) => picked,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => None,
        };
        let export = *export;
        self.favorites_file_pick = None;
        let Some(path) = picked else {
            return;
        };
        if export {
            self.export_favorites(&path);
        } else {
            self.import_favorites(&path);
        }
    }

    /// Asks for a MIDI or KAR file to open, which the main loop shows the system's dialog for.
    fn want_song_file(&mut self) {
        self.preview = None;
        if self.song_file_pick.is_none() {
            self.song_file_wanted = true;
        }
    }

    /// Shows the system's file dialog for a MIDI or KAR file, when one was asked for, in the
    /// folder of the file picked last, else the documents folder.
    fn ask_song_file(&mut self, window: &sdl3::video::Window) {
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
        let start = self
            .settings
            .song_folder
            .as_ref()
            .map(PathBuf::from)
            .filter(|dir| dir.is_dir())
            .or_else(|| {
                directories::UserDirs::new()
                    .and_then(|dirs| dirs.document_dir().map(Path::to_path_buf))
                    .filter(|dir| dir.is_dir())
            });
        match sdl3::dialog::show_open_file_dialog(&filters, start, false, window, callback) {
            Ok(()) => self.song_file_pick = Some(answered),
            Err(e) => tracing::warn!("no file dialog: {e:?}"),
        }
    }

    /// Asks for packages to install: on iOS the shell's document picker shows at once, which
    /// reaches iCloud Drive and every other file provider; elsewhere the main loop shows the
    /// system's file dialog.
    fn want_package_file(&mut self) {
        self.preview = None;
        if ioscfg::has_package_picker() {
            ioscfg::show_package_picker();
        } else if !self.package_file_open.load(Ordering::Acquire) {
            self.package_file_wanted = true;
        }
    }

    /// Shows the system's file dialog on packages, when they were asked for, as KaraokeMachine's
    /// `choose_package`. Each file chosen is queued in [`opened::open_package`], which the main
    /// loop drains into the same [`Self::add_package`] a dropped file reaches.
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
    fn poll_opened_packages(&mut self) {
        for path in opened::take_opened() {
            self.add_package(&path);
        }
    }

    /// Reads and scores the file the dialog gave, once it has answered, and shows it with its
    /// scores over the song list; a cancelled dialog does nothing.
    fn poll_song_file(&mut self) {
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
            && self.settings.song_folder.as_ref() != Some(&folder)
        {
            self.remember(|s| s.song_folder = Some(folder));
        }
        self.browsing = true;
        match pick::Preview::read(&path) {
            Ok(preview) => {
                tracing::info!(file = %path.display(), "file picked");
                self.song_problem = None;
                self.preview = Some(preview);
            }
            Err(why) => {
                tracing::warn!(file = %path.display(), "{why}");
                self.added = None;
                self.song_problem = Some(why);
            }
        }
    }

    /// Does what line `line` of the picked file's preview says: opens it, or asks for another.
    fn pick_preview(&mut self, line: usize) {
        match pick::Preview::choice(line) {
            Some(pick::Choice::Open) => {
                if let Some(preview) = self.preview.take() {
                    self.load(&preview.path);
                }
            }
            Some(pick::Choice::Another) => self.want_song_file(),
            None => {}
        }
    }

    /// A key pressed in the song list while a picked file's preview is open: it takes every key.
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

    /// Writes every favorites folder into the file at `path` (`.json` added when it has no
    /// extension), and says so.
    fn export_favorites(&mut self, path: &Path) {
        let path = if path.extension().is_none() {
            path.with_extension("json")
        } else {
            path.to_path_buf()
        };
        let document = backup::Document::of(&self.browser.folders, &self.catalog);
        match std::fs::write(&path, document.to_json()) {
            Ok(()) => self.notify(say_with(
                "favorites-exported",
                &[
                    ("folders", document.folders.len().into()),
                    ("songs", document.songs().into()),
                    ("file", views::short_path(&path).into()),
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

    /// Adds the favorites folders of the file at `path` to this device's, taking nothing away,
    /// and says what it added.
    fn import_favorites(&mut self, path: &Path) {
        let file = views::short_path(path);
        let document = match std::fs::read_to_string(path) {
            Ok(text) => backup::read(&text),
            Err(e) => {
                tracing::warn!(file = %path.display(), "cannot read the favorites: {e}");
                return self.notify(say_with(
                    "favorites-cannot-read",
                    &[("file", file.into()), ("error", e.to_string().into())],
                ));
            }
        };
        let document = match document {
            Ok(document) => document,
            Err(backup::ReadError::NotOurs) => {
                return self.notify(say_with("favorites-not-ours", &[("file", file.into())]));
            }
            Err(backup::ReadError::Damaged) => {
                return self.notify(say_with("favorites-damaged", &[("file", file.into())]));
            }
        };
        let merged = backup::merge(&mut self.browser.folders, &document);
        if merged == backup::Merged::default() {
            return self.notify(say("favorites-nothing-imported"));
        }
        self.remember_folders();
        // A folder showing may have gained songs.
        let filter = self.browser.filter;
        self.browser.set_filter(&self.catalog, filter);
        self.notify(say_with(
            "favorites-imported",
            &[
                ("folders", merged.folders.into()),
                ("songs", merged.songs.into()),
            ],
        ));
    }

    /// Deletes favorites folder `folder` on the second ask within
    /// [`views_menu::DELETE_CONFIRM_FOR`]; the first only asks for it. The last folder is never
    /// deleted.
    fn delete_folder(&mut self, folder: usize) {
        if self.browser.folders.len() < 2 {
            return self.notify(say("favorites-last-folder"));
        }
        let Some(menu) = &mut self.favorites_menu else {
            return;
        };
        if menu.delete_armed() != Some(folder) {
            menu.ask_delete(folder);
            return;
        }
        let Some(gone) = self.browser.delete_folder(&self.catalog, folder) else {
            return;
        };
        let last = self.browser.folders.len();
        if let Some(menu) = &mut self.favorites_menu {
            *menu = favorites_menu::Menu::new(menu.key.clone());
            menu.selected = folder.min(last.saturating_sub(1));
        }
        self.remember_folders();
        self.notify(say_with("favorites-deleted", &[("name", gone.name.into())]));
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

    /// A key pressed while the Views list or the import question is open: it takes every key.
    fn views_key(&mut self, key: Keycode) {
        let list = self.view_lines().len();
        let count = self.song_views.views.len();
        let Some(menu) = &mut self.views_menu else {
            return;
        };
        if menu.renaming() {
            match key {
                Keycode::Return | Keycode::KpEnter => self.finish_rename(true),
                Keycode::Escape => self.finish_rename(false),
                Keycode::Backspace => menu.backspace(),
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
            Some(Menu::List { .. }) => {
                if self.views_menu.as_ref().is_some_and(Menu::renaming) {
                    self.finish_rename(true);
                }
                match self.view_lines().get(line) {
                    Some(&Line::View(view)) => self.apply_view(view),
                    Some(&Line::Update(view)) => self.update_view(view),
                    Some(Line::Save) => self.save_new_view(),
                    Some(Line::SaveTo) => self.want_folder(FolderFor::Export),
                    Some(Line::LoadFrom) => self.want_folder(FolderFor::Import),
                    None => {}
                }
            }
            None => {}
        }
    }

    /// Text typed while a view is renamed.
    fn type_view_name(&mut self, text: &str) {
        if let Some(menu) = &mut self.views_menu {
            menu.type_text(text);
        }
    }

    /// Writes the song's views; false, with a notice, when they cannot be.
    fn save_views(&mut self) -> bool {
        let Some(hash) = self.loaded.as_ref().and_then(|l| l.hash.clone()) else {
            return false;
        };
        self.song_views.title.clone_from(&self.title);
        match self.views.save(&hash, &self.song_views) {
            Ok(()) => true,
            Err(e) => {
                tracing::warn!(song = &*hash, "cannot save the views: {e}");
                self.notify(say_with(
                    "views-cannot-save",
                    &[("error", e.to_string().into())],
                ));
                false
            }
        }
    }

    /// The view put back, if the parts have changed since: its index.
    fn changed_view(&self) -> Option<usize> {
        let index = self.applied_view?;
        let view = self.song_views.views.get(index)?;
        let loaded = self.loaded.as_ref()?;
        let shape = self.shape() != view_grid(view);
        (!loaded.shows(view) || shape).then_some(index)
    }

    /// The Views list's lines as they are now.
    fn view_lines(&self) -> Vec<Line> {
        views_menu::lines(self.song_views.views.len(), self.changed_view())
    }

    /// Saves the parts as they are now into view `index`, keeping its name and place.
    fn update_view(&mut self, index: usize) {
        let grid = self.shape();
        let Some(old) = self.song_views.views.get(index).cloned() else {
            return;
        };
        let Some(loaded) = self.loaded.as_ref() else {
            return;
        };
        self.song_views.views[index] = loaded.capture(old.name.clone(), grid);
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
        let grid = self.shape();
        let Some(loaded) = &self.loaded else {
            return;
        };
        let name = views::next_name(&self.song_views, &say("views-default-name"));
        self.song_views
            .views
            .push(loaded.capture(name.clone(), grid));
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
    /// every part's switches and lane, and the shape they stand in. Closes the list.
    fn apply_view(&mut self, index: usize) {
        let Some(view) = self.song_views.views.get(index).cloned() else {
            return;
        };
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
        let Some(loaded) = &mut self.loaded else {
            return;
        };
        let missing = loaded.apply(&view);
        // The lanes a row are the app's, not the song's: without them a view's lanes would
        // stand in whatever shape the last song left behind.
        self.set_lanes_grid(view_grid(&view));
        self.sync_part_colors();
        self.refresh_lyrics();
        self.restore_scheme();
        self.sync_mutes();
        self.applied_view = Some(index);
        self.views_menu = None;
        let name = view.name.as_str().into();
        self.notify(match missing {
            0 => say_with("views-applied", &[("name", name)]),
            n => say_with(
                "views-applied-missing",
                &[("name", name), ("count", n.into())],
            ),
        });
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
    (lyrics, names, repeats, neck_names, auto_fit): (bool, bool, bool, bool, bool),
    (chords, roll_chords, beat_lines): (bool, RollChords, bool),
    drums_always: bool,
    (scheme, soft_colors, note_strength, dim_sounding, chord_note_colors, chord_bass): (
        Scheme,
        bool,
        bool,
        bool,
        bool,
        bool,
    ),
    (now_us, playing): (u64, bool),
    loaded: &Loaded,
) -> Controls {
    Controls {
        by_channel: loaded.grouping().map(|g| g == Grouping::ByChannel),
        lanes: loaded.lanes,
        duration_us: loaded.song.duration_us,
        scheme,
        soft_colors,
        note_strength,
        dim_sounding,
        chord_note_colors,
        chord_bass,
        speed: practice.speed,
        transpose: practice.transpose,
        loop_a: practice.loop_a,
        loop_b: practice.loop_b,
        metronome: practice.metronome,
        count_in: practice.count_in,
        lyrics,
        names,
        repeats,
        neck_names,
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

/// The catalog key that names `choice` in the notice.
fn roll_chords_key(choice: RollChords) -> &'static str {
    match choice {
        RollChords::Off => "settings-off",
        RollChords::Chart => "settings-roll-chords-chart",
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

/// Which of `parts` play the sung line, by part number: those with notes on the channel
/// KaraokeMachine's melody detection names. None when it names no channel, as it declines to
/// where the signals disagree or the tune was left to the singer. A channel split between parts
/// marks each part that takes some of it.
fn singing_parts(song: &Song, parts: &Parts) -> Vec<bool> {
    let mut sings = vec![false; parts.parts.len()];
    let Some(channel) = pm_suitability::detect_melody(song)
        .channel()
        .map(|m| m.channel)
    else {
        return sings;
    };
    for (note, &part) in song.notes.iter().zip(&parts.note_part) {
        if note.channel == channel
            && !note.drums
            && let Some(slot) = sings.get_mut(usize::from(part))
        {
            *slot = true;
        }
    }
    sings
}

fn load_soundfont(path: &Path) -> Result<Arc<SoundFont>> {
    let mut file = std::fs::File::open(path)?;
    let soundfont = SoundFont::new(&mut file).map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok(Arc::new(soundfont))
}

/// The bank to play with: the one set, else the bundled one, with a notice saying why when it is
/// the bundled one (or why there is none at all), a line each for the reason and the advice. The
/// notice is a problem (`true`) when a bank was set and did not load, or none loaded at all.
fn choose_soundfont(path: Option<&Path>) -> (Option<Arc<SoundFont>>, Vec<String>, bool) {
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

/// The first song of the package at `path`, for a screenshot: by channel when `by_channel`.
fn screenshot_song(path: &Path, by_channel: bool) -> Result<Loaded> {
    let package = pm_pkg::Package::open(path)?;
    let number = package
        .manifest
        .songs
        .first()
        .map(|s| s.number)
        .context("the package has no songs")?;
    let (midi, entry) = package.read(number)?;
    let grouping = if by_channel {
        Grouping::ByChannel
    } else {
        Grouping::Curated
    };
    Ok(Loaded::curated(midi.into(), Arc::new(entry), grouping)?)
}

/// Draws one frame at `--at` into a BMP, with no sound, and returns: the song given (a package's
/// first song), or the browser.
fn screenshot(canvas: &mut WindowCanvas, app: &mut App, args: &Args, out: &Path) -> Result<()> {
    if args.language_list {
        app.language_list = Some(language::LanguageList::new(args.locale.as_deref()));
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
            loaded.play_parts(&args.part);
            for &part in &args.mute {
                if let Some(slot) = loaded.muted.get_mut(part) {
                    *slot = true;
                }
            }
            for &part in &args.solo {
                if let Some(slot) = loaded.solo.get_mut(part) {
                    *slot = true;
                }
            }
            loaded.place_lanes(args.lanes, &args.lane, args.lyrics_lane);
            if let Some(every) = args.every {
                loaded.set_every(every);
            }
            for (lane, name) in &args.lane_names {
                loaded.name_lane(*lane, name);
            }
            for &(lane, kind) in &args.lane_types {
                loaded.set_lane_type(lane, kind);
            }
            for &(lane, bass) in &args.lane_bass {
                loaded.set_lane_bass(lane, bass);
            }
            for &(lane, instrument) in &args.lane_instruments {
                loaded.set_lane_instrument(lane, instrument);
            }
            app.screen = Screen::for_song(&loaded.song, &loaded.parts, args.practice.transpose)
                .with_lyrics(app.lyrics_font(), app.chords_shown, app.lyrics_two_lines);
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
            app.browsing = false;
            app.practice = args.practice.clone();
            app.shown_position = (args.at_us, false);
            app.panel = args.panel;
            app.parts_slim = args.parts_slim.unwrap_or(app.parts_slim);
            app.panels_pinned = !args.panel_over;
            // The slim panel with the part in focus opened, so its controls are seen.
            app.parts_opened = app
                .parts_slim
                .then(|| app.loaded.as_ref().map(Loaded::focus))
                .flatten()
                .into_iter()
                .collect();
            #[cfg(feature = "midi")]
            {
                app.screenshot_held = args.held;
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
            let (w, h) = canvas.output_size().context("the window's size")?;
            app.frame_size = (w as f32, h as f32);
            app.draw_song(canvas, args.at_us).context("drawing")?;
        }
        None => {
            // Every song checked first, so the screenshot shows those that do not play.
            let mut found = Vec::new();
            app.catalog
                .checker()
                .run(|index, checked| found.push((index, checked)));
            for (index, checked) in found {
                app.catalog.set_checked(index, checked);
            }
            app.browser.set_query(&app.catalog, args.search.clone());
            app.browser
                .set_language(&app.catalog, args.song_language.clone());
            if args.song_folder_list {
                app.open_song_folder_list();
            }
            if args.song_language_list {
                app.song_language_list = Some(song_language::SongLanguageList::new(
                    app.catalog.languages(),
                    app.browser.language.as_deref(),
                ));
            }
            app.settings.display.song_table = args.table;
            app.draw_browser(canvas).context("drawing")?;
        }
    }
    let surface = canvas.read_pixels(None).context("reading the frame")?;
    let png = out
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("png"));
    if png {
        // `RGBA32` is R, G, B, A in memory whatever the machine's endianness, as the PNG wants.
        let rgba = sdl3::pixels::PixelFormat::try_from(sdl3::sys::pixels::SDL_PIXELFORMAT_RGBA32)
            .context("no RGBA pixel format")?;
        let frame = surface
            .convert_format(rgba)
            .context("converting the frame to RGBA")?;
        let (width, height) = frame.size();
        let row = width as usize * 4;
        let pitch = frame.pitch() as usize;
        let pixels = frame.with_lock(|bytes| {
            bytes
                .chunks(pitch)
                .take(height as usize)
                .flat_map(|line| &line[..row])
                .copied()
                .collect::<Vec<u8>>()
        });
        std::fs::write(out, pm_display::png::encode(width, height, &pixels))
    } else {
        surface.save_bmp(out).map_err(std::io::Error::other)
    }
    .with_context(|| format!("writing {}", out.display()))?;
    tracing::info!(file = %out.display(), "screenshot written");
    Ok(())
}

/// Sends the log to standard error, once: the desktop's [`main`] and a device's `run_on_phone`
/// call it, and so may the iOS shell before either (`pm_machine_configure`), and a second
/// subscriber would be a panic. Xcode's console shows an iOS app's standard error; Android, which
/// points it at nothing, will need a logcat writer here.
pub fn install_logging() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        tracing_subscriber::fmt()
            .with_env_filter(
                tracing_subscriber::EnvFilter::try_from_default_env()
                    .unwrap_or_else(|_| "info".into()),
            )
            .with_writer(std::io::stderr)
            .init();
    });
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

/// Runs the app on a tablet or a phone, and returns its exit code (which nothing reads: on a device
/// any return ends the app). KaraokeMachine's `run_on_phone`.
///
/// **One body for both mobile platforms**, since SDL asks the same of each: on iOS `main.m` hands
/// `SDL_RunApp` the `SDL_main` that `pm-machine-ios` exports, and on Android `SDLActivity` will
/// call one this crate exports. Each platform's own steps (the folders on iOS, a JavaVM and assets
/// on Android) happen before this, in its shell.
///
/// **There is no command line**, as SDL calls the entry point with an argument vector it made up,
/// so every switch starts from the settings. **The API is off**: it serves a Package Builder on the
/// same computer, and a tablet has none (`docs/research/mobile-port.md`, "How songs reach the
/// tablet"). A panic is written to the log with a backtrace, since nothing else on a device would
/// say it.
#[cfg(any(target_os = "android", target_os = "ios"))]
pub fn run_on_phone() -> std::ffi::c_int {
    install_logging();
    install_panic_logger();
    let settings = Settings::load();
    let result = parse_args(&settings, std::iter::empty()).and_then(|mut args| {
        args.api = Some(false);
        run(settings, args)
    });
    match result {
        Ok(()) => {
            // Said, because on a device a clean return looks like a crash: the window vanishes.
            tracing::info!("the app stopped normally");
            0
        }
        Err(e) => {
            tracing::error!("the app stopped with an error: {e:#}");
            1
        }
    }
}

/// Logs a panic through `tracing`, with a backtrace, then hands it to the hook that was there.
/// `RUST_BACKTRACE` is set by nothing on a device, so the backtrace is forced.
#[cfg(any(target_os = "android", target_os = "ios"))]
fn install_panic_logger() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        tracing::error!(
            panic = %info,
            backtrace = %std::backtrace::Backtrace::force_capture(),
            "the app panicked"
        );
        previous(info);
    }));
}

/// The `which` of a mouse event SDL made from a touch.
const TOUCH_MOUSE: u32 = u32::MAX;

/// A left click, or a tap, at `at` in pixels of a frame `size`.
fn left_press(app: &mut App, canvas: &WindowCanvas, size: (f32, f32), (x, y): (f32, f32)) {
    if app.language_click(size, x, y) {
        // The language list took it.
    } else if app.favorites_click(size, x, y) {
        // The favorites folders' list took it.
    } else if app.browsing {
        let layout = app.browser_layout(canvas);
        app.browser_click(&layout, x, y);
    } else {
        app.song_click(size, x, y);
    }
}

/// Whether the window fills a device's screen, with no place or size of its own to remember.
const WINDOW_IS_FIXED: bool = cfg!(any(target_os = "android", target_os = "ios"));

/// What the title bar says: the app's name and the version it was built from, so a player can
/// read which build they are running without looking anywhere else.
const WINDOW_TITLE: &str = concat!("PianoMachine ", env!("CARGO_PKG_VERSION"));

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

/// Whether Settings offers the control API: not on a tablet or a phone, where the only client, a
/// Package Builder on the same computer, cannot be.
const API_CHOICE: bool = !cfg!(any(target_os = "android", target_os = "ios"));

/// The window's rect right now, or `None` where it is not an ordinary window.
///
/// **Fullscreen, maximized and minimized are all skipped**, because none of them is a rect somebody
/// chose: a maximized window closed and reopened at the size of the screen can no longer be
/// un-maximized to anything, and a minimized one reports a place off the desktop on Windows.
fn plain_window_rect(canvas: &WindowCanvas) -> Option<WindowRect> {
    let window = canvas.window();
    let fullscreen = window.fullscreen_state() != sdl3::video::FullscreenType::Off;
    if fullscreen || window.is_maximized() || window.is_minimized() {
        return None;
    }
    let (width, height) = window.size();
    Some(WindowRect {
        position: Some(window.position()),
        width,
        height,
    })
}

/// How much of a saved window's top edge must land on a display for the position to be used.
///
/// The title bar is what a window is dragged by, so a window whose title bar is off every screen
/// cannot be brought back without a keyboard trick most people do not know.
const REACHABLE_STRIP: (u32, u32) = (100, 32);

/// The saved position, if it would put the window's title bar on a display that is still there.
///
/// **A monitor unplugged since the last close is the case this exists for.** The position was
/// real when it was written; opened on a desk with one screen fewer, it is a window nobody can
/// see. Centered is the answer there, and so is a position with no displays to test it against.
fn reachable_position(rect: WindowRect, displays: &[sdl3::rect::Rect]) -> Option<(i32, i32)> {
    let (x, y) = rect.position?;
    let strip = sdl3::rect::Rect::new(
        x,
        y,
        rect.width.max(1),
        REACHABLE_STRIP.1.min(rect.height.max(1)),
    );
    let wanted = REACHABLE_STRIP.0.min(strip.width());
    displays
        .iter()
        .any(|display| {
            display
                .intersection(strip)
                .is_some_and(|shared| shared.width() >= wanted)
        })
        .then_some((x, y))
}

/// Runs the app with `settings` and the switches in `args`, until it is closed.
fn run(mut settings: Settings, args: Args) -> Result<()> {
    words::set_translate_instruments(args.translate_instruments);
    words::set_locale(words::chosen_or_system(
        args.locale.as_deref().or(settings.locale.as_deref()),
    ));
    let folders = settings.take_favorites(&say("favorites-first-folder"));

    // The click that brings the window to the front also acts. SDL drops it by default on every
    // desktop (Windows, macOS, X11 and Wayland), so a button clicked while another window was in
    // front did nothing the first time.
    sdl3::hint::set("SDL_MOUSE_FOCUS_CLICKTHROUGH", "1");
    let sdl = sdl3::init().context("starting SDL")?;
    let video = sdl.video().context("starting SDL video")?;
    sdl3::hint::set("SDL_RENDER_VSYNC", "1");
    // Landscape only on a device, to begin with: the screen is laid out for a wide window. SDL
    // chooses the orientations itself when it makes the window, over the `Info.plist`'s list (and
    // on Android over the manifest's).
    if cfg!(any(target_os = "android", target_os = "ios")) {
        sdl3::hint::set("SDL_ORIENTATIONS", "LandscapeLeft LandscapeRight");
    }
    // OpenGL ES on iOS, not Metal. SDL's Metal renderer makes a new buffer each time a frame goes
    // from shapes to text or back, and the screen does that hundreds of times a frame (a note and
    // its name, a key and its name). On an iPad's A10 that dropped about two frames a second, and
    // the notes jumped; with OpenGL ES it holds sixty (2026-12-02). An environment variable of
    // the same name still overrides it.
    if cfg!(target_os = "ios") {
        sdl3::hint::set("SDL_RENDER_DRIVER", "opengles2");
    }
    // The rect the window opens at, and the one written down at close: the saved one, its position
    // tested against the displays connected now. Kept up to date as the window is moved and
    // resized.
    let mut windowed = {
        let saved = settings.display.window_rect();
        let displays: Vec<sdl3::rect::Rect> = video
            .displays()
            .map(|all| all.iter().filter_map(|d| d.get_bounds().ok()).collect())
            .unwrap_or_default();
        let position = reachable_position(saved, &displays);
        if saved.position.is_some() && position.is_none() {
            tracing::info!(
                rect = ?saved,
                "the saved window position is on no connected display; centering it"
            );
        }
        WindowRect { position, ..saved }
    };
    let mut builder = video.window(
        WINDOW_TITLE,
        windowed.width.max(320),
        windowed.height.max(240),
    );
    builder.resizable().high_pixel_density();
    match windowed.position {
        Some((x, y)) if !WINDOW_IS_FIXED => builder.position(x, y),
        _ => builder.position_centered(),
    };
    // On a device the window fills the screen anyway; borderless also hides the status bar, which
    // SDL's UIKit view controller shows over a window with a border, on top of the title.
    if cfg!(any(target_os = "android", target_os = "ios")) {
        builder.borderless();
    }
    let mut window = builder.build().context("opening the window")?;
    pm_display::set_window_icon(&mut window);
    let scale = window.display_scale().max(1.0);
    let (text, font_problem) = pm_display::text::system(TEXT_PT * scale);
    let (lyric_text, _) = pm_display::text::system(TEXT_PT * LYRICS_SCALE * scale);
    let mut canvas = window.into_canvas();
    let mut events = sdl.event_pump().context("SDL events")?;

    let (dirs, packages_dir, mut problems) = package_dirs(&args);
    problems.extend(font_problem.map(|problem| {
        pm_display::text::said(&problem, pm_display::words::messages(words::locale()))
    }));
    let folder = args
        .song_folder
        .clone()
        .filter(|dir| dir.is_dir())
        .or_else(|| open_song_folder(&settings));
    let catalog = Catalog::scan_with(&dirs, folder.as_deref());
    tracing::info!(
        packages = catalog.packages.len(),
        songs = catalog.songs.len(),
        "catalog read"
    );
    let views = views::Store::open(settings.views_folder.as_deref());
    let mut app = App {
        audio: None,
        device: Device::Open,
        soundfont: None,
        loaded: None,
        song_number: 0,
        title: String::new(),
        artist: None,
        panel: Some(PanelId::Parts),
        cleared_stage: None,
        shown_position: (0, false),
        screen: Screen::default(),
        clock: Clock::default(),
        panels_pinned: settings.display.panels_pinned,
        parts_slim: settings.display.parts_slim,
        parts_opened: Vec::new(),
        lanes_slim: settings.display.lanes_slim,
        lanes_opened: Vec::new(),
        lanes_parts_opened: Vec::new(),
        lanes_part_picker: None,
        parts_grid_open: false,
        parts_lane_open: None,
        parts_color_open: None,
        timelines: args.timelines,
        screen_on: if SCREEN_ON_CHOICE {
            settings.display.screen_on()
        } else {
            ScreenOn::default()
        },
        drums_always: args.drums,
        problems,
        bank_notice: Vec::new(),
        song_problem: None,
        browser: {
            let mut browser = Browser::new(&catalog, settings.recent.clone(), folders);
            browser.set_language(&catalog, settings.song_language.clone());
            browser
        },
        catalog,
        checks: None,
        packages_dir,
        package_dirs: dirs,
        added: None,
        browsing: true,
        text,
        scale: pm_display::ui::Scale::new(scale, ON_SCREEN_KEYBOARD),
        practice: args.practice.clone(),
        notice: None,
        dragging: None,
        row_drag: None,
        scroll_grab: None,
        touch: None,
        frame_at: Instant::now(),
        battery: (None, None),
        spotlight: None,
        pointer: None,
        lyric_text,
        lyrics_shown: args.lyrics,
        lyrics_two_lines: args.lyrics_two_lines,
        chords_shown: args.chords,
        roll_chords: args.roll_chords,
        beat_lines: args.beat_lines,
        hit_line: args.hit_line,
        every_grid: args.every_grid,
        grid_speed: args.grid_speed,
        seek_timeline: args.seek_timeline,
        lanes_grid: LaneGrid::new(&args.grid)
            .with_shares(&args.row_heights)
            .with_equal(args.equal_boxes),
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
        chord_note_colors: args.chord_note_colors,
        neck_names: args.neck_names,
        chord_bass: args.chord_bass,
        scheme_before_play_all: None,
        reset_asked: None,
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
        keys_page: None,
        language_list: None,
        song_language_list: None,
        song_folder_list: None,
        song_folder_wanted: false,
        song_folder_pick: None,
        song_folder: folder,
        orders: None,
        api: None,
        api_port: args.api_port.unwrap_or(pm_api::DEFAULT_PORT),
        fetch: None,
        frame_size: (1280.0, 720.0),
        views,
        song_views: views::SongViews::default(),
        applied_view: None,
        views_menu: None,
        favorites_menu: None,
        favorites_file_wanted: None,
        favorites_file_pick: None,
        song_file_wanted: false,
        song_file_pick: None,
        package_file_wanted: false,
        package_file_open: Arc::default(),
        preview: None,
        lane_naming: None,
        search_typing: false,
        panel_scroll: 0.0,
        drag_on_panel: false,
        fling: None,
        pressed_note: None,
        song_key: None,
        bank_name: String::new(),
        folder_wanted: None,
        folder_pick: None,
        download_offered: false,
        bank_wanted: false,
        bank_pick: None,
        bank_load: None,
    };

    // A bank set that did not load is a problem, shown on both screens; with none set, the notice
    // stays on the browser, where it is read before a song opens. Chosen before a screenshot too,
    // so the browser's shows the notice as the app would.
    let colombo = soundfonts_dir().map(|dir| dir.join(fetch::COLOMBO.name));
    let chosen = args
        .soundfont
        .clone()
        .or_else(|| app.settings.soundfont.as_ref().map(PathBuf::from))
        .or_else(|| colombo.clone().filter(|path| path.is_file()));
    let (soundfont, notice, problem) = choose_soundfont(chosen.as_deref());
    app.bank_name = match chosen.as_deref() {
        Some(path) if notice.is_empty() && colombo.as_deref() == Some(path) => {
            fetch::COLOMBO.title.to_owned()
        }
        Some(path) if notice.is_empty() => path
            .file_stem()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        _ => pm_bank::NAME.to_owned(),
    };
    app.soundfont = soundfont;
    if problem {
        app.problems.extend(notice);
    } else {
        app.bank_notice = notice;
    }
    // With no bank set and no Colombo yet, it downloads while the bundled bank plays; not for a
    // screenshot, which exits at once. A device asks first, in a notice over the song: the bank is
    // 274 MB, perhaps over a phone's data.
    let wants_colombo = chosen.is_none() && args.download && args.screenshot.is_none();
    app.download_offered = wants_colombo && ON_SCREEN_KEYBOARD;
    if wants_colombo
        && !ON_SCREEN_KEYBOARD
        && let Some(dir) = colombo.as_deref().and_then(Path::parent)
    {
        let downloader = fetch::Downloader::default();
        match downloader.start(fetch::COLOMBO, dir.to_owned()) {
            Ok(()) => app.fetch = Some(downloader),
            Err(e) => tracing::warn!("could not start downloading Colombo: {e}"),
        }
    }

    if let Some(out) = &args.screenshot {
        return screenshot(&mut canvas, &mut app, &args, out);
    }

    app.check_songs();
    // The API, on the loopback address: a Builder on this computer sends songs to it. Off unless
    // the setting or this run's switches ask for it, since the Builder is its only client.
    if args.api.unwrap_or(app.settings.api.on) {
        app.start_api();
    }
    if let Err(e) = app.open_audio() {
        tracing::error!("no audio: {e}");
        app.device = Device::never_opened(e);
    }
    if let Some(song) = &args.song {
        app.open(song);
        if let Some(loaded) = &mut app.loaded {
            loaded.play_parts(&args.part);
        }
        for &part in &args.mute {
            app.set_muted(part, true);
        }
        for &part in &args.solo {
            app.set_solo(part, true);
        }
        if let Some(loaded) = &mut app.loaded {
            loaded.place_lanes(args.lanes, &args.lane, args.lyrics_lane);
            for (lane, name) in &args.lane_names {
                loaded.name_lane(*lane, name);
            }
            for &(lane, kind) in &args.lane_types {
                loaded.set_lane_type(lane, kind);
            }
            for &(lane, bass) in &args.lane_bass {
                loaded.set_lane_bass(lane, bass);
            }
            for &(lane, instrument) in &args.lane_instruments {
                loaded.set_lane_instrument(lane, instrument);
            }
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
    }

    // Typed text reaches the browser's search as text events, whatever the keyboard layout. On a
    // touch screen text input is on only while it is wanted, as it shows the on-screen keyboard.
    let text_input = video.text_input();

    let mut meter = FrameMeter::default();
    // SDL keeps the screen on from the start; the app keeps it on as Settings chooses, by default
    // only while a song plays.
    let mut screen_kept_on = !video.is_screen_saver_enabled();
    let mut pacing = pacing::Pacing::default();
    // The pointer over the room between two rows of lanes, which drags up and down, and
    // elsewhere; `None` where the system has no such pointer.
    let resize_cursor = Cursor::from_system(SystemCursor::SizeNS).ok();
    let arrow_cursor = Cursor::from_system(SystemCursor::Arrow).ok();
    let mut pointer_resizes = false;
    'running: loop {
        let frame_start = Instant::now();
        app.frame_at = frame_start;
        if !app.browsing {
            app.search_typing = false;
        }
        let wants_text = app.wants_text();
        if wants_text != text_input.is_active(canvas.window()) {
            tracing::debug!(wants_text, "text input");
            if wants_text {
                text_input.start(canvas.window());
            } else {
                text_input.stop(canvas.window());
            }
        }
        let mut had_events = false;
        for event in events.poll_iter() {
            had_events = true;
            let grid = app.grid(&canvas);
            let (pixels_w, pixels_h) = canvas.output_size().unwrap_or((1280, 720));
            let pixels = (pixels_w as f32, pixels_h as f32);
            app.frame_size = pixels;
            match event {
                Event::Quit { .. } => break 'running,
                // A device's app leaving the screen (another app, the home screen, the lock)
                // pauses the song, which would otherwise play on unseen.
                Event::AppWillEnterBackground { .. } => app.pause(),
                Event::KeyDown {
                    keycode: Some(key),
                    scancode,
                    keymod,
                    ..
                } => {
                    if app.language_key(key, keymod) {
                        // The language list took it, or Ctrl+L opened it.
                    } else if app.favorites_key(key) {
                        // The favorites folders' list took it.
                    } else if key == Keycode::F10 && FILE_MANAGER {
                        app.open_packages_folder();
                    } else if app.browsing {
                        if !app.browser_key(key, keymod, grid) {
                            break 'running;
                        }
                    } else {
                        app.song_key(key, scancode, keymod, pixels);
                    }
                }
                Event::TextInput { text, .. } if app.naming_folder() => {
                    app.type_folder_name(&text);
                }
                Event::TextInput { text, .. }
                    if app.browsing
                        && app.language_list.is_none()
                        && app.song_language_list.is_none()
                        && app.preview.is_none() =>
                {
                    app.browser.type_text(&app.catalog, &text);
                }
                Event::TextInput { text, .. } => app.type_text(&text),
                Event::MouseWheel {
                    y,
                    mouse_x,
                    mouse_y,
                    ..
                } => {
                    let steps = y.round() as isize;
                    if app.choices_wheel(steps) {
                        // An open list took it.
                    } else if app.browsing {
                        app.browser.scroll_by(-steps, grid);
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
                    app.fling = None;
                    // The room between two rows of lanes is taken to drag, by pointer or finger.
                    if let Some(divider) = app.row_divider_at(at) {
                        app.row_drag = Some(divider);
                        continue;
                    }
                    // A finger on the song list's scroll bar drags it, as the mouse does.
                    let on_bar = app.browsing
                        && !app.list_open()
                        && app.browser_layout(&canvas).hit(0, at.0, at.1)
                            == Some(BrowserHit::Scrollbar);
                    if which == TOUCH_MOUSE && !on_bar && app.touch_waits(pixels, at) {
                        app.touch = Some(touch::Press::new(at, Instant::now()));
                    } else {
                        left_press(&mut app, &canvas, pixels, at);
                    }
                }
                Event::MouseButtonDown {
                    mouse_btn: MouseButton::Right,
                    x,
                    y,
                    ..
                } if !app.browsing && app.language_list.is_none() => {
                    let (points_w, _) = canvas.window().size();
                    let scale = pixels.0 / points_w.max(1) as f32;
                    app.song_right_click(pixels, x * scale, y * scale);
                }
                Event::MouseMotion { x, y, .. } => {
                    let (points_w, _) = canvas.window().size();
                    let scale = pixels.0 / points_w.max(1) as f32;
                    app.pointer = Some((x * scale, y * scale));
                    let line = app.drag_line(&app.browser_layout(&canvas));
                    let slop = touch::SLOP_POINTS * scale;
                    let lines = app
                        .touch
                        .as_mut()
                        .map_or(0, |p| p.moved(y * scale, Instant::now(), line, slop));
                    if lines != 0 {
                        app.drag_scroll(pixels, grid, lines);
                    }
                    if app.dragging.is_some() && !app.browsing {
                        app.drag_seek(pixels, x * scale);
                    }
                    if app.row_drag.is_some() {
                        app.drag_row(y * scale);
                    }
                    // Over the room between two rows, the pointer says it moves up and down.
                    let resize = app.row_drag.is_some()
                        || app.row_divider_at((x * scale, y * scale)).is_some();
                    if resize != pointer_resizes {
                        pointer_resizes = resize;
                        let cursor = if resize {
                            &resize_cursor
                        } else {
                            &arrow_cursor
                        };
                        if let Some(cursor) = cursor {
                            cursor.set();
                        }
                    }
                    if app.parts_color_open.is_some_and(|s| s.drag.is_some()) && !app.browsing {
                        app.drag_color(x * scale, y * scale);
                    }
                    if app.scroll_grab.is_some() && app.browsing {
                        let layout = app.browser_layout(&canvas);
                        app.drag_scrollbar(&layout, y * scale);
                    }
                }
                Event::Window {
                    win_event: WindowEvent::MouseLeave,
                    ..
                } => app.pointer = None,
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
                    ..
                } => {
                    // A touch that did not become a drag is the click it waited to be.
                    if let Some(press) = app.touch.take() {
                        if press.held {
                            // A long press already acted.
                        } else if press.dragged {
                            let line = app.drag_line(&app.browser_layout(&canvas));
                            app.fling = press.fling(Instant::now(), line, app.scale.pt(1.0));
                        } else {
                            left_press(&mut app, &canvas, pixels, press.start);
                        }
                    }
                    app.dragging = None;
                    app.drop_row();
                    app.scroll_grab = None;
                    if let Some(state) = &mut app.parts_color_open {
                        state.drag = None;
                    }
                }
                // A file dropped on the window, and on macOS a double-clicked one: SDL's Cocoa
                // backend delivers LaunchServices' open-document event as a drop. On iOS a file
                // opened in the app arrives the same way, as a URL.
                Event::DropFile { filename, .. } => {
                    app.open(&opened::dropped_path(&filename));
                }
                _ => {}
            }
        }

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
        // A finger held still long enough is a long press, acting while it is still down.
        if let Some(start) = app
            .touch
            .filter(|press| press.long(Instant::now()))
            .map(|press| press.start)
            && app.long_press(start)
            && let Some(press) = &mut app.touch
        {
            press.held = true;
        }
        let (position_us, playing) = app.position();
        let keep_on = app.screen_on.keeps_on(playing);
        if keep_on != screen_kept_on {
            if keep_on {
                video.disable_screen_saver();
            } else {
                video.enable_screen_saver();
            }
            screen_kept_on = keep_on;
        }
        app.poll_folder();
        app.ask_favorites_file(canvas.window());
        app.poll_favorites_file();
        app.ask_song_file(canvas.window());
        app.poll_song_file();
        app.ask_package_file(canvas.window());
        app.poll_opened_packages();
        app.ask_song_folder(canvas.window());
        app.poll_song_folder();
        app.ask_bank_file(canvas.window());
        app.poll_bank_pick();
        app.poll_bank_load();
        if let Some(fling) = &mut app.fling {
            match fling.step(Instant::now()) {
                Some(0) => {}
                Some(lines) => {
                    let grid = app.grid(&canvas);
                    let pixels = app.frame_size;
                    app.drag_scroll(pixels, grid, lines);
                }
                None => app.fling = None,
            }
        }
        #[cfg(feature = "midi")]
        app.poll_midi();
        app.collect_checks();
        app.poll_fetch();
        app.poll_battery();
        if app.take_orders() {
            // A curator pressed Play in the Builder: show them the song where it plays.
            canvas.window_mut().raise();
        }
        if let Some(audio) = &mut app.audio {
            audio.collect_retired();
            if let Some(reason) = audio.failure().map(str::to_owned) {
                app.lose_audio(&reason);
            }
        }

        // Nothing new to show: rest instead of drawing the same picture again.
        let busy =
            had_events || app.fling.is_some() || app.touch.is_some() || app.spotlight.is_some();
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
        if app.browsing || app.loaded.is_none() {
            app.draw_browser(&mut canvas).context("drawing")?;
        } else {
            if let Ok((w, h)) = canvas.output_size() {
                app.frame_size = (w as f32, h as f32);
            }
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
    // Where the window was, read once more for a drag whose last move never reached the loop, and
    // written down so it opens there next time. A device's window fills the screen: nothing to
    // keep.
    if !WINDOW_IS_FIXED {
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
        on.api.on = true;

        // Nothing said: the setting decides, and it starts off.
        assert_eq!(args(&off, &[]).api, None);
        assert!(!off.api.on);
        // The switches win over it, either way.
        assert_eq!(args(&on, &["--no-api"]).api, Some(false));
        assert_eq!(args(&off, &["--api"]).api, Some(true));
        // A port names where to listen, and asks for it.
        let moved = args(&off, &["--api-port", "7570"]);
        assert_eq!(moved.api, Some(true));
        assert_eq!(moved.api_port, Some(7570));
    }

    #[test]
    fn a_window_saved_on_a_missing_monitor_is_centered() {
        use sdl3::rect::Rect;
        let rect = |x, y| WindowRect {
            position: Some((x, y)),
            width: 1000,
            height: 600,
        };
        // Two screens, the left one at a negative x, which is how a desk with the primary on the
        // right reports itself.
        let primary = Rect::new(0, 0, 1920, 1080);
        let left = Rect::new(-1920, 0, 1920, 1080);

        assert_eq!(
            reachable_position(rect(200, 100), &[primary]),
            Some((200, 100))
        );
        assert_eq!(
            reachable_position(rect(-1500, 100), &[primary, left]),
            Some((-1500, 100))
        );
        // The left monitor has gone.
        assert_eq!(reachable_position(rect(-1500, 100), &[primary]), None);
        // A title bar with only a sliver on screen cannot be grabbed.
        assert_eq!(reachable_position(rect(1900, 100), &[primary]), None);
        // Above the top edge, where the bar is off screen and the body is not.
        assert_eq!(reachable_position(rect(200, -200), &[primary]), None);
        // Nothing to test against, and nothing saved.
        assert_eq!(reachable_position(rect(200, 100), &[]), None);
        let centered = WindowRect {
            position: None,
            ..rect(0, 0)
        };
        assert_eq!(reachable_position(centered, &[primary]), None);
    }

    #[test]
    fn the_clock_runs_smoothly_through_uneven_reports() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut clock = Clock::default();
        assert_eq!(clock.now_at(1_000_000, true, 100, 0, at(0)), 1_000_000);
        // Frames every 16 ms; the audio reports every 40 ms but 10 ms late every other time.
        let mut last = 1_000_000;
        let mut worst_step = 0;
        for frame in 1..=60u64 {
            let ms = frame * 16;
            let buffer = ms / 40;
            let late = if buffer % 2 == 1 && ms % 40 < 10 {
                1
            } else {
                0
            };
            let reported = 1_000_000 + (buffer - late) * 40_000;
            let shown = clock.now_at(reported, true, 100, 0, at(ms));
            assert!(shown >= last, "never back, frame {frame}");
            // From the second frame after the music first moves: until then it waits.
            if frame > 4 {
                worst_step = worst_step.max((shown - last).abs_diff(16_000));
            }
            last = shown;
        }
        assert!(
            worst_step <= 1_000,
            "steps stay near a frame: worst off by {worst_step} us"
        );
        assert!(
            last.abs_diff(1_000_000 + 960_000) < 40_000,
            "and keep up: {last}"
        );
    }

    #[test]
    fn the_clock_waits_for_the_first_report_after_play() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut clock = Clock::default();
        // Paused long enough at 0 that carrying on would run to the limit.
        assert_eq!(clock.now_at(0, false, 100, 0, at(0)), 0);
        let mut last = 0;
        for frame in 1..=30u64 {
            let ms = 1_000 + frame * 16;
            // The audio reports nothing for the first 300 ms, then moves.
            let reported = if ms < 1_300 { 0 } else { (ms - 1_300) * 1_000 };
            let shown = clock.now_at(reported, true, 100, 0, at(ms));
            assert!(
                shown >= last,
                "never back, frame {frame}: {shown} after {last}"
            );
            assert!(
                shown <= reported + 20_000,
                "never ahead of the music, frame {frame}"
            );
            last = shown;
        }
    }

    #[test]
    fn the_clock_settles_behind_the_reports_by_what_the_sound_lags_without_going_back() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut clock = Clock::default();
        assert_eq!(
            clock.now_at(1_000_000, false, 100, 42_000, at(0)),
            1_000_000
        );
        // Play: the first frame shows where the song stopped, not 42 ms before it.
        assert_eq!(
            clock.now_at(1_000_000, true, 100, 42_000, at(16)),
            1_000_000
        );
        let mut last = 1_000_000;
        for frame in 2..=150u64 {
            let ms = frame * 16;
            // The audio reports every 10 ms from the frame after Play.
            let reported = 1_000_000 + (ms - 16) / 10 * 10_000;
            let shown = clock.now_at(reported, true, 100, 42_000, at(ms));
            assert!(shown >= last, "never back, frame {frame}");
            last = shown;
        }
        let heard = 1_000_000 + (150 * 16 - 16) * 1_000 - 42_000;
        assert!(last.abs_diff(heard) < 10_000, "{last} near {heard}");
        // At half speed the same lag is half as much of the song.
        let mut clock = Clock::default();
        clock.now_at(0, true, 50, 40_000, at(0));
        for frame in 1..=200u64 {
            last = clock.now_at(frame * 8_000, true, 50, 40_000, at(frame * 16));
        }
        assert!(last.abs_diff(200 * 8_000 - 20_000) < 5_000, "{last}");
    }

    #[test]
    fn the_clock_jumps_on_a_seek_and_stops_with_the_song() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut clock = Clock::default();
        clock.now_at(1_000_000, true, 100, 0, at(0));
        assert_eq!(clock.now_at(5_000_000, true, 100, 0, at(16)), 5_000_000);
        assert_eq!(clock.now_at(5_000_000, false, 100, 0, at(32)), 5_000_000);
        // At half speed, time moves half as fast, once the music moves.
        clock.now_at(0, true, 50, 0, at(100));
        assert_eq!(clock.now_at(10_000, true, 50, 0, at(120)), 10_000);
        assert_eq!(clock.now_at(10_000, true, 50, 0, at(160)), 30_000);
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
        assert_eq!(by_channel.played, [false, false], "switches start fresh");
        assert!(by_channel.play_all, "every part falling, as a song opens");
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
        assert!(!loaded.audible(0) && loaded.audible(1) && !loaded.audible(no_part));
        loaded.muted[1] = true;
        assert!(!loaded.audible(1), "muted, though soloed");
        loaded.solo[1] = false;
        assert!(loaded.audible(0) && loaded.audible(no_part));
    }

    #[test]
    fn a_view_saved_puts_every_switch_back() {
        let mut loaded = two_parts();
        loaded.played = vec![true, true];
        loaded.muted[1] = true;
        loaded.solo[0] = true;
        loaded.lanes = 2;
        loaded.lane[1] = 1;
        loaded.drum_muted[DrumTrack::Kick as usize] = true;
        let view = loaded.capture("Hands".into(), LaneGrid::default());
        assert!(view.by_channel, "a loose file's parts are by channel");
        let saved = (
            loaded.played.clone(),
            loaded.muted.clone(),
            loaded.solo.clone(),
            (loaded.lane.clone(), loaded.lanes),
            loaded.drum_muted,
        );
        loaded.reset();
        loaded.toggle_play_all();
        assert_eq!(loaded.apply(&view), 0);
        assert!(!loaded.play_all);
        assert_eq!(
            (
                loaded.played,
                loaded.muted,
                loaded.solo,
                (loaded.lane, loaded.lanes),
                loaded.drum_muted
            ),
            saved
        );
    }

    #[test]
    fn a_view_finds_its_parts_and_leaves_the_others_off() {
        let mut loaded = two_parts();
        loaded.played = vec![false, true];
        loaded.muted[0] = true;
        let mut view = loaded.capture("Second".into(), LaneGrid::default());
        // Saved when the song listed its parts the other way round, and with a part since gone.
        view.parts.reverse();
        view.parts.push(views::PartSetting {
            name: "Flute".into(),
            channels: vec![5],
            played: true,
            muted: false,
            solo: false,
            lane: 0,
            color: None,
        });
        loaded.reset();
        assert!(!loaded.shows(&view));
        assert_eq!(loaded.apply(&view), 1, "one part is not in the song");
        assert_eq!(loaded.played, [false, true]);
        assert_eq!(loaded.muted, [true, false]);
        assert!(
            loaded.shows(&view),
            "a view put back is shown unchanged, whatever it did not find"
        );
        loaded.muted[1] = true;
        assert!(!loaded.shows(&view), "a switch changed since");
        loaded.muted[1] = false;
        assert!(loaded.shows(&view), "and changed back");
        loaded.toggle_play_all();
        assert!(loaded.shows(&view), "Show every part changes no role");
        loaded.toggle_play_all();
        view.parts.clear();
        loaded.apply(&view);
        assert_eq!(
            loaded.played.iter().filter(|&&p| p).count(),
            1,
            "a part is always played"
        );
    }

    #[test]
    fn show_every_part_alone_hides_the_parts_own_lanes_and_keeps_the_roles() {
        let mut loaded = two_parts();
        let played = loaded.played.clone();
        let shown = |loaded: &Loaded| {
            let shown = loaded.shown(
                &Practice::default(),
                None,
                (Scheme::default(), false, false, false, false, true),
                (0, 0),
                false,
                (true, true, false, false),
            );
            (shown.every, shown.played.to_vec())
        };
        assert_eq!(
            loaded.every(),
            Every::Beside,
            "a song opens with every part falling"
        );
        assert_eq!(shown(&loaded), (true, played.clone()), "beside the lanes");
        loaded.set_every(Every::Alone);
        assert_eq!(loaded.every(), Every::Alone);
        assert_eq!(shown(&loaded), (true, Vec::new()), "the every lane alone");
        assert_eq!(loaded.played, played, "the roles are kept");
        loaded.reset();
        assert_eq!(loaded.every(), Every::Beside, "a reset goes back to it");
    }

    #[test]
    fn a_reset_puts_every_part_back_as_it_opened() {
        let mut loaded = two_parts();
        let opened = (
            loaded.played.clone(),
            loaded.muted.clone(),
            loaded.solo.clone(),
            (loaded.lane.clone(), loaded.lanes),
        );
        loaded.played[1] = true;
        loaded.muted[1] = true;
        loaded.solo[0] = true;
        loaded.lanes = 3;
        loaded.lane[1] = 2;
        loaded.drum_muted[DrumTrack::Kick as usize] = true;
        loaded.drum_solo[DrumTrack::Snare as usize] = true;
        loaded.cursor = Some(1);
        loaded.toggle_play_all();
        assert!(!loaded.play_all);
        loaded.reset();
        assert!(loaded.play_all, "every part falls again");
        assert_eq!(loaded.every(), Every::Beside);
        assert_eq!(
            (
                loaded.played,
                loaded.muted,
                loaded.solo,
                (loaded.lane, loaded.lanes)
            ),
            opened
        );
        assert!(!loaded.drum_muted.contains(&true) && !loaded.drum_solo.contains(&true));
        assert_eq!(loaded.cursor, Some(1), "the cursor stays");
    }

    #[test]
    fn a_song_opens_with_no_part_played_and_every_part_falling() {
        let mut loaded = two_parts();
        assert_eq!(loaded.played, [false, false]);
        assert_eq!(loaded.every(), Every::Beside);
        loaded.busiest = 1;
        loaded.set_played(1, true);
        loaded.reset();
        assert_eq!(loaded.played, [false, false], "a reset plays none either");
        assert_eq!(loaded.focus(), 1, "the busiest still has the cursor");
    }

    #[test]
    fn every_part_can_be_taken_off_the_screen() {
        let mut loaded = two_parts();
        loaded.play_parts(&[0]);
        assert_eq!(loaded.played, [true, false]);
        assert!(loaded.set_played(0, false), "the last part played too");
        assert_eq!(loaded.played, [false, false], "the screen shows nothing");
        assert!(loaded.set_played(1, true));
        assert!(loaded.set_played(0, false));
        assert_eq!(loaded.played, [false, true]);
        assert!(!loaded.set_played(2, true), "no such part");
    }

    #[test]
    fn show_every_part_adds_a_lane_and_keeps_the_roles() {
        let mut loaded = two_parts();
        let practice = Practice::default();
        // The parts played, and whether the every lane shows.
        let shown = |l: &Loaded| {
            let shown = l.shown(
                &practice,
                None,
                (Scheme::default(), false, false, false, false, true),
                (0, 0),
                false,
                (false, false, false, false),
            );
            (shown.played.to_vec(), shown.every, shown.lanes)
        };
        // From the first part played, every part not falling.
        loaded.set_every(Every::Off);
        loaded.play_parts(&[0]);
        assert_eq!(shown(&loaded), (vec![true, false], false, 1));
        loaded.toggle_play_all();
        assert_eq!(
            shown(&loaded),
            (vec![true, false], true, 1),
            "a lane of its own, the roles shown on the others"
        );
        // The roles change as usual meanwhile, and stay when it ends.
        assert!(loaded.set_played(1, true));
        assert!(loaded.set_played(0, false));
        assert_eq!(shown(&loaded), (vec![false, true], true, 1));
        loaded.toggle_play_all();
        assert_eq!(shown(&loaded), (vec![false, true], false, 1));
    }

    #[test]
    fn parts_given_at_the_start_are_the_only_ones_played() {
        let mut loaded = two_parts();
        loaded.play_parts(&[1, 7]);
        assert_eq!(loaded.played, [false, true]);
        loaded.play_parts(&[9]);
        assert_eq!(loaded.played, [false, true], "none in the song: unchanged");
    }

    #[test]
    fn a_click_on_a_name_only_moves_the_cursor() {
        let mut loaded = two_parts();
        loaded.play_only(0);
        loaded.pick(1);
        assert_eq!(loaded.cursor, Some(1), "the line is selected");
        assert_eq!(loaded.played, [true, false], "the play stays");
        loaded.pick(5);
        assert_eq!(loaded.cursor, Some(1), "a part past the song is ignored");
    }

    #[test]
    fn the_cursor_goes_to_the_lyrics_line_and_a_part_takes_it_back() {
        let mut loaded = two_parts();
        loaded.pick_lyrics();
        assert!(!loaded.lyrics_cursor, "a song without lyrics has no line");
        let mut song = (*loaded.song).clone();
        song.lyrics = vec![pm_song::LyricLine {
            start_us: 0,
            end_us: 1_000_000,
            syllables: Vec::new(),
            contact_redacted: false,
        }];
        loaded.song = Arc::new(song);
        loaded.cursor = Some(1);
        loaded.pick_lyrics();
        assert!(loaded.lyrics_cursor, "the line is selected");
        assert_eq!(loaded.focus(), 1, "the part in focus stays");
        loaded.pick(0);
        assert!(!loaded.lyrics_cursor, "a part takes the cursor back");
        loaded.pick_lyrics();
        loaded.set_played(1, true);
        assert!(!loaded.lyrics_cursor, "playing a part takes it back too");
        loaded.pick_lyrics();
        loaded.reset();
        assert!(!loaded.lyrics_cursor, "reset puts it back on the parts");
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
    fn a_view_puts_back_the_shape_its_lanes_stood_in() {
        let view = |lanes: u8, row_lanes: u8| views::View {
            name: "View 1".into(),
            by_channel: false,
            lanes,
            row_lanes,
            grid: Vec::new(),
            row_heights: Vec::new(),
            equal_boxes: false,
            lane_names: Vec::new(),
            lane_hidden: Vec::new(),
            lane_types: Vec::new(),
            lane_bass: Vec::new(),
            lane_instruments: Vec::new(),
            parts: Vec::new(),
            lyrics_lane: 0,
            lyrics_place: views::LyricsPlaceSetting::Default,
            drum_muted: Vec::new(),
            drum_solo: Vec::new(),
        };
        // A view saved with the grid puts that shape back.
        let mut saved = view(5, 0);
        saved.grid = vec![3, 2];
        assert_eq!(view_grid(&saved).rows(), [3, 2], "the shape it saved");
        assert!(view_grid(&saved).even(), "its rows evenly tall");
        saved.row_heights = vec![70, 30];
        assert_eq!(
            view_grid(&saved).saved_shares(),
            [70, 30],
            "and as tall as it saved them"
        );
        assert!(!view_grid(&saved).equal());
        saved.equal_boxes = true;
        assert!(view_grid(&saved).equal(), "and its lanes as equal boxes");
        // A view saved before the grid was stands its lanes in the width it saved instead.
        assert_eq!(view_grid(&view(3, 2)).rows(), [2, 1]);
        assert_eq!(view_grid(&view(3, 0)).rows(), [3], "one row");
        assert_eq!(view_grid(&view(9, 0)).rows(), [3, 3, 3]);
        // A shape the picker cannot draw is fitted, whatever the file says.
        assert_eq!(view_grid(&view(9, 7)).rows(), [3, 3, 3]);
        assert_eq!(
            view_grid(&view(9, 1)).rows(),
            [3, 3, 3],
            "nine rows of one is too many"
        );
        // The grid is made to hold the view's own lanes, so the two cannot disagree.
        let mut odd = view(4, 0);
        odd.grid = vec![3, 3, 3];
        assert_eq!(view_grid(&odd).lanes(), 4);
    }

    #[test]
    fn a_lane_chip_steps_through_every_lane_there_is() {
        let mut loaded = two_parts();
        loaded.step_lane(0, false);
        assert_eq!(loaded.lane, [0, 0], "one lane: nowhere to go");
        loaded.lanes = 3;
        loaded.step_lane(0, false);
        assert_eq!(loaded.lane, [1, 0], "the next lane");
        loaded.step_lane(0, false);
        assert_eq!(loaded.lane, [2, 0], "the third lane, empty though it is");
        loaded.step_lane(0, false);
        assert_eq!(loaded.lane, [0, 0], "from the last lane back to the first");
        assert_eq!(loaded.lanes, 3, "a click makes no lane");
        loaded.step_lane(1, true);
        assert_eq!(loaded.lane, [0, 2], "the wheel down steps back");
        loaded.step_lane(5, false);
        assert_eq!(loaded.lane, [0, 2], "no such part: nothing moves");
    }

    #[test]
    fn a_lane_pickers_cell_puts_what_the_chip_stands_for_on_that_lane() {
        let mut loaded = two_parts();
        loaded.lanes = 3;
        loaded.put_on_lane(0, 2);
        assert_eq!(loaded.lane, [2, 0], "straight there, with no step between");
        loaded.put_on_lane(0, 0);
        assert_eq!(loaded.lane, [0, 0], "and straight back");
        loaded.put_on_lane(0, 3);
        assert_eq!(
            loaded.lane,
            [0, 0],
            "a lane there is not: the picker offers none, and nothing moves"
        );
        loaded.put_on_lane(5, 1);
        assert_eq!(loaded.lane, [0, 0], "no such part: nothing moves");
        assert_eq!(loaded.lanes, 3, "a cell makes no lane");
        loaded.put_lyrics_on_lane(2);
        assert_eq!(loaded.lyrics_lane, 2, "the Lyrics line moves the same way");
        loaded.put_lyrics_on_lane(9);
        assert_eq!(loaded.lyrics_lane, 2, "and stays where it is past the last");
    }

    #[test]
    fn the_grid_is_never_smaller_than_the_lanes_in_use() {
        let mut loaded = two_parts();
        assert_eq!(loaded.set_lanes(4, false), Ok(()));
        loaded.lane = vec![3, 0];
        assert_eq!(loaded.lanes_in_use(), 4, "a part stands on lane 4");
        assert!(
            loaded.set_lanes(2, false).is_err(),
            "a smaller grid is refused rather than losing the lane"
        );
        assert_eq!(loaded.lanes, 4, "nothing changed");
        assert_eq!(loaded.set_lanes(9, false), Ok(()), "a bigger one is fine");
        assert_eq!(
            loaded.set_lanes(4, false),
            Ok(()),
            "and back to what is used"
        );
        // A right-click takes them away all the same, moving the parts as Alt+- does.
        assert_eq!(loaded.set_lanes(2, true), Ok(()));
        assert_eq!(loaded.lanes, 2);
        assert!(
            loaded.lane.iter().all(|&lane| lane < loaded.lanes),
            "no part is left past the lanes"
        );
    }

    #[test]
    fn the_lanes_in_use_count_the_lyrics_and_stop_at_the_lanes_there_are() {
        let mut loaded = two_parts();
        assert_eq!(loaded.lanes_in_use(), 1, "everything on the first lane");
        assert_eq!(loaded.set_lanes(4, false), Ok(()));
        loaded.lane = vec![0, 2];
        assert_eq!(loaded.lanes_in_use(), 3);
        loaded.lane = vec![0, 0];
        assert_eq!(
            loaded.lanes_in_use(),
            1,
            "the song of this test has no lyrics, so its lane counts for nothing"
        );
    }

    #[test]
    fn a_part_past_the_lanes_steps_and_rotates_from_the_one_it_falls_on() {
        let mut loaded = two_parts();
        assert_eq!(loaded.set_lanes(4, false), Ok(()));
        loaded.lane = vec![3, 0];
        assert_eq!(loaded.set_lanes(2, true), Ok(()));
        loaded.lane = vec![3, 0];
        loaded.step_lane(0, false);
        assert_eq!(
            loaded.lane[0], 0,
            "it falls on the last lane, so the step is from there"
        );
        loaded.lane = vec![3, 0];
        assert_eq!(loaded.rotate_lanes(false), Ok(()));
        assert_eq!(
            loaded.lane[0], 0,
            "rotating settles it onto the lanes drawn"
        );
    }

    #[test]
    fn shift_right_click_puts_a_part_alone_on_a_new_lane_and_plays_it() {
        let mut loaded = two_parts();
        loaded.play_only(0);
        assert_eq!(loaded.new_lane(1), Ok(()));
        assert_eq!((loaded.lane.as_slice(), loaded.lanes), (&[0, 1][..], 2));
        assert_eq!(loaded.played, [true, true], "only a part played falls");
        loaded.set_played(1, false);
        assert_eq!(
            loaded.new_lane(1),
            Ok(()),
            "alone on the last lane, not played: played"
        );
        assert_eq!((loaded.played[1], loaded.lanes), (true, 2), "no lane made");
        assert!(
            loaded.new_lane(1).is_err(),
            "alone on the last lane already"
        );
        assert_eq!(loaded.new_lane(0), Ok(()));
        assert_eq!(
            (loaded.lane.as_slice(), loaded.lanes),
            (&[2, 1][..], 3),
            "the first lane is left empty"
        );
        assert!(loaded.new_lane(7).is_err(), "no such part");
        loaded.lanes = Screen::MAX_LANES;
        let last = Screen::MAX_LANES - 1;
        loaded.lane = vec![0, last];
        loaded.played = vec![true, true];
        assert!(loaded.new_lane(0).is_err(), "as many lanes as there can be");
        assert_eq!(loaded.lane, [0, last], "and nothing moves");
    }

    #[test]
    fn a_part_played_alone_in_its_lane_leaves_the_other_lanes() {
        let mut loaded = two_parts();
        loaded.set_played(0, true);
        loaded.set_played(1, true);
        loaded.play_alone_in_lane(1);
        assert_eq!(
            loaded.played,
            [false, true],
            "one lane: the other part goes"
        );
        assert_eq!(loaded.cursor, Some(1));
        loaded.lanes = 2;
        loaded.lane = vec![0, 1];
        loaded.set_played(0, true);
        loaded.play_alone_in_lane(1);
        assert_eq!(loaded.played, [true, true], "a part on another lane stays");
        loaded.lane = vec![1, 1];
        loaded.set_played(1, false);
        loaded.play_alone_in_lane(1);
        assert_eq!(
            loaded.played,
            [false, true],
            "not played: played, the other taken off"
        );
        loaded.play_alone_in_lane(7);
        assert_eq!(
            loaded.played,
            [false, true],
            "no such part: nothing changes"
        );
    }

    #[test]
    fn a_new_lane_is_the_last_one_when_no_part_is_played_there() {
        let mut loaded = two_parts();
        loaded.lanes = 3;
        loaded.lane = vec![0, 2];
        loaded.played = vec![true, false];
        assert_eq!(loaded.new_lane(0), Ok(()));
        assert_eq!(
            (loaded.lane.as_slice(), loaded.lanes),
            (&[2, 2][..], 3),
            "onto the last lane, as its only part is not played"
        );
        assert!(loaded.played[0]);
        // The last lane has a part played on it: a lane is made.
        loaded.set_played(1, true);
        loaded.lane = vec![0, 2];
        assert_eq!(loaded.new_lane(0), Ok(()));
        assert_eq!((loaded.lane.as_slice(), loaded.lanes), (&[3, 2][..], 4));
    }

    #[test]
    fn a_part_put_on_a_new_lane_in_show_every_part_is_played() {
        // From the first part played, every part falling.
        let first_played = || {
            let mut loaded = two_parts();
            loaded.play_parts(&[0]);
            loaded
        };
        let mut loaded = first_played();
        assert!(loaded.play_all);
        assert_eq!(loaded.new_lane(1), Ok(()));
        loaded.toggle_play_all();
        assert_eq!(loaded.played, [true, true], "played after it ends too");
        // Alone on the last lane and falling only because every part does: played, not refused.
        let mut loaded = first_played();
        loaded.lanes = 2;
        loaded.lane = vec![0, 1];
        assert_eq!(loaded.new_lane(1), Ok(()));
        assert_eq!(loaded.lanes, 2, "no lane made");
        loaded.toggle_play_all();
        assert_eq!(loaded.played, [true, true]);
    }

    #[test]
    fn fewer_lanes_takes_the_rightmost_empty_one_or_merges_the_last() {
        let mut loaded = two_parts();
        assert!(loaded.remove_lane().is_err(), "one lane at least");
        // Four lanes, parts on the first and the third: the fourth goes, then the second.
        loaded.lanes = 4;
        loaded.lane = vec![0, 2];
        assert_eq!(loaded.remove_lane(), Ok(()));
        assert_eq!((loaded.lane.as_slice(), loaded.lanes), (&[0, 2][..], 3));
        assert_eq!(loaded.remove_lane(), Ok(()));
        assert_eq!(
            (loaded.lane.as_slice(), loaded.lanes),
            (&[0, 1][..], 2),
            "the empty second closes up"
        );
        assert_eq!(loaded.remove_lane(), Ok(()));
        assert_eq!(
            (loaded.lane.as_slice(), loaded.lanes),
            (&[0, 0][..], 1),
            "none empty: the last joins the one before"
        );
        // An empty first lane goes too, the rest moving left.
        loaded.lanes = 3;
        loaded.lane = vec![1, 2];
        assert_eq!(loaded.remove_lane(), Ok(()));
        assert_eq!((loaded.lane.as_slice(), loaded.lanes), (&[0, 1][..], 2));
        assert_eq!(loaded.add_lane(), Ok(()));
        assert_eq!(loaded.lanes, 3, "more lanes: an empty one at the right");
    }

    #[test]
    fn the_lyrics_line_moves_among_the_lanes_and_keeps_one_of_its_own() {
        let mut loaded = two_parts();
        let mut song = (*loaded.song).clone();
        song.lyrics = vec![pm_song::LyricLine {
            start_us: 1_000_000,
            end_us: 3_000_000,
            syllables: vec![pm_song::Syllable {
                text: "La".into(),
                start_us: 1_000_000,
                end_us: 1_500_000,
            }],
            contact_redacted: false,
        }];
        loaded.song = Arc::new(song);
        // The light: lit while the syllable is sung, not before or in the line's rest.
        assert!(!loaded.singing(500_000));
        assert!(loaded.singing(1_200_000));
        assert!(!loaded.singing(2_000_000));
        loaded.play_only(0);
        // One lane: a lane of their own is made, right of the part's.
        assert_eq!(loaded.lyrics_new_lane(), Ok(()));
        assert_eq!((loaded.lanes, loaded.lyrics_lane), (2, 1));
        // Already alone on the last: no lane more.
        assert_eq!(loaded.lyrics_new_lane(), Ok(()));
        assert_eq!(loaded.lanes, 2);
        // The chip steps round the lanes.
        loaded.step_lyrics_lane();
        assert_eq!(loaded.lyrics_lane, 0);
        loaded.step_lyrics_lane();
        assert_eq!(loaded.lyrics_lane, 1);
        // Rotating takes them along.
        assert_eq!(loaded.rotate_lanes(false), Ok(()));
        assert_eq!((loaded.lane[0], loaded.lyrics_lane), (1, 0));
        assert_eq!(loaded.rotate_lanes(true), Ok(()));
        // A third lane, empty, goes before theirs; then theirs joins the one before it.
        assert_eq!(loaded.add_lane(), Ok(()));
        assert_eq!(loaded.remove_lane(), Ok(()));
        assert_eq!((loaded.lanes, loaded.lyrics_lane), (2, 1));
        assert_eq!(loaded.remove_lane(), Ok(()));
        assert_eq!((loaded.lanes, loaded.lyrics_lane), (1, 0));
        // A view keeps their lane.
        assert_eq!(loaded.lyrics_new_lane(), Ok(()));
        let view = loaded.capture("Words".into(), LaneGrid::default());
        assert_eq!(view.lyrics_lane, 1);
        loaded.reset();
        assert_eq!(loaded.lyrics_lane, 0, "reset puts them back on the first");
        loaded.apply(&view);
        assert_eq!((loaded.lanes, loaded.lyrics_lane), (2, 1));
        assert!(loaded.shows(&view));
    }

    #[test]
    fn a_lane_taken_away_gives_its_name_to_the_next_lane_added() {
        let mut loaded = two_parts();
        loaded.name_lane(0, " Melody ");
        assert_eq!(loaded.lane_name(0), "Melody", "trimmed");
        assert_eq!(loaded.add_lane(), Ok(()));
        assert_eq!(loaded.add_lane(), Ok(()));
        loaded.name_lane(1, "Left hand");
        loaded.name_lane(2, "Bass");
        loaded.lane = vec![0, 1];
        // The third is empty and goes, then the second, whose part joins the first.
        assert_eq!(loaded.remove_lane(), Ok(()));
        assert_eq!(loaded.remove_lane(), Ok(()));
        assert_eq!(loaded.current_lane_names(), ["Melody"]);
        assert_eq!(loaded.add_lane(), Ok(()));
        assert_eq!(
            loaded.lane_name(1),
            "Left hand",
            "the last taken away comes back first"
        );
        assert_eq!(loaded.add_lane(), Ok(()));
        assert_eq!(loaded.lane_name(2), "Bass");
        assert_eq!(loaded.add_lane(), Ok(()));
        assert_eq!(loaded.lane_name(3), "", "none left to give back");
        loaded.name_lane(9, "Nowhere");
        assert_eq!(loaded.current_lane_names().len(), 4, "no lane 10 to name");
        loaded.reset();
        assert_eq!(loaded.current_lane_names(), [""], "reset forgets them");
        assert_eq!(loaded.add_lane(), Ok(()));
        assert_eq!(loaded.lane_name(1), "");
    }

    #[test]
    fn a_name_moves_with_its_lane_and_a_view_keeps_it() {
        let mut loaded = two_parts();
        loaded.lanes = 3;
        loaded.lane = vec![0, 2];
        loaded.name_lane(0, "Right");
        loaded.name_lane(2, "Left");
        assert_eq!(loaded.rotate_lanes(false), Ok(()));
        assert_eq!(loaded.current_lane_names(), ["Left", "Right", ""]);
        let view = loaded.capture("Hands".into(), LaneGrid::default());
        assert_eq!(view.lane_names, ["Left", "Right", ""]);
        loaded.name_lane(0, "Other");
        assert!(!loaded.shows(&view), "a name changed since");
        loaded.reset();
        loaded.apply(&view);
        assert_eq!(loaded.current_lane_names(), ["Left", "Right", ""]);
        assert!(loaded.shows(&view));
        loaded.reset();
        assert!(
            loaded
                .capture("Plain".into(), LaneGrid::default())
                .lane_names
                .is_empty(),
            "no names: none saved"
        );
    }

    #[test]
    fn rotating_the_lanes_moves_every_part_one_lane_round() {
        let mut loaded = two_parts();
        assert!(
            loaded.rotate_lanes(false).is_err(),
            "one lane: nothing to rotate"
        );
        // Three lanes, the parts on the first and the third, the second empty.
        loaded.lanes = 3;
        loaded.lane = vec![0, 2];
        assert_eq!(loaded.rotate_lanes(false), Ok(()));
        assert_eq!(
            (loaded.lane.as_slice(), loaded.lanes),
            (&[1, 0][..], 3),
            "1 to 2, 3 to 1, and the empty lane moves to 3"
        );
        assert_eq!(loaded.rotate_lanes(true), Ok(()));
        assert_eq!(loaded.lane, [0, 2], "back undoes it");
        assert_eq!(loaded.rotate_lanes(true), Ok(()));
        assert_eq!(loaded.lane, [2, 1], "1 to 3, 3 to 2");
    }

    #[test]
    fn the_command_line_places_parts_on_lanes() {
        let mut loaded = two_parts();
        loaded.place_lanes(1, &[(1, 2)], None);
        assert_eq!((loaded.lane.as_slice(), loaded.lanes), (&[0, 2][..], 3));
        let mut loaded = two_parts();
        loaded.place_lanes(4, &[(0, 1), (9, 3)], None);
        assert_eq!(
            (loaded.lane.as_slice(), loaded.lanes),
            (&[1, 0][..], 4),
            "a part past the list is left out"
        );
        let mut loaded = two_parts();
        loaded.place_lanes(1, &[], Some(2));
        assert_eq!(
            (loaded.lanes, loaded.lyrics_lane),
            (3, 2),
            "the lyrics' lane counts"
        );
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
            (Scheme::default(), false, false, false, false, true),
            (0, 0),
            false,
            (true, true, false, false),
        );
        assert!(shown.muted_tracks[kick] && !shown.muted_tracks[snare]);
        assert!(shown.solo_tracks[snare]);
    }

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
    fn part_color_overrides_save_in_a_view_and_reset() {
        let mut loaded = two_parts();
        loaded.played[0] = true;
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
        let view = loaded.capture("Colored".into(), LaneGrid::default());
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
    fn ctrl_tab_clears_panels_and_all_parts_and_restores_them() {
        let mut saved = None;

        // With nothing open and nothing saved, Ctrl+Tab falls back to Tab (opens Parts).
        assert_eq!(
            ClearedStage::step(&mut saved, None, Every::Off, false),
            StageToggle::OpenParts
        );
        assert_eq!(saved, None);

        // With Parts and All parts open, Ctrl+Tab clears both and saves them.
        assert_eq!(
            ClearedStage::step(&mut saved, Some(PanelId::Parts), Every::Beside, true),
            StageToggle::Clear
        );
        assert_eq!(
            saved,
            Some(ClearedStage {
                panel: Some(PanelId::Parts),
                every: Every::Beside,
                every_colors: true,
            })
        );

        // Pressing Ctrl+Tab again with nothing open restores what was closed.
        assert_eq!(
            ClearedStage::step(&mut saved, None, Every::Off, false),
            StageToggle::Restore(ClearedStage {
                panel: Some(PanelId::Parts),
                every: Every::Beside,
                every_colors: true,
            })
        );
        assert_eq!(saved, None);

        // Works for any right panel (e.g. Settings) or All parts alone.
        assert_eq!(
            ClearedStage::step(&mut saved, Some(PanelId::Settings), Every::Off, false),
            StageToggle::Clear
        );
        assert_eq!(
            ClearedStage::step(&mut saved, None, Every::Off, false),
            StageToggle::Restore(ClearedStage {
                panel: Some(PanelId::Settings),
                every: Every::Off,
                every_colors: false,
            })
        );

        assert_eq!(
            ClearedStage::step(&mut saved, None, Every::Alone, true),
            StageToggle::Clear
        );
        assert_eq!(
            ClearedStage::step(&mut saved, None, Every::Off, false),
            StageToggle::Restore(ClearedStage {
                panel: None,
                every: Every::Alone,
                every_colors: true,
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
    fn lane_mute_solo_and_hide_operate_per_lane_and_save_in_views() {
        let song = Song::default();
        let parts = Parts::new(
            &song,
            vec![
                pm_song::Part {
                    name: "Piano".into(),
                    program: Some(0),
                    selectors: vec![],
                },
                pm_song::Part {
                    name: "Organ".into(),
                    program: Some(16),
                    selectors: vec![],
                },
                pm_song::Part {
                    name: "Bass".into(),
                    program: Some(33),
                    selectors: vec![],
                },
            ],
        );
        let mut loaded = Loaded::new(song, parts);
        loaded.set_lanes(2, false).unwrap();
        loaded.played = vec![true, true, true];
        loaded.lane = vec![0, 0, 1];

        assert_eq!(loaded.lane_parts(0), vec![0, 1]);
        assert_eq!(loaded.lane_parts(1), vec![2]);

        // Mute lane 0: mutes Piano and Organ, leaves Bass alone.
        loaded.toggle_lane_mute(0);
        assert_eq!(loaded.muted, [true, true, false]);
        assert!(loaded.lane_muted(0));
        assert!(!loaded.lane_muted(1));
        loaded.toggle_lane_mute(0);
        assert_eq!(loaded.muted, [false, false, false]);

        // Solo lane 0: solos Piano and Organ, leaves Bass alone.
        loaded.toggle_lane_solo(0);
        assert_eq!(loaded.solo, [true, true, false]);
        assert!(loaded.lane_solo(0));
        assert!(!loaded.lane_solo(1));
        loaded.toggle_lane_solo(0);
        assert_eq!(loaded.solo, [false, false, false]);

        // Hide lane 1 without deleting it: keeps parts and lane count, rotates with lanes.
        loaded.toggle_lane_hidden(1);
        assert_eq!(loaded.lanes, 2);
        assert!(!loaded.lane_is_hidden(0));
        assert!(loaded.lane_is_hidden(1));
        assert_eq!(loaded.lane_parts(1), vec![2]);

        // Save and restore in a View.
        let view = loaded.capture("Hidden Col 2".into(), LaneGrid::of(2, 0));
        assert_eq!(view.lane_hidden, vec![false, true]);
        loaded.toggle_lane_hidden(1);
        assert!(!loaded.shows(&view));
        loaded.apply(&view);
        assert!(loaded.shows(&view));
        assert!(loaded.lane_is_hidden(1));

        // Rotating lanes carries the hidden flag with its lane.
        loaded.rotate_lanes(false).unwrap();
        assert!(loaded.lane_is_hidden(0));
        assert!(!loaded.lane_is_hidden(1));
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
}
