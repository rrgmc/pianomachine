//! The panels that open at the side of the song: Practice, View and Settings. (The Parts panel is
//! [`crate::parts`].)
//!
//! Each is a header (its name, and a button that closes it) over groups of rows: a row's words at
//! the left, a smaller line under them when they need explaining, and what changes it at the right
//! (a switch, a stepper, a choice of several or a button). A panel taller than the window scrolls.
//!
//! The View and Settings panels' groups are [`PanelSection`]s: each headed by its name and what it
//! holds, and folded to that heading with a click on it. A button in the panel's header folds or
//! unfolds them all.
//!
//! [`SidePanelLayout::new`] lays a panel out with no drawing, so a click is found from the layout
//! that draws it. Every word is this crate's, but what the app knows (the bank, the ports, the
//! language) arrives worded.

use sdl3::render::{FRect, WindowCanvas};
use sm_locale::Catalog;

use crate::color::Scheme;
use crate::controls::{ControlHit, Controls, WaitChord, WaitDoubles, WaitOctaves};
use crate::described::{
    DescribedControl, DescribedGroup, DescribedRow, DescribedSection, PanelDescription,
};
use crate::frame::{PanelId, clock};
use crate::lane::Letter;
use crate::lyrics::LyricChords;
use crate::roll_chords::RollChords;
use crate::sheet::SheetSize;
use crate::staff_roll::StaffLine;
use crate::text::Text;
use crate::ui::{self, Align, Glyph, Kind, Layer, Scale, SidePanel, Size, Style, theme};

/// Where the lyrics' strip sits: at the top of the stage, or at the bottom.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LyricsPosition {
    /// Above the falling notes.
    #[default]
    Top,
    /// Below the falling notes, over or beside the bar.
    Bottom,
}

impl LyricsPosition {
    /// Every choice, in the order the View panel offers them.
    pub const ALL: [LyricsPosition; 2] = [LyricsPosition::Top, LyricsPosition::Bottom];

    /// The choice's name in `settings.json`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            LyricsPosition::Top => "top",
            LyricsPosition::Bottom => "bottom",
        }
    }

    /// The choice named `name`, as [`LyricsPosition::name`] gives it.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.name() == name)
    }

    /// The key of the words for the choice.
    fn key(self) -> &'static str {
        match self {
            LyricsPosition::Top => "panel-lyrics-top",
            LyricsPosition::Bottom => "panel-lyrics-bottom",
        }
    }
}

/// When the app keeps the screen from sleeping.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ScreenOn {
    /// Never: the device sleeps as it is set to.
    Never,
    /// While a song plays.
    #[default]
    Playing,
    /// The whole time the app is open.
    Always,
}

impl ScreenOn {
    /// Every choice, in the order Settings shows them.
    pub const ALL: [ScreenOn; 3] = [ScreenOn::Never, ScreenOn::Playing, ScreenOn::Always];

    /// The choice's name in `settings.json`.
    pub fn name(self) -> &'static str {
        match self {
            ScreenOn::Never => "never",
            ScreenOn::Playing => "playing",
            ScreenOn::Always => "always",
        }
    }

    /// The choice named `name`, as [`ScreenOn::name`] gives it.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.name() == name)
    }

    /// Whether the screen is kept on, with a song `playing` or not.
    pub fn keeps_on(self, playing: bool) -> bool {
        match self {
            ScreenOn::Never => false,
            ScreenOn::Playing => playing,
            ScreenOn::Always => true,
        }
    }

    /// The key of the words for the choice.
    fn key(self) -> &'static str {
        match self {
            ScreenOn::Never => "panel-screen-on-never",
            ScreenOn::Playing => "panel-screen-on-playing",
            ScreenOn::Always => "panel-screen-on-always",
        }
    }
}

/// Who the app's API listens to: *Playing from outside* in Settings.
///
/// Off, programs on this device only (the Package Builder's ▶), or the home network too, behind
/// the code the app shows. See `The app has an API on the home network` in
/// `docs/decisions/interface.md`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Listening {
    /// Not at all: no socket is open.
    #[default]
    Off,
    /// Programs on this device, on the loopback address.
    ThisDevice,
    /// The home network too, every request from it with the code.
    HomeNetwork,
}

impl Listening {
    /// Every choice, in the order Settings shows them.
    pub const ALL: [Listening; 3] = [
        Listening::Off,
        Listening::ThisDevice,
        Listening::HomeNetwork,
    ];

    /// The choice's name in `settings.json` and in the API.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Listening::Off => "off",
            Listening::ThisDevice => "this-device",
            Listening::HomeNetwork => "home-network",
        }
    }

    /// The choice named `name`, as [`Listening::name`] gives it.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| l.name() == name)
    }

    /// The key of the words for the choice.
    fn key(self) -> &'static str {
        match self {
            Listening::Off => "panel-api-off",
            Listening::ThisDevice => "panel-api-this-device",
            Listening::HomeNetwork => "panel-api-home-network",
        }
    }
}

/// The *Playing from outside* rows, as the Settings panel shows them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ApiRows {
    /// Who the API listens to.
    pub listening: Listening,
    /// The page's address on the home network, while the app listens there: the row that shows
    /// it with its QR code and the code.
    pub address: Option<String>,
}

/// A foldable section of the View or Settings panel: a group of related rows under a heading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelSection {
    /// The lyrics, and the chords over them.
    Lyrics,
    /// How the falling notes are drawn: names, colors, strength.
    Notes,
    /// The chords on the lanes, and the chord played on a MIDI instrument.
    Chords,
    /// The keys under the notes, and the player's own keyboard.
    Keyboard,
    /// The lanes and the grid: guide lines, the all-parts grid, the drum pads, the timeline.
    Lanes,
    /// The sound bank, and the notes' timing against it.
    Sound,
    /// The song sent to a MIDI instrument.
    MidiOut,
    /// A MIDI instrument played along.
    MidiIn,
    /// The language, and the instrument names.
    Language,
    /// What is left: the screen kept on, the views folder, the control API.
    General,
    /// Looking for a newer release: on its own or now, and this build's version.
    Updates,
    /// What the app carries: the sample songs, what others made, and where its privacy policy is.
    About,
}

impl PanelSection {
    /// Every section, in the order the panels show them.
    pub const ALL: [PanelSection; 12] = [
        PanelSection::Lyrics,
        PanelSection::Notes,
        PanelSection::Chords,
        PanelSection::Keyboard,
        PanelSection::Lanes,
        PanelSection::Sound,
        PanelSection::MidiOut,
        PanelSection::MidiIn,
        PanelSection::Language,
        PanelSection::General,
        PanelSection::Updates,
        PanelSection::About,
    ];

    /// The section's name in `settings.json`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            PanelSection::Lyrics => "lyrics",
            PanelSection::Notes => "notes",
            PanelSection::Chords => "chords",
            PanelSection::Keyboard => "keyboard",
            PanelSection::Lanes => "lanes",
            PanelSection::Sound => "sound",
            PanelSection::MidiOut => "midi-out",
            PanelSection::MidiIn => "midi-in",
            PanelSection::Language => "language",
            PanelSection::General => "general",
            PanelSection::Updates => "updates",
            PanelSection::About => "about",
        }
    }

    /// The section named `name`, as [`PanelSection::name`] gives it.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.name() == name)
    }

    /// The panel the section is in.
    #[must_use]
    pub fn panel(self) -> PanelId {
        match self {
            PanelSection::Lyrics
            | PanelSection::Notes
            | PanelSection::Chords
            | PanelSection::Keyboard
            | PanelSection::Lanes => PanelId::View,
            PanelSection::Sound
            | PanelSection::MidiOut
            | PanelSection::MidiIn
            | PanelSection::Language
            | PanelSection::General
            | PanelSection::Updates
            | PanelSection::About => PanelId::Settings,
        }
    }

    /// The keys of the section's heading and of what it holds, said under it.
    fn keys(self) -> (&'static str, &'static str) {
        match self {
            PanelSection::Lyrics => ("panel-section-lyrics", "panel-section-lyrics-hint"),
            PanelSection::Notes => ("panel-section-notes", "panel-section-notes-hint"),
            PanelSection::Chords => ("panel-section-chords", "panel-section-chords-hint"),
            PanelSection::Keyboard => ("panel-section-keyboard", "panel-section-keyboard-hint"),
            PanelSection::Lanes => ("panel-section-lanes", "panel-section-lanes-hint"),
            PanelSection::Sound => ("panel-section-sound", "panel-section-sound-hint"),
            PanelSection::MidiOut => ("panel-section-midi-out", "panel-section-midi-out-hint"),
            PanelSection::MidiIn => ("panel-section-midi-in", "panel-section-midi-in-hint"),
            PanelSection::Language => ("panel-section-language", "panel-section-language-hint"),
            PanelSection::General => ("panel-section-general", "panel-section-general-hint"),
            PanelSection::Updates => ("panel-section-updates", "panel-section-updates-hint"),
            PanelSection::About => ("panel-section-about", "panel-section-about-hint"),
        }
    }
}

/// What a click on a panel hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SideHit {
    /// The header's close button.
    Close,
    /// A section's heading: folds the section, or unfolds it.
    Fold(PanelSection),
    /// The header's fold button: folds every section of the panel (`true`), or unfolds them all.
    FoldAll(bool),
    /// A practice aid or a display switch, as its key does it.
    Control(ControlHit),
    /// The click louder (`true`) or quieter, as `]` and `[`.
    ClickVolume(bool),
    /// In which octaves wait mode takes a note awaited.
    WaitOctaves(WaitOctaves),
    /// How long apart wait mode takes the keys of one chord.
    WaitChord(WaitChord),
    /// Which keys of a note doubled in a chord wait mode goes on without.
    WaitDoubles(WaitDoubles),
    /// The lane wait mode waits on.
    WaitLane(Letter),
    /// Wait mode waits for both hands, on two lanes, or for one.
    BothHands,
    /// The second lane wait mode waits on, for both hands.
    SecondWaitLane(Letter),
    /// Whether the lyrics above the notes take two lines, one above the other, instead of one.
    LyricsTwoLines,
    /// Where the lyrics' strip sits: at the top or at the bottom.
    LyricsPosition(LyricsPosition),
    /// How large the letters of a chord sheet are.
    SheetSize(SheetSize),
    /// The chord that last reached the keys named or not.
    LastChord,
    /// The hit line above the keys on or off.
    HitLine,
    /// Where the play line stands on a staff lane.
    StaffLine(StaffLine),
    /// All parts, alone, as a grid of a box per kind of instrument, or as one lane.
    EveryGrid,
    /// The grid's boxes falling as fast as the whole stage, or each at the whole lookahead.
    GridSpeed,
    /// The drums in the grid as a box of their own, their hits falling, or as a row of pads.
    GridDrums,
    /// Combined timeline of the parts on the lanes under the seek bar, on or off.
    SeekTimeline,
    /// The chord played on a MIDI instrument named or not.
    PlayedChord,
    /// The split that says which keys are the left hand, up (`true`) or down a semitone.
    ChordSplit(bool),
    /// The band of the player's own keyboard across the foot of the screen, on or off.
    InputKeyboard,
    /// That keyboard a size larger (`true`) or smaller.
    InputSize(bool),
    /// The falling notes a step later (`true`) or earlier against the sound.
    NoteTiming(bool),
    /// When the screen is kept from sleeping.
    ScreenOn(ScreenOn),
    /// The chords the lanes show.
    RollChords(RollChords),
    /// The chords drawn over the lyrics.
    LyricChords(LyricChords),
    /// The color guide, opened over the screen.
    ColorGuide,
    /// The list of MIDI outputs.
    MidiOut,
    /// The list of MIDI inputs.
    MidiIn,
    /// Line `n` of the list of MIDI outputs, chosen without opening it: what a client of the API
    /// sets *MIDI out* with ([`crate::PanelDescription::offer_choice`]); never drawn.
    MidiOutLine(u8),
    /// Line `n` of the list of MIDI inputs, as [`SideHit::MidiOutLine`].
    MidiInLine(u8),
    /// MIDI thru on or off.
    Thru,
    /// Thinning on or off.
    Thin,
    /// The song sent to the port louder (`true`) or quieter.
    MidiLevel(bool),
    /// The list of languages.
    Language,
    /// A language chosen without opening the list, `None` the system's: what a client of the API
    /// sets the language with; never drawn.
    SetLanguage(Option<sm_locale::Locale>),
    /// The instrument names translated (`true`) or in English.
    InstrumentNames(bool),
    /// Ask for another views folder.
    ViewsFolder,
    /// Who the API listens to.
    Listening(Listening),
    /// The card with the page's address, its QR code and the code.
    ApiCard,
    /// The list of the song libraries on the home network, to choose one or stop using it.
    SongLibrary,
    /// Show the system's Bluetooth MIDI pairing.
    Bluetooth,
    /// Download the recommended bank.
    DownloadBank,
    /// Ask for a sound bank file.
    ChooseBank,
    /// Forget the bank file chosen: the recommended bank, or the bundled one.
    DefaultBank,
    /// Looking for a newer release on its own, on or off.
    UpdatesAuto,
    /// Look for a newer release now.
    CheckUpdates,
    /// Open the Licenses page.
    Licenses,
    /// Open the privacy policy in the browser.
    PrivacyPolicy,
    /// Take the sample songs away.
    RemoveSamples,
}

/// What the Settings panel offers to do with the sound bank.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BankChoices {
    /// The recommended bank to download, worded with its size; `None` when it is on the device,
    /// downloading, or cannot be.
    pub download: Option<String>,
    /// Whether a bank file can be chosen: not where the system has no file dialog.
    pub choose: bool,
    /// Whether a bank file is chosen, which Default forgets.
    pub chosen: bool,
}

/// The MIDI settings, as the Settings panel shows them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MidiSettings {
    /// The output chosen, by name; `None` for the built-in synthesizer.
    pub output: Option<String>,
    /// The input chosen; `None` for none.
    pub input: Option<String>,
    /// Whether what comes in is played out.
    pub thru: bool,
    /// Whether fewer messages are sent, for a slow link.
    pub thin: bool,
    /// MIDI in's channels, worded; `None` for all of them.
    pub channels: Option<String>,
    /// How loud the song is sent to the output, in percent of what it says.
    pub level: u16,
    /// Whether Bluetooth MIDI can be paired from here, as on an iPad.
    pub bluetooth: bool,
}

impl Default for MidiSettings {
    fn default() -> Self {
        Self {
            output: None,
            input: None,
            thru: false,
            thin: false,
            channels: None,
            level: FULL_LEVEL,
            bluetooth: false,
        }
    }
}

/// The Updates rows, as the Settings panel shows them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpdateRows {
    /// Whether the app looks for a newer release on its own.
    pub auto: bool,
    /// This build's version, and whether a look is running, worded: under Check now.
    pub status: String,
}

/// The MIDI level that sends the song as it is, in percent (`pm_midi::LEVEL_FULL`, which this
/// crate does not depend on).
const FULL_LEVEL: u16 = 100;

/// What the panels show beyond [`Controls`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PanelState {
    /// The practice aids and the display's switches.
    pub controls: Controls,
    /// The click's volume, in percent.
    pub click_volume: u16,
    /// Whether the lyrics above the notes take two lines, one above the other, instead of one.
    pub lyrics_two_lines: bool,
    /// Where the lyrics' strip sits; `None` where the screen always puts them in one place.
    pub lyrics_position: Option<LyricsPosition>,
    /// How large the letters of a chord sheet are.
    pub sheet_size: SheetSize,
    /// Whether the chord that last reached the keys is named.
    pub last_chord: bool,
    /// Whether the song has a chord part, so the lyrics can show its chords. The chord part itself
    /// is chosen on the Parts panel.
    pub has_chord_part: bool,
    /// Whether the View panel offers the color guide.
    pub color_guide: bool,
    /// Whether a packaged song's parts are by channel rather than as its package curated them;
    /// `None` for a loose file, which has nothing to switch, and leaves the row out.
    pub by_channel: Option<bool>,
    /// Whether notes are played as they cross a line above the keys.
    pub hit_line: bool,
    /// Where the play line stands on a staff lane.
    pub staff_line: StaffLine,
    /// Whether All parts, alone, is a grid of a box per kind of instrument.
    pub every_grid: bool,
    /// Whether the grid's boxes fall as fast as the whole stage.
    pub grid_speed: bool,
    /// Whether the drums are a box of their own in the grid, rather than a row of pads.
    pub grid_drums: bool,
    /// Whether the combined timeline of the parts on the lanes is shown under the seek bar.
    pub seek_timeline: bool,
    /// Whether the chord held on a MIDI instrument is named above the keys, and the split that
    /// says which keys are the left hand, by its name (`C4`). `None` for a build without MIDI,
    /// which has no instrument to hold a chord on.
    pub played_chord: Option<(bool, String)>,
    /// Whether the player's own keyboard is drawn as a band across the foot of the screen, and
    /// what it is set to, said in full (`61 keys, C2 to C7`). `None` for a build without MIDI,
    /// which has no instrument of the player's to draw.
    pub input_keyboard: Option<(bool, String)>,
    /// The bank playing, by name.
    pub bank: String,
    /// How much later than the sound the falling notes land, in milliseconds.
    pub note_timing_ms: i16,
    /// How the recommended bank's download is going, while it downloads.
    pub bank_status: Option<String>,
    /// What can be done with the bank.
    pub bank_choices: BankChoices,
    /// The MIDI settings; `None` for a build without MIDI.
    pub midi: Option<MidiSettings>,
    /// The language the app speaks, by its own name.
    pub language: String,
    /// Whether the instrument names are translated.
    pub translate_instruments: bool,
    /// The views folder, shortened; `None` when this run keeps no views.
    pub views_folder: Option<String>,
    /// Whether the views folder can be changed; not on a tablet or a phone, whose app keeps its
    /// files in its own folder.
    pub views_folder_choice: bool,
    /// When the screen is kept from sleeping; `None` where there is no choice of it (a computer).
    pub screen_on: Option<ScreenOn>,
    /// Who the API listens to, and where the home network reaches it; `None` leaves the rows out.
    pub api: Option<ApiRows>,
    /// The song library whose packages the song list shows beside the device's own, by name;
    /// `None` with none chosen. Shown with the API's rows, as the admin page also chooses it;
    /// its Change opens the list of those on the home network.
    pub song_library: Option<String>,
    /// Looking for a newer release; `None` leaves its rows out.
    pub updates: Option<UpdateRows>,
    /// Whether the privacy policy has a row: in a copy from an app store, which asks for one.
    pub privacy: bool,
    /// Whether the sample songs the app carries are installed, and have a row that takes them away.
    pub samples: bool,
    /// The sections folded to their heading; every other is open.
    pub folded: Vec<PanelSection>,
    /// The lanes wait mode can wait on, by their letter's place, as their hourglasses show them:
    /// `Some(true)` the wait lane, `Some(false)` one that can be, `None` one that cannot or is
    /// not there. Empty while wait mode is off. With both hands, two are the wait lane.
    pub wait_lanes: Vec<Option<bool>>,
    /// Whether wait mode waits for both hands, on two lanes.
    pub both_hands: bool,
    /// The second lane wait mode waits on, with both hands, while there is one.
    pub second_wait: Option<Letter>,
}

/// A piece of a panel shown on its own: a compact screen's panels, one at a time over the notes,
/// each the whole layout's rows for what its menu item names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sheet {
    /// The speed, and the loop: the Practice panel's.
    SpeedLoop,
    /// The transpose: the Practice panel's.
    Transpose,
    /// The metronome, the count-in and their clicks' volume: the Practice panel's.
    Metronome,
    /// What the screen shows: the View panel's sections.
    View,
    /// The bank, the notes' timing, and MIDI out and in: the Settings panel's.
    Sound,
    /// The app's language and instrument names: the Settings panel's Language section.
    Language,
    /// Looking for a newer release: the Settings panel's Updates section.
    Updates,
    /// The sample songs, the licenses and the privacy policy: the Settings panel's About section.
    About,
}

impl Sheet {
    /// Every sheet, in the order the compact menu lists them.
    pub const ALL: [Self; 8] = [
        Self::SpeedLoop,
        Self::Transpose,
        Self::Metronome,
        Self::View,
        Self::Sound,
        Self::Language,
        Self::Updates,
        Self::About,
    ];

    /// The widest a sheet gets, in points: a phone's screen in portrait, and on a wider one room
    /// left beside it for the notes.
    pub const MOST_PT: f32 = 440.0;

    /// The panel it is a piece of: Practice's speed and loop, transpose and metronome; the View
    /// panel whole; Settings' sound and MIDI, language, updates and
    /// about.
    #[must_use]
    pub fn panel(self) -> PanelId {
        match self {
            Self::SpeedLoop | Self::Transpose | Self::Metronome => PanelId::Practice,
            Self::View => PanelId::View,
            Self::Sound | Self::Language | Self::Updates | Self::About => PanelId::Settings,
        }
    }

    /// Lays out its rows.
    pub(crate) fn lay_out(self, rows: &mut Rows, state: &PanelState) {
        match self {
            Self::SpeedLoop => {
                rows.begin();
                speed_row(rows, state);
                wait_row(rows, state);
                rows.end();
                rows.begin();
                loop_row(rows, state);
                rows.end();
            }
            Self::Transpose => {
                rows.begin();
                transpose_row(rows, state);
                rows.end();
            }
            Self::Metronome => {
                rows.begin();
                click_rows(rows, state);
                rows.end();
            }
            Self::View => view(rows, state),
            Self::Sound => {
                sound_section(rows, state);
                midi_sections(rows, state);
            }
            Self::Language => language_section(rows, state),
            Self::Updates => updates_section(rows, state),
            Self::About => about_section(rows, state),
        }
    }
}

/// A side panel laid out.
#[derive(Debug, Clone)]
pub struct SidePanelLayout {
    /// The panel's frame: its background and header, drawn unclipped.
    pub chrome: Layer<SideHit>,
    /// Its rows, drawn clipped to [`SidePanelLayout::body`].
    pub rows: Layer<SideHit>,
    /// Where the panel lies.
    pub panel: SidePanel,
    /// Where the rows show, under the header.
    pub body: FRect,
    /// How tall the rows are together: more than the body's height, and the panel scrolls.
    pub content_h: f32,
}

/// Lays out rows down a panel: groups on a darker fill, each row its words and a control. The
/// app's own panels lay theirs out from what the app holds; a panel described is laid out again
/// from its description ([`SidePanelLayout::from_description`]) through the same calls.
pub(crate) struct Rows<'a> {
    layer: &'a mut Layer<SideHit>,
    text: &'a Text,
    words: &'a Catalog,
    x: f32,
    w: f32,
    y: f32,
    /// The group being laid out: its fill's index in the layer and its top.
    group: Option<(usize, f32)>,
    /// The room left under the last group, to go before what comes next: not part of what the
    /// panel holds when nothing does.
    trail: f32,
    /// The sections folded to their heading.
    folded: &'a [PanelSection],
    /// The sections laid out so far, open or folded.
    sections: Vec<PanelSection>,
    /// The groups described so far, when the rows are described rather than laid out
    /// ([`SidePanelLayout::describe`]): then nothing is drawn, and every section is open.
    described: Option<Vec<DescribedGroup>>,
}

/// A row's control at the right.
pub(crate) enum Control<'a> {
    Nothing,
    Switch(bool, SideHit),
    Stepper(String, SideHit, SideHit),
    Choice(Vec<String>, Option<usize>, Vec<SideHit>),
    Button(String, SideHit),
    Buttons(Vec<(String, SideHit)>),
    Value(&'a str),
    /// A switch greyed out, off and not switchable: what it needs is missing.
    Unavailable,
}

impl<'a> Control<'a> {
    /// The control as [`SidePanelLayout::describe`] gives it.
    fn described(self) -> DescribedControl {
        match self {
            Control::Nothing => DescribedControl::Info,
            Control::Switch(on, hit) => DescribedControl::Switch { on, hit },
            Control::Stepper(value, down, up) => DescribedControl::Stepper { value, down, up },
            Control::Choice(options, chosen, hits) => DescribedControl::Choice {
                options,
                chosen,
                hits,
            },
            Control::Button(label, hit) => DescribedControl::Button { label, hit },
            Control::Buttons(buttons) => DescribedControl::Buttons(buttons),
            Control::Value(value) => DescribedControl::Value(value.to_owned()),
            Control::Unavailable => DescribedControl::Unavailable,
        }
    }

    /// The control `described` is the description of: [`Control::described`]'s way back.
    pub(crate) fn from_described(described: &'a DescribedControl) -> Self {
        match described {
            DescribedControl::Info => Control::Nothing,
            DescribedControl::Unavailable => Control::Unavailable,
            DescribedControl::Switch { on, hit } => Control::Switch(*on, *hit),
            DescribedControl::Stepper { value, down, up } => {
                Control::Stepper(value.clone(), *down, *up)
            }
            DescribedControl::Choice {
                options,
                chosen,
                hits,
            } => Control::Choice(options.clone(), *chosen, hits.clone()),
            DescribedControl::Button { label, hit } => Control::Button(label.clone(), *hit),
            DescribedControl::Buttons(buttons) => Control::Buttons(buttons.clone()),
            DescribedControl::Value(value) => Control::Value(value),
        }
    }
}

impl Rows<'_> {
    fn s(&self) -> Scale {
        self.layer.scale
    }

    pub(crate) fn begin(&mut self) {
        if let Some(groups) = &mut self.described {
            groups.push(DescribedGroup {
                section: None,
                rows: Vec::new(),
            });
            return;
        }
        let index = self.layer.widgets.len();
        let rect = FRect::new(self.x, self.y, self.w, 0.0);
        self.layer.fill(rect, theme::STAGE, self.s().pt(10.0));
        self.group = Some((index, self.y));
    }

    pub(crate) fn end(&mut self) {
        if self.described.is_some() {
            return;
        }
        if let Some((index, top)) = self.group.take() {
            self.layer.widgets[index].rect.h = self.y - top;
            self.trail = self.s().pt(12.0);
            self.y += self.trail;
        }
    }

    /// A section: a heading (a chevron, the section's name and what it holds) that folds it with a
    /// click, and, unless it is folded, the rows `body` lays out under it, all on one group's fill.
    fn section(&mut self, section: PanelSection, body: impl FnOnce(&mut Self)) {
        let (title, about) = section.keys();
        let (title, about) = (self.words.msg(title), self.words.msg(about));
        self.headed(section, (&title, &about), body);
    }

    /// [`Rows::section`] with its heading's words given, `title` and what it holds, `about`: as
    /// the section's own, or as a description of it says them.
    pub(crate) fn headed(
        &mut self,
        section: PanelSection,
        (title, about): (&str, &str),
        body: impl FnOnce(&mut Self),
    ) {
        if let Some(groups) = &mut self.described {
            groups.push(DescribedGroup {
                section: Some(DescribedSection {
                    section,
                    title: title.to_owned(),
                    hint: about.to_owned(),
                }),
                rows: Vec::new(),
            });
            self.sections.push(section);
            body(self);
            return;
        }
        let open = !self.folded.contains(&section);
        self.sections.push(section);
        self.begin();
        let s = self.s();
        let line = self.text.small().line_height();
        let pad = s.pt(12.0);
        let words_h = 2.0 * line;
        let h = words_h.max(s.target()) + s.pt(12.0);
        // The whole heading takes the click, laid over the group's fill in its color.
        self.layer.push(
            FRect::new(self.x, self.y, self.w, h),
            Kind::Fill {
                color: theme::STAGE,
                radius: s.pt(10.0),
            },
            Some(SideHit::Fold(section)),
        );
        let side = s.pt(14.0);
        let x = self.x + pad;
        self.layer.push(
            FRect::new(x, self.y + (h - side) / 2.0, side, side),
            Kind::Picture {
                glyph: if open {
                    Glyph::ChevronDown
                } else {
                    Glyph::ChevronRight
                },
                color: if open { theme::INK } else { theme::DIM },
            },
            None,
        );
        let words_x = x + side + s.pt(8.0);
        let words_w = (self.x + self.w - pad - words_x).max(0.0);
        let top = self.y + (h - words_h) / 2.0;
        self.layer.label(
            FRect::new(words_x, top, words_w, line),
            title,
            Size::Small,
            theme::ACCENT,
            Align::Left,
        );
        self.layer.label(
            FRect::new(words_x, top + line, words_w, line),
            about,
            Size::Small,
            theme::DIM,
            Align::Left,
        );
        self.y += h;
        self.trail = 0.0;
        if open {
            body(self);
        }
        self.end();
    }

    /// A row: `label` and, under it, `hint`, with `control` at the right. With no control, the
    /// label is a line of news (the bank's download) and wraps onto as many lines as it takes,
    /// so a phone's narrow panel shows all of it.
    pub(crate) fn row(&mut self, label: &str, hint: Option<&str>, control: Control) {
        if let Some(groups) = &mut self.described {
            let row = DescribedRow {
                label: label.to_owned(),
                hint: hint.map(str::to_owned),
                control: control.described(),
            };
            match groups.last_mut() {
                Some(group) => group.rows.push(row),
                None => groups.push(DescribedGroup {
                    section: None,
                    rows: vec![row],
                }),
            }
            return;
        }
        let s = self.s();
        let small = self.text.small();
        let pad = s.pt(12.0);
        let line = small.line_height();
        let labels = match control {
            Control::Nothing => ui::wrap(small, label, self.w - 2.0 * pad - s.gap()),
            _ => Vec::new(),
        };
        let label_lines = labels.len().max(1);
        let words_h = line * (label_lines + usize::from(hint.is_some())) as f32;
        let mut h = words_h.max(s.target()) + s.pt(12.0);
        let inner = FRect::new(self.x + pad, self.y, self.w - 2.0 * pad, h);
        let t = s.target();
        let control_y = self.y + (h - t) / 2.0;
        // A choice too wide to share the line goes under the words, the whole width.
        let mut below = None;
        // The control first, from the right, so the words take what is left.
        let left = match control {
            Control::Nothing => inner.x + inner.w,
            Control::Switch(on, hit) => {
                self.layer.switch(inner, on, hit);
                inner.x + inner.w - self.layer.switch_size().0
            }
            Control::Unavailable => {
                // A switch's track and knob, in the line's grey and with nothing to press.
                let (w, sh) = self.layer.switch_size();
                let track = FRect::new(inner.x + inner.w - w, self.y + (h - sh) / 2.0, w, sh);
                self.layer.fill(track, theme::LINE, sh / 2.0);
                let inset = s.pt(3.0);
                let knob = sh - 2.0 * inset;
                self.layer.push(
                    FRect::new(track.x + inset, track.y + inset, knob, knob),
                    Kind::Dot { color: theme::DIM },
                    None,
                );
                track.x
            }
            Control::Stepper(value, minus, plus) => {
                self.layer.stepper(self.text, inner, &value, (minus, plus))
            }
            Control::Choice(options, chosen, hits) => {
                let mut w = self.layer.choice_width(self.text, &options);
                if s.is_touch() {
                    let narrowest = options
                        .iter()
                        .map(|o| {
                            self.layer.choice_width(self.text, std::slice::from_ref(o)) - s.pt(4.0)
                        })
                        .fold(f32::INFINITY, f32::min);
                    w += options.len() as f32 * (t - narrowest).max(0.0);
                }
                if w > inner.w * 0.62 {
                    below = Some((options, chosen, hits));
                    inner.x + inner.w
                } else {
                    let x = inner.x + inner.w - w;
                    self.layer.choice(
                        self.text,
                        FRect::new(x, control_y, w, t),
                        (&options, chosen),
                        |_| false,
                        |i| hits[i],
                    );
                    x
                }
            }
            Control::Button(label, hit) => {
                let w = ui::button_width(self.text, s, &label, None).min(inner.w * 0.6);
                let x = inner.x + inner.w - w;
                self.layer.button(
                    FRect::new(x, control_y, w, t),
                    (&label, None),
                    Style::Chip,
                    false,
                    hit,
                );
                x
            }
            Control::Buttons(buttons) => {
                let mut x = inner.x + inner.w;
                for (label, hit) in buttons.iter().rev() {
                    let w = ui::button_width(self.text, s, label, None);
                    x -= w;
                    self.layer.button(
                        FRect::new(x, control_y, w, t),
                        (label, None),
                        Style::Chip,
                        false,
                        *hit,
                    );
                    x -= s.gap();
                }
                x
            }
            Control::Value(value) => {
                let w = small.width(value).min(inner.w * 0.5);
                let x = inner.x + inner.w - w;
                self.layer.label(
                    FRect::new(x, self.y, w, h),
                    value,
                    Size::Small,
                    theme::DIM,
                    Align::Right,
                );
                x
            }
        };
        let words_w = (left - s.gap() - inner.x).max(0.0);
        let top = self.y + (h - words_h) / 2.0;
        if labels.is_empty() {
            self.layer.label(
                FRect::new(inner.x, top, words_w, line),
                label,
                Size::Small,
                theme::INK,
                Align::Left,
            );
        }
        for (i, words) in labels.iter().enumerate() {
            self.layer.label(
                FRect::new(inner.x, top + i as f32 * line, words_w, line),
                words,
                Size::Small,
                theme::INK,
                Align::Left,
            );
        }
        if let Some(hint) = hint {
            let below = top + label_lines as f32 * line;
            self.layer.label(
                FRect::new(inner.x, below, words_w, line),
                hint,
                Size::Small,
                theme::DIM,
                Align::Left,
            );
        }
        if let Some((options, chosen, hits)) = below {
            let rect = FRect::new(inner.x, self.y + h - s.pt(6.0), inner.w, t);
            self.layer
                .choice(self.text, rect, (&options, chosen), |_| false, |i| hits[i]);
            h += t;
        }
        self.y += h;
        self.trail = 0.0;
        // A rule under every row of a group but the last is drawn by the next row.
        if self.group.is_some_and(|(_, top)| self.y - h > top) {
            self.layer.fill(
                FRect::new(inner.x, self.y - h, inner.w, s.pt(1.0)),
                theme::LINE,
                0.0,
            );
        }
    }
}

/// Gives every widget of `layer` that takes a press smaller than the touch target a pad that
/// takes it too, centered on it, as big as the target, drawn as nothing: a stepper's buttons and a
/// switch keep their look, and a finger anywhere in the target's square presses them. Laid over
/// what is there, so a pad wins over a widget beside it.
pub(crate) fn pad_to_target(layer: &mut Layer<SideHit>) {
    let t = layer.scale.target();
    let pads: Vec<(FRect, SideHit)> = layer
        .widgets
        .iter()
        .filter(|w| w.rect.w < t || w.rect.h < t)
        .filter_map(|w| {
            let hit = w.hit?;
            let (pw, ph) = (w.rect.w.max(t), w.rect.h.max(t));
            let rect = FRect::new(
                w.rect.x - (pw - w.rect.w) / 2.0,
                w.rect.y - (ph - w.rect.h) / 2.0,
                pw,
                ph,
            );
            Some((rect, hit))
        })
        .collect();
    for (rect, hit) in pads {
        layer.push(
            rect,
            Kind::Label {
                text: String::new(),
                size: Size::Small,
                color: theme::INK,
                align: Align::Left,
            },
            Some(hit),
        );
    }
}

/// A transpose's words, its sign always shown.
fn signed(value: i8) -> String {
    format!("{value:+}")
}

/// A note timing's number, its sign shown but for none.
#[must_use]
pub fn signed_ms(ms: i16) -> String {
    if ms == 0 {
        "0".to_owned()
    } else {
        format!("{ms:+}")
    }
}

impl SidePanelLayout {
    /// The width of panel `id` in a window `width` pixels wide, in pixels.
    #[must_use]
    pub fn width(scale: Scale, width: f32) -> f32 {
        scale
            .pt(if scale.is_touch() { 400.0 } else { 360.0 })
            .min(width * 0.6)
    }

    /// Lays out panel `id` at the right of `area` (between the frame's bars), beside the stage,
    /// scrolled down by `scroll` pixels, its text in `text`.
    #[must_use]
    pub fn new(
        text: &Text,
        (scale, locale): (Scale, sm_locale::Locale),
        area: FRect,
        id: PanelId,
        state: &PanelState,
        scroll: f32,
    ) -> Self {
        let words = crate::words::messages(locale);
        let width = Self::width(scale, area.w);
        let panel = SidePanel::at_right(area, width, scale, false);
        Self::lay_out(
            text,
            (scale, words),
            (panel, &id.name(words)),
            &state.folded,
            scroll,
            |rows| match id {
                PanelId::Practice => practice(rows, state),
                PanelId::View => view(rows, state),
                PanelId::Settings => settings(rows, state),
                PanelId::Parts | PanelId::Lanes => {}
            },
        )
    }

    /// Describes panel `id` as [`SidePanelLayout::new`] would lay it out, its words in `locale`:
    /// every row of every section, folded or not, with its control and the hits it answers to.
    /// Practice, View and Settings; the Lanes and Parts panels are laid out elsewhere, and are
    /// described as empty.
    #[must_use]
    pub fn describe(
        locale: sm_locale::Locale,
        id: PanelId,
        state: &PanelState,
    ) -> PanelDescription {
        let words = crate::words::messages(locale);
        PanelDescription {
            id,
            title: id.name(words),
            groups: Self::record(words, |rows| match id {
                PanelId::Practice => practice(rows, state),
                PanelId::View => view(rows, state),
                PanelId::Settings => settings(rows, state),
                PanelId::Parts | PanelId::Lanes => {}
            }),
        }
    }

    /// Describes `sheet` as [`SidePanelLayout::sheet`] would lay it out, titled `title`: what
    /// [`PanelDescription::sheet`] is held to.
    #[cfg(test)]
    pub(crate) fn describe_sheet(
        locale: sm_locale::Locale,
        (sheet, title): (Sheet, &str),
        state: &PanelState,
    ) -> PanelDescription {
        let words = crate::words::messages(locale);
        PanelDescription {
            id: sheet.panel(),
            title: title.to_owned(),
            groups: Self::record(words, |rows| sheet.lay_out(rows, state)),
        }
    }

    /// The groups `fill` lays out, recorded rather than drawn, their words from `words`.
    fn record(words: &Catalog, fill: impl FnOnce(&mut Rows)) -> Vec<DescribedGroup> {
        let text = Text::debug();
        let mut layer = Layer::new(Scale::mouse(1.0), crate::ui::THEME);
        let mut rows = Rows {
            layer: &mut layer,
            text: &text,
            words,
            x: 0.0,
            w: 0.0,
            y: 0.0,
            group: None,
            trail: 0.0,
            folded: &[],
            sections: Vec::new(),
            described: Some(Vec::new()),
        };
        fill(&mut rows);
        rows.described.unwrap_or_default()
    }

    /// Lays out `sheet`, a piece of a panel on its own, titled `title`, over `area` (the room
    /// between the window's safe edges), as wide as a phone's screen and no wider than
    /// [`Sheet::MOST_PT`], at its right, scrolled down by `scroll` pixels: a compact screen's
    /// panels, one at a time over the notes.
    #[must_use]
    pub fn sheet(
        text: &Text,
        (scale, locale): (Scale, sm_locale::Locale),
        area: FRect,
        (sheet, title): (Sheet, &str),
        state: &PanelState,
        scroll: f32,
    ) -> Self {
        let words = crate::words::messages(locale);
        let width = scale.pt(Sheet::MOST_PT).min(area.w);
        let panel = SidePanel::at_right(area, width, scale, true);
        let mut layout = Self::lay_out(
            text,
            (scale, words),
            (panel, title),
            &state.folded,
            scroll,
            |rows| sheet.lay_out(rows, state),
        );
        if scale.is_touch() {
            pad_to_target(&mut layout.rows);
        }
        layout
    }

    /// Lays out `panel`, titled `title`, its rows as `fill` lays them out, the sections `folded`
    /// to their heading, scrolled down by `scroll` pixels.
    pub(crate) fn lay_out(
        text: &Text,
        (scale, words): (Scale, &Catalog),
        (panel, title): (SidePanel, &str),
        folded: &[PanelSection],
        scroll: f32,
        fill: impl FnOnce(&mut Rows),
    ) -> Self {
        let mut layer = Layer::new(scale, crate::ui::THEME);
        let top = panel.body.y - scroll;
        let mut rows = Rows {
            layer: &mut layer,
            text,
            words,
            x: panel.body.x,
            w: panel.body.w,
            y: top,
            group: None,
            trail: 0.0,
            folded,
            sections: Vec::new(),
            described: None,
        };
        fill(&mut rows);
        // What the rows hold: the room after the last group left out.
        let content_h = rows.y - rows.trail - top;
        let sections = rows.sections;
        // Over the notes, a panel ends under its rows; a scroll kept from when they were longer
        // is let go.
        let panel = panel.fit(content_h, scale);
        let held = scroll.min((content_h - panel.body.h).max(0.0));
        layer.shift(scroll - held);
        let mut chrome = Layer::new(scale, crate::ui::THEME);
        let t = scale.target();
        let close = panel.header.x + panel.header.w - t;
        let fold_x = close - scale.gap() - t;
        let title_w = if sections.is_empty() {
            panel.header.w - t
        } else {
            fold_x - panel.header.x
        };
        panel.lay_out(&mut chrome, title, title_w);
        // With sections, a button before the close folds them all; with any folded, it unfolds
        // them all.
        if !sections.is_empty() {
            let all_open = sections.iter().all(|s| !folded.contains(s));
            chrome.button(
                FRect::new(fold_x, panel.header.y, t, t),
                (
                    "",
                    Some(if all_open {
                        Glyph::Collapse
                    } else {
                        Glyph::Expand
                    }),
                ),
                Style::Plain,
                false,
                SideHit::FoldAll(all_open),
            );
        }
        chrome.button(
            FRect::new(close, panel.header.y, t, t),
            ("", Some(Glyph::Close)),
            Style::Plain,
            false,
            SideHit::Close,
        );
        Self {
            chrome,
            rows: layer,
            panel,
            body: panel.body,
            content_h,
        }
    }

    /// The farthest the rows scroll, in pixels.
    #[must_use]
    pub fn max_scroll(&self) -> f32 {
        (self.content_h - self.body.h).max(0.0)
    }

    /// What a click at `(x, y)` hit; `None` off the panel's buttons.
    #[must_use]
    pub fn hit(&self, x: f32, y: f32) -> Option<SideHit> {
        self.chrome.hit(x, y).or_else(|| {
            ui::inside(self.body, x, y)
                .then(|| self.rows.hit(x, y))
                .flatten()
        })
    }

    /// Whether `(x, y)` is on the panel.
    #[must_use]
    pub fn covers(&self, x: f32, y: f32) -> bool {
        ui::inside(self.panel.rect, x, y)
    }

    /// Draws the panel; `pointer`, where the mouse is, lights the button under it.
    pub fn draw(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        pointer: Option<(f32, f32)>,
    ) -> Result<(), sdl3::Error> {
        self.chrome.draw(canvas, text, pointer)?;
        let previous = canvas.clip_rect();
        canvas.set_clip_rect(sdl3::rect::Rect::new(
            self.body.x as i32,
            self.body.y as i32,
            self.body.w.max(1.0) as u32,
            self.body.h.max(1.0) as u32,
        ));
        let drawn = self.rows.draw(canvas, text, pointer);
        canvas.set_clip_rect(previous);
        drawn
    }
}

fn practice(rows: &mut Rows, state: &PanelState) {
    rows.begin();
    speed_row(rows, state);
    transpose_row(rows, state);
    wait_row(rows, state);
    rows.end();
    rows.begin();
    play_aid_rows(rows, state);
    rows.end();
    rows.begin();
    click_rows(rows, state);
    rows.end();
    rows.begin();
    loop_row(rows, state);
    rows.end();
    // Last, below what is changed while playing, so a short window still shows all of that.
    rows.begin();
    reading_aid_rows(rows, state);
    rows.end();
}

/// The speed's row: its stepper.
fn speed_row(rows: &mut Rows, state: &PanelState) {
    let words = rows.words;
    let w = |id: &str| words.msg(id).into_owned();
    let (speed, speed_hint) = (w("panel-speed"), w("panel-speed-hint"));
    let speed_value = words
        .msg_with("frame-speed", &[("percent", state.controls.speed.into())])
        .into_owned();
    rows.row(
        &speed,
        Some(&speed_hint),
        Control::Stepper(
            speed_value,
            SideHit::Control(ControlHit::Slower),
            SideHit::Control(ControlHit::Faster),
        ),
    );
}

/// Wait mode's rows: its switch, and in which octaves it takes a note, greyed out with no MIDI
/// input connected; none in a build without MIDI, which has no instrument to wait for.
fn wait_row(rows: &mut Rows, state: &PanelState) {
    let c = &state.controls;
    if !c.midi {
        return;
    }
    let words = rows.words;
    let w = |id: &str| words.msg(id).into_owned();
    let label = w("panel-wait");
    if c.wait_input {
        rows.row(
            &label,
            Some(&w("panel-wait-hint")),
            Control::Switch(c.wait, SideHit::Control(ControlHit::Wait)),
        );
        // Which lane it waits on, as the lanes' hourglasses say, while it is on; with both
        // hands, which two.
        let lanes: Vec<(Letter, bool)> = (state.wait_lanes.iter().enumerate())
            .filter_map(|(at, wait)| Some((Letter::from_index(at)?, (*wait)?)))
            .collect();
        if !lanes.is_empty() {
            rows.row(
                &w("panel-wait-both"),
                Some(&w("panel-wait-both-hint")),
                Control::Switch(state.both_hands, SideHit::BothHands),
            );
            let second = state.second_wait.filter(|_| state.both_hands);
            let letters = || lanes.iter().map(|(l, _)| l.char().to_string()).collect();
            rows.row(
                &w("panel-wait-lane"),
                Some(&w("panel-wait-lane-hint")),
                Control::Choice(
                    letters(),
                    lanes.iter().position(|&(l, on)| on && Some(l) != second),
                    lanes.iter().map(|&(l, _)| SideHit::WaitLane(l)).collect(),
                ),
            );
            if state.both_hands {
                rows.row(
                    &w("panel-wait-second"),
                    Some(&w("panel-wait-second-hint")),
                    Control::Choice(
                        letters(),
                        lanes.iter().position(|&(l, _)| Some(l) == second),
                        (lanes.iter())
                            .map(|&(l, _)| SideHit::SecondWaitLane(l))
                            .collect(),
                    ),
                );
            }
        }
        let choices: Vec<String> = WaitOctaves::ALL.iter().map(|&o| w(o.key())).collect();
        rows.row(
            &w("panel-wait-octaves"),
            Some(&w("panel-wait-octaves-hint")),
            Control::Choice(
                choices,
                WaitOctaves::ALL.iter().position(|&o| o == c.wait_octaves),
                WaitOctaves::ALL
                    .iter()
                    .map(|&o| SideHit::WaitOctaves(o))
                    .collect(),
            ),
        );
        let choices: Vec<String> = WaitChord::ALL.iter().map(|&t| w(t.key())).collect();
        rows.row(
            &w("panel-wait-chord"),
            Some(&w("panel-wait-chord-hint")),
            Control::Choice(
                choices,
                WaitChord::ALL.iter().position(|&t| t == c.wait_chord),
                WaitChord::ALL
                    .iter()
                    .map(|&t| SideHit::WaitChord(t))
                    .collect(),
            ),
        );
        let choices: Vec<String> = WaitDoubles::ALL.iter().map(|&d| w(d.key())).collect();
        rows.row(
            &w("panel-wait-doubles"),
            Some(&w("panel-wait-doubles-hint")),
            Control::Choice(
                choices,
                WaitDoubles::ALL.iter().position(|&d| d == c.wait_doubles),
                WaitDoubles::ALL
                    .iter()
                    .map(|&d| SideHit::WaitDoubles(d))
                    .collect(),
            ),
        );
    } else {
        rows.row(
            &label,
            Some(&w("panel-wait-no-input")),
            Control::Unavailable,
        );
    }
}

/// The aids to seeing when to play, also in the View panel, where they started: the hit line, and
/// darkening the notes struck. They are the View panel's settings, switched from either.
fn play_aid_rows(rows: &mut Rows, state: &PanelState) {
    let c = &state.controls;
    let words = rows.words;
    let w = |id: &str| words.msg(id).into_owned();
    rows.row(
        &w("panel-hit-line"),
        Some(&w("panel-hit-line-hint")),
        Control::Switch(state.hit_line, SideHit::HitLine),
    );
    rows.row(
        &w("panel-dim-sounding"),
        Some(&w("panel-dim-sounding-hint")),
        Control::Switch(c.dim_sounding, SideHit::Control(ControlHit::DimSounding)),
    );
}

/// The aids to reading the notes while learning them, also in the View panel, where they started:
/// the note names on the falling notes, on the staff and on a guitar's neck, the staff's notes in
/// note colors, and its note values. They are the View panel's settings, switched from either.
fn reading_aid_rows(rows: &mut Rows, state: &PanelState) {
    let c = &state.controls;
    let words = rows.words;
    let w = |id: &str| words.msg(id).into_owned();
    rows.row(
        &w("panel-note-names"),
        Some(&w("panel-note-names-hint")),
        Control::Switch(c.names, SideHit::Control(ControlHit::Names)),
    );
    rows.row(
        &w("panel-staff-names"),
        Some(&w("panel-staff-names-hint")),
        Control::Switch(c.staff_names, SideHit::Control(ControlHit::StaffNames)),
    );
    rows.row(
        &w("panel-staff-note-colors"),
        Some(&w("panel-staff-note-colors-hint")),
        Control::Switch(
            c.staff_note_colors,
            SideHit::Control(ControlHit::StaffNoteColors),
        ),
    );
    rows.row(
        &w("panel-staff-durations"),
        Some(&w("panel-staff-durations-hint")),
        Control::Switch(
            c.staff_durations,
            SideHit::Control(ControlHit::StaffDurations),
        ),
    );
    rows.row(
        &w("panel-neck-names"),
        Some(&w("panel-neck-names-hint")),
        Control::Switch(c.neck_names, SideHit::Control(ControlHit::NeckNames)),
    );
}

/// The transpose's row: its stepper.
fn transpose_row(rows: &mut Rows, state: &PanelState) {
    let words = rows.words;
    let w = |id: &str| words.msg(id).into_owned();
    let (transpose, transpose_hint) = (w("panel-transpose"), w("panel-transpose-hint"));
    rows.row(
        &transpose,
        Some(&transpose_hint),
        Control::Stepper(
            signed(state.controls.transpose),
            SideHit::Control(ControlHit::TransposeDown),
            SideHit::Control(ControlHit::TransposeUp),
        ),
    );
}

/// The clicks' rows: the metronome, the count-in and their volume.
fn click_rows(rows: &mut Rows, state: &PanelState) {
    let c = &state.controls;
    let words = rows.words;
    let w = |id: &str| words.msg(id).into_owned();
    let (metronome, count_in, count_hint, volume) = (
        w("panel-metronome"),
        w("panel-count-in"),
        w("panel-count-in-hint"),
        w("panel-click-volume"),
    );
    rows.row(
        &metronome,
        None,
        Control::Switch(c.metronome, SideHit::Control(ControlHit::Metronome)),
    );
    rows.row(
        &count_in,
        Some(&count_hint),
        Control::Switch(c.count_in, SideHit::Control(ControlHit::CountIn)),
    );
    rows.row(
        &volume,
        None,
        Control::Stepper(
            format!("{}%", state.click_volume),
            SideHit::ClickVolume(false),
            SideHit::ClickVolume(true),
        ),
    );
}

/// The loop's row: where it is, and the button for its next step.
fn loop_row(rows: &mut Rows, state: &PanelState) {
    let c = &state.controls;
    let words = rows.words;
    let w = |id: &str| words.msg(id).into_owned();
    let looped = w("panel-loop");
    let (hint, buttons) = match (c.loop_a, c.loop_b) {
        (Some(a), Some(b)) => (
            words
                .msg_with(
                    "panel-loop-span",
                    &[("from", clock(a).into()), ("to", clock(b).into())],
                )
                .into_owned(),
            vec![(w("panel-loop-clear"), ControlHit::ClearLoop)],
        ),
        (Some(a), None) => (
            words
                .msg_with("panel-loop-from", &[("from", clock(a).into())])
                .into_owned(),
            vec![
                (w("panel-loop-end"), ControlHit::LoopB),
                (w("panel-loop-clear"), ControlHit::ClearLoop),
            ],
        ),
        _ => (
            w("panel-loop-none"),
            vec![(w("panel-loop-start"), ControlHit::LoopA)],
        ),
    };
    rows.row(
        &looped,
        Some(&hint),
        Control::Buttons(
            buttons
                .into_iter()
                .map(|(label, hit)| (label, SideHit::Control(hit)))
                .collect(),
        ),
    );
}

fn view(rows: &mut Rows, state: &PanelState) {
    let c = &state.controls;
    let words = rows.words;
    let w = |id: &str| words.msg(id).into_owned();
    rows.section(PanelSection::Lyrics, |rows| {
        rows.row(
            &w("panel-lyrics"),
            None,
            Control::Switch(c.lyrics, SideHit::Control(ControlHit::Lyrics)),
        );
        if let Some(position) = state.lyrics_position {
            let places: Vec<String> = LyricsPosition::ALL.iter().map(|p| w(p.key())).collect();
            rows.row(
                &w("panel-lyrics-position"),
                None,
                Control::Choice(
                    places,
                    LyricsPosition::ALL.iter().position(|&p| p == position),
                    LyricsPosition::ALL
                        .iter()
                        .map(|&p| SideHit::LyricsPosition(p))
                        .collect(),
                ),
            );
        }
        rows.row(
            &w("panel-lyrics-two-lines"),
            Some(&w("panel-lyrics-two-lines-hint")),
            Control::Switch(state.lyrics_two_lines, SideHit::LyricsTwoLines),
        );
        // The chord part's chords only where a chord part can be chosen.
        let offered: Vec<LyricChords> = LyricChords::ALL
            .into_iter()
            .filter(|&l| l != LyricChords::Part || state.has_chord_part)
            .collect();
        rows.row(
            &w("panel-chords"),
            Some(&w("panel-chords-hint")),
            Control::Choice(
                offered.iter().map(|&l| w(lyric_chords_key(l))).collect(),
                offered.iter().position(|&l| l == c.chords),
                offered.iter().map(|&l| SideHit::LyricChords(l)).collect(),
            ),
        );
        rows.row(
            &w("panel-sheet-size"),
            Some(&w("panel-sheet-size-hint")),
            Control::Choice(
                SheetSize::ALL.iter().map(|&s| w(s.key())).collect(),
                SheetSize::ALL.iter().position(|&s| s == state.sheet_size),
                SheetSize::ALL
                    .iter()
                    .map(|&s| SideHit::SheetSize(s))
                    .collect(),
            ),
        );
    });
    rows.section(PanelSection::Notes, |rows| {
        rows.row(
            &w("panel-note-names"),
            Some(&w("panel-note-names-hint")),
            Control::Switch(c.names, SideHit::Control(ControlHit::Names)),
        );
        // Only while the notes are named.
        if c.names {
            rows.row(
                &w("panel-repeated-names"),
                Some(&w("panel-repeated-names-hint")),
                Control::Switch(c.repeats, SideHit::Control(ControlHit::Repeats)),
            );
        }
        let schemes: Vec<String> = Scheme::ALL.iter().map(|s| s.label(words)).collect();
        rows.row(
            &w("panel-colors"),
            None,
            Control::Choice(
                schemes,
                Scheme::ALL.iter().position(|&s| s == c.scheme),
                Scheme::ALL
                    .iter()
                    .map(|&s| SideHit::Control(ControlHit::Scheme(s)))
                    .collect(),
            ),
        );
        rows.row(
            &w("panel-soft-colors"),
            Some(&w("panel-soft-colors-hint")),
            Control::Switch(c.soft_colors, SideHit::Control(ControlHit::SoftColors)),
        );
        rows.row(
            &w("panel-note-strength"),
            Some(&w("panel-note-strength-hint")),
            Control::Switch(c.note_strength, SideHit::Control(ControlHit::NoteStrength)),
        );
        rows.row(
            &w("panel-dim-sounding"),
            Some(&w("panel-dim-sounding-hint")),
            Control::Switch(c.dim_sounding, SideHit::Control(ControlHit::DimSounding)),
        );
        rows.row(
            &w("panel-bends"),
            Some(&w("panel-bends-hint")),
            Control::Switch(c.bends, SideHit::Control(ControlHit::Bends)),
        );
        if c.bends {
            rows.row(
                &w("panel-bend-join"),
                Some(&w("panel-bend-join-hint")),
                Control::Switch(c.bend_join, SideHit::Control(ControlHit::BendJoin)),
            );
        }
        if state.color_guide {
            rows.row(
                &w("panel-color-guide"),
                Some(&w("panel-color-guide-hint")),
                Control::Button(w("panel-color-guide-open"), SideHit::ColorGuide),
            );
        }
    });
    rows.section(PanelSection::Chords, |rows| {
        let sources: Vec<String> = RollChords::ALL
            .iter()
            .map(|&c| w(roll_chords_key(c)))
            .collect();
        rows.row(
            &w("panel-roll-chords"),
            Some(&w("panel-roll-chords-hint")),
            Control::Choice(
                sources,
                RollChords::ALL.iter().position(|&r| r == c.roll_chords),
                RollChords::ALL
                    .iter()
                    .map(|&r| SideHit::RollChords(r))
                    .collect(),
            ),
        );
        // The last chord is named only where the lanes show chords.
        if c.roll_chords != RollChords::Off {
            rows.row(
                &w("panel-last-chord"),
                Some(&w("panel-last-chord-hint")),
                Control::Switch(state.last_chord, SideHit::LastChord),
            );
        }
        rows.row(
            &w("panel-chord-note-colors"),
            Some(&w("panel-chord-note-colors-hint")),
            Control::Switch(
                c.chord_note_colors,
                SideHit::Control(ControlHit::ChordNoteColors),
            ),
        );
        rows.row(
            &w("panel-staff-note-colors"),
            Some(&w("panel-staff-note-colors-hint")),
            Control::Switch(
                c.staff_note_colors,
                SideHit::Control(ControlHit::StaffNoteColors),
            ),
        );
        rows.row(
            &w("panel-neck-names"),
            Some(&w("panel-neck-names-hint")),
            Control::Switch(c.neck_names, SideHit::Control(ControlHit::NeckNames)),
        );
        rows.row(
            &w("panel-staff-names"),
            Some(&w("panel-staff-names-hint")),
            Control::Switch(c.staff_names, SideHit::Control(ControlHit::StaffNames)),
        );
        rows.row(
            &w("panel-chord-bass"),
            Some(&w("panel-chord-bass-hint")),
            Control::Switch(c.chord_bass, SideHit::Control(ControlHit::ChordBass)),
        );
        rows.row(
            &w("panel-chord-name-colors"),
            Some(&w("panel-chord-name-colors-hint")),
            Control::Switch(
                c.chord_name_colors,
                SideHit::Control(ControlHit::ChordNameColors),
            ),
        );
        // Only where there is a MIDI instrument to play the chord on.
        if let Some((on, split)) = &state.played_chord {
            rows.row(
                &w("panel-played-chord"),
                Some(&w("panel-played-chord-hint")),
                Control::Switch(*on, SideHit::PlayedChord),
            );
            if *on {
                rows.row(
                    &w("panel-chord-split"),
                    Some(&w("panel-chord-split-hint")),
                    Control::Stepper(
                        split.clone(),
                        SideHit::ChordSplit(false),
                        SideHit::ChordSplit(true),
                    ),
                );
            }
        }
    });
    rows.section(PanelSection::Keyboard, |rows| {
        rows.row(
            &w("panel-auto-fit"),
            Some(&w("panel-auto-fit-hint")),
            Control::Switch(c.auto_fit, SideHit::Control(ControlHit::AutoFit)),
        );
        // Only where there is an instrument of the player's own to draw.
        if let Some((on, size)) = &state.input_keyboard {
            rows.row(
                &w("panel-input-keyboard"),
                Some(&w("panel-input-keyboard-hint")),
                Control::Switch(*on, SideHit::InputKeyboard),
            );
            if *on {
                rows.row(
                    &w("panel-input-size"),
                    Some(&w("panel-input-size-hint")),
                    Control::Stepper(
                        size.clone(),
                        SideHit::InputSize(false),
                        SideHit::InputSize(true),
                    ),
                );
            }
        }
    });
    rows.section(PanelSection::Lanes, |rows| {
        rows.row(
            &w("panel-hit-line"),
            Some(&w("panel-hit-line-hint")),
            Control::Switch(state.hit_line, SideHit::HitLine),
        );
        rows.row(
            &w("panel-staff-durations"),
            Some(&w("panel-staff-durations-hint")),
            Control::Switch(
                c.staff_durations,
                SideHit::Control(ControlHit::StaffDurations),
            ),
        );
        let places: Vec<String> = StaffLine::ALL.iter().map(|&l| w(l.key())).collect();
        rows.row(
            &w("panel-staff-line"),
            Some(&w("panel-staff-line-hint")),
            Control::Choice(
                places,
                StaffLine::ALL.iter().position(|&l| l == state.staff_line),
                StaffLine::ALL
                    .iter()
                    .map(|&l| SideHit::StaffLine(l))
                    .collect(),
            ),
        );
        rows.row(
            &w("panel-beat-lines"),
            Some(&w("panel-beat-lines-hint")),
            Control::Switch(c.beat_lines, SideHit::Control(ControlHit::BeatLines)),
        );
        rows.row(
            &w("panel-every-grid"),
            Some(&w("panel-every-grid-hint")),
            Control::Switch(state.every_grid, SideHit::EveryGrid),
        );
        rows.row(
            &w("panel-grid-speed"),
            Some(&w("panel-grid-speed-hint")),
            Control::Switch(state.grid_speed, SideHit::GridSpeed),
        );
        rows.row(
            &w("panel-grid-drums"),
            Some(&w("panel-grid-drums-hint")),
            Control::Switch(state.grid_drums, SideHit::GridDrums),
        );
        rows.row(
            &w("panel-drum-tracks"),
            Some(&w("panel-drum-tracks-hint")),
            Control::Switch(c.drums_always, SideHit::Control(ControlHit::DrumTracks)),
        );
        rows.row(
            &w("panel-seek-timeline"),
            Some(&w("panel-seek-timeline-hint")),
            Control::Switch(state.seek_timeline, SideHit::SeekTimeline),
        );
        rows.row(
            &w("panel-part-timelines"),
            Some(&w("panel-part-timelines-hint")),
            Control::Switch(
                c.part_timelines,
                SideHit::Control(ControlHit::PartTimelines),
            ),
        );
        // Seldom wanted, so here rather than on the Parts panel: a packaged song's parts as its
        // file has them, one a MIDI channel.
        if let Some(on) = state.by_channel {
            rows.row(
                &w("panel-by-channel"),
                Some(&w("panel-by-channel-hint")),
                Control::Switch(on, SideHit::Control(ControlHit::ByChannel)),
            );
        }
    });
}

/// The key of the words for the chords over the lyrics, `chords`.
fn lyric_chords_key(chords: LyricChords) -> &'static str {
    match chords {
        LyricChords::Off => "panel-chords-off",
        LyricChords::Chart => "panel-chords-chart",
        LyricChords::Part => "panel-chords-part",
    }
}

/// The key of the words for `chords`.
fn roll_chords_key(chords: RollChords) -> &'static str {
    match chords {
        RollChords::Off => "panel-roll-chords-off",
        RollChords::Chart => "panel-roll-chords-chart",
        RollChords::Part => "panel-roll-chords-part",
        RollChords::Detected => "panel-roll-chords-detected",
        RollChords::Struck => "panel-roll-chords-struck",
    }
}

/// The Sound section: the bank and the notes' timing.
fn sound_section(rows: &mut Rows, state: &PanelState) {
    let words = rows.words;
    let w = |id: &str| words.msg(id).into_owned();
    rows.section(PanelSection::Sound, |rows| {
        let choices = &state.bank_choices;
        let mut buttons = Vec::new();
        if choices.choose {
            buttons.push((w("panel-bank-choose"), SideHit::ChooseBank));
        }
        if choices.chosen {
            buttons.push((w("panel-bank-default"), SideHit::DefaultBank));
        }
        let control = if buttons.is_empty() {
            Control::Nothing
        } else {
            Control::Buttons(buttons)
        };
        rows.row(&w("panel-bank"), Some(&state.bank), control);
        if let Some(status) = &state.bank_status {
            rows.row(status, None, Control::Nothing);
        }
        if let Some(offer) = &choices.download {
            rows.row(
                offer,
                None,
                Control::Button(w("panel-bank-download"), SideHit::DownloadBank),
            );
        }
        let timing_value = words
            .msg_with(
                "panel-note-timing-value",
                &[("ms", signed_ms(state.note_timing_ms).into())],
            )
            .into_owned();
        rows.row(
            &w("panel-note-timing"),
            Some(&w("panel-note-timing-hint")),
            Control::Stepper(
                timing_value,
                SideHit::NoteTiming(false),
                SideHit::NoteTiming(true),
            ),
        );
    });
}

/// The MIDI out and MIDI in sections, in a build with MIDI.
fn midi_sections(rows: &mut Rows, state: &PanelState) {
    let words = rows.words;
    let w = |id: &str| words.msg(id).into_owned();
    if let Some(midi) = &state.midi {
        rows.section(PanelSection::MidiOut, |rows| {
            let name = midi
                .output
                .clone()
                .unwrap_or_else(|| w("panel-midi-builtin"));
            rows.row(
                &w("panel-midi-out"),
                Some(&name),
                Control::Button(w("panel-change"), SideHit::MidiOut),
            );
            rows.row(
                &w("panel-midi-level"),
                Some(&w("panel-midi-level-hint")),
                Control::Stepper(
                    format!("{}%", midi.level),
                    SideHit::MidiLevel(false),
                    SideHit::MidiLevel(true),
                ),
            );
            rows.row(
                &w("panel-thin"),
                Some(&w("panel-thin-hint")),
                Control::Switch(midi.thin, SideHit::Thin),
            );
        });
        rows.section(PanelSection::MidiIn, |rows| {
            let name = midi.input.clone().unwrap_or_else(|| w("panel-midi-none"));
            rows.row(
                &w("panel-midi-in"),
                Some(&name),
                Control::Button(w("panel-change"), SideHit::MidiIn),
            );
            let channels = midi
                .channels
                .clone()
                .unwrap_or_else(|| w("panel-channels-all"));
            rows.row(
                &w("panel-channels"),
                Some(&w("panel-channels-hint")),
                Control::Value(&channels),
            );
            rows.row(
                &w("panel-thru"),
                Some(&w("panel-thru-hint")),
                Control::Switch(midi.thru, SideHit::Thru),
            );
            if midi.bluetooth {
                rows.row(
                    &w("panel-bluetooth"),
                    Some(&w("panel-bluetooth-hint")),
                    Control::Button(w("panel-bluetooth-connect"), SideHit::Bluetooth),
                );
            }
        });
    }
}

/// The Language section: the app's language and whether instrument names are translated.
fn language_section(rows: &mut Rows, state: &PanelState) {
    let words = rows.words;
    let w = |id: &str| words.msg(id).into_owned();
    rows.section(PanelSection::Language, |rows| {
        rows.row(
            &w("panel-language"),
            Some(&state.language),
            Control::Button(w("panel-change"), SideHit::Language),
        );
        rows.row(
            &w("panel-instrument-names"),
            None,
            Control::Choice(
                vec![w("panel-names-translated"), w("panel-names-original")],
                Some(usize::from(!state.translate_instruments)),
                vec![
                    SideHit::InstrumentNames(true),
                    SideHit::InstrumentNames(false),
                ],
            ),
        );
    });
}

/// The Updates section: the switch for looking on its own, and Check now under this build's
/// version. Nothing when the app does not look ([`PanelState::updates`]).
fn updates_section(rows: &mut Rows, state: &PanelState) {
    let Some(updates) = &state.updates else {
        return;
    };
    let words = rows.words;
    let w = |id: &str| words.msg(id).into_owned();
    rows.section(PanelSection::Updates, |rows| {
        rows.row(
            &w("panel-updates-auto"),
            Some(&w("panel-updates-auto-hint")),
            Control::Switch(updates.auto, SideHit::UpdatesAuto),
        );
        rows.row(
            &w("panel-updates-check"),
            Some(&updates.status),
            Control::Button(w("panel-updates-check-now"), SideHit::CheckUpdates),
        );
    });
}

/// The About section: the button that takes the sample songs away, while they are installed
/// ([`PanelState::samples`]); the one that opens the Licenses page, in every copy; and, where an app
/// store asks for it ([`PanelState::privacy`]), the one that opens the privacy policy in the
/// browser.
fn about_section(rows: &mut Rows, state: &PanelState) {
    let words = rows.words;
    let w = |id: &str| words.msg(id).into_owned();
    rows.section(PanelSection::About, |rows| {
        if state.samples {
            rows.row(
                &w("panel-samples"),
                Some(&w("panel-samples-hint")),
                Control::Button(w("panel-samples-remove"), SideHit::RemoveSamples),
            );
        }
        rows.row(
            &w("panel-licenses"),
            Some(&w("panel-licenses-hint")),
            Control::Button(w("panel-licenses-open"), SideHit::Licenses),
        );
        if state.privacy {
            rows.row(
                &w("panel-privacy-policy"),
                Some(&w("panel-privacy-policy-hint")),
                Control::Button(w("panel-privacy-policy-open"), SideHit::PrivacyPolicy),
            );
        }
    });
}

fn settings(rows: &mut Rows, state: &PanelState) {
    sound_section(rows, state);
    midi_sections(rows, state);
    language_section(rows, state);
    general_section(rows, state);
    updates_section(rows, state);
    about_section(rows, state);
}

/// What is left: it depends on the device, the screen on a tablet, files and the control API on a
/// computer; with none of it, no section.
fn general_section(rows: &mut Rows, state: &PanelState) {
    let words = rows.words;
    let w = |id: &str| words.msg(id).into_owned();
    if state.screen_on.is_none() && !state.views_folder_choice && state.api.is_none() {
        return;
    }
    rows.section(PanelSection::General, |rows| {
        if let Some(chosen) = state.screen_on {
            let choices: Vec<String> = ScreenOn::ALL.iter().map(|&c| w(c.key())).collect();
            rows.row(
                &w("panel-screen-on"),
                None,
                Control::Choice(
                    choices,
                    ScreenOn::ALL.iter().position(|&c| c == chosen),
                    ScreenOn::ALL
                        .iter()
                        .map(|&c| SideHit::ScreenOn(c))
                        .collect(),
                ),
            );
        }
        if state.views_folder_choice {
            let where_ = state
                .views_folder
                .clone()
                .unwrap_or_else(|| w("panel-views-folder-none"));
            rows.row(
                &w("panel-views-folder"),
                Some(&where_),
                Control::Button(w("panel-change"), SideHit::ViewsFolder),
            );
        }
        if let Some(api) = &state.api {
            rows.row(
                &w("panel-api"),
                Some(&w("panel-api-hint")),
                Control::Choice(
                    Listening::ALL.iter().map(|&l| w(l.key())).collect(),
                    Listening::ALL.iter().position(|&l| l == api.listening),
                    Listening::ALL
                        .iter()
                        .map(|&l| SideHit::Listening(l))
                        .collect(),
                ),
            );
            if let Some(address) = &api.address {
                rows.row(
                    &w("panel-api-address"),
                    Some(address),
                    Control::Button(w("panel-api-show"), SideHit::ApiCard),
                );
            }
            let library =
                (state.song_library.clone()).unwrap_or_else(|| w("panel-song-library-none"));
            rows.row(
                &w("panel-song-library"),
                Some(&library),
                Control::Button(w("panel-change"), SideHit::SongLibrary),
            );
        }
    });
}

/// Whether `kind` is a widget a click on does something: for the tests.
#[cfg(test)]
fn takes_clicks(kind: &ui::Kind) -> bool {
    matches!(kind, ui::Kind::Button { .. } | ui::Kind::Switch { .. })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> PanelState {
        PanelState {
            controls: Controls {
                speed: 100,
                count_in: true,
                names: true,
                roll_chords: RollChords::Chart,
                ..Controls::default()
            },
            click_volume: 100,
            bank: "GeneralUser GS".into(),
            bank_status: Some("Downloading Colombo: 40%".into()),
            bank_choices: BankChoices {
                download: Some("Colombo GM GS2, 274 MB".into()),
                choose: true,
                chosen: true,
            },
            midi: Some(MidiSettings {
                bluetooth: true,
                ..MidiSettings::default()
            }),
            played_chord: Some((true, "C4".into())),
            input_keyboard: Some((true, "61 keys, C2 to C7".into())),
            language: "English".into(),
            translate_instruments: true,
            views_folder: Some("~/Dropbox/PianoMachine".into()),
            views_folder_choice: true,
            screen_on: Some(ScreenOn::Playing),
            api: Some(ApiRows::default()),
            updates: Some(UpdateRows {
                auto: true,
                status: "This is version 1.0.0".into(),
            }),
            privacy: true,
            samples: true,
            ..PanelState::default()
        }
    }

    fn lay_out(id: PanelId, touch: bool, height: f32, scroll: f32) -> SidePanelLayout {
        SidePanelLayout::new(
            &Text::debug(),
            (
                if touch {
                    Scale::touch(2.0)
                } else {
                    Scale::mouse(2.0)
                },
                sm_locale::Locale::English,
            ),
            FRect::new(0.0, 100.0, 2560.0, height),
            id,
            &state(),
            scroll,
        )
    }

    fn find(layout: &SidePanelLayout, hit: SideHit) -> FRect {
        layout
            .chrome
            .widgets
            .iter()
            .chain(&layout.rows.widgets)
            .find(|w| w.hit == Some(hit))
            .map(|w| w.rect)
            .unwrap_or_else(|| panic!("no {hit:?}"))
    }

    #[test]
    fn every_switch_and_button_of_every_panel_finds_its_click() {
        for id in [PanelId::Practice, PanelId::View, PanelId::Settings] {
            let layout = lay_out(id, false, 4000.0, 0.0);
            let hits: Vec<SideHit> = layout
                .chrome
                .widgets
                .iter()
                .chain(&layout.rows.widgets)
                .filter(|w| takes_clicks(&w.kind))
                .filter_map(|w| w.hit)
                .collect();
            assert!(hits.len() > 3, "{id:?}");
            for hit in hits {
                let r = find(&layout, hit);
                assert_eq!(
                    layout.hit(r.x + r.w / 2.0, r.y + r.h / 2.0),
                    Some(hit),
                    "{id:?}"
                );
            }
        }
    }

    #[test]
    fn each_sheet_is_its_panel_s_rows_for_it_with_a_finger_s_targets_on_a_phone() {
        // An iPhone 15 in portrait, at 3 pixels a point, touched.
        let scale = Scale::touch(3.0);
        let area = FRect::new(0.0, 177.0, 1179.0, 2379.0);
        let wanted = |sheet: Sheet| -> Vec<SideHit> {
            match sheet {
                Sheet::SpeedLoop => vec![
                    SideHit::Control(ControlHit::Slower),
                    SideHit::Control(ControlHit::Faster),
                    SideHit::Control(ControlHit::LoopA),
                ],
                Sheet::Transpose => vec![
                    SideHit::Control(ControlHit::TransposeDown),
                    SideHit::Control(ControlHit::TransposeUp),
                ],
                Sheet::Metronome => vec![
                    SideHit::Control(ControlHit::Metronome),
                    SideHit::Control(ControlHit::CountIn),
                    SideHit::ClickVolume(true),
                ],
                Sheet::View => vec![
                    SideHit::Control(ControlHit::Lyrics),
                    SideHit::Control(ControlHit::Names),
                    SideHit::Control(ControlHit::Scheme(Scheme::Part)),
                    SideHit::RollChords(RollChords::Chart),
                    SideHit::Control(ControlHit::AutoFit),
                ],
                Sheet::Sound => vec![
                    SideHit::DownloadBank,
                    SideHit::MidiOut,
                    SideHit::MidiIn,
                    SideHit::Thru,
                ],
                Sheet::Language => vec![
                    SideHit::Language,
                    SideHit::InstrumentNames(true),
                    SideHit::InstrumentNames(false),
                ],
                Sheet::Updates => vec![SideHit::UpdatesAuto, SideHit::CheckUpdates],
                Sheet::About => vec![SideHit::Licenses, SideHit::PrivacyPolicy],
            }
        };
        for sheet in Sheet::ALL {
            let layout = SidePanelLayout::sheet(
                &Text::debug(),
                (scale, sm_locale::Locale::English),
                area,
                (sheet, "Sheet"),
                &state(),
                0.0,
            );
            assert!(
                layout.panel.rect.w > area.w * 0.9,
                "{sheet:?} fills a phone"
            );
            for hit in wanted(sheet) {
                let r = find(&layout, hit);
                let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
                if y > layout.body.y + layout.body.h - scale.pt(22.0) {
                    // Scrolled out of sight, under the phone's foot.
                    continue;
                }
                // Anywhere in a 44-point square round it takes the press.
                let reach = scale.pt(21.5);
                for (dx, dy) in [
                    (0.0, 0.0),
                    (0.0, -reach),
                    (0.0, reach),
                    (-reach, 0.0),
                    (reach, 0.0),
                ] {
                    assert_eq!(layout.hit(x + dx, y + dy), Some(hit), "{sheet:?} {hit:?}");
                }
            }
            assert!(
                !layout
                    .rows
                    .widgets
                    .iter()
                    .any(|w| w.hit == Some(SideHit::ViewsFolder)),
                "{sheet:?} holds only its own rows"
            );
        }
    }

    #[test]
    fn the_bank_s_download_shows_whole_on_a_phone_its_progress_included() {
        // An iPhone 17 in portrait, touched, at a pixel a point: the debug font's line is
        // wider than the panel there, as the system font's is on the phone.
        let scale = Scale::touch(1.0);
        let area = FRect::new(0.0, 59.0, 402.0, 800.0);
        let text = Text::debug();
        let status = "Downloading Colombo GM GS2, the recommended bank: 25% of 200 MB";
        let state = PanelState {
            bank_status: Some(status.into()),
            ..state()
        };
        let layout = SidePanelLayout::sheet(
            &text,
            (scale, sm_locale::Locale::English),
            area,
            (Sheet::Sound, "MIDI and sound"),
            &state,
            0.0,
        );
        let labels: Vec<(&str, FRect)> = layout
            .rows
            .widgets
            .iter()
            .filter_map(|w| match &w.kind {
                ui::Kind::Label { text: words, .. } => Some((words.as_str(), w.rect)),
                _ => None,
            })
            .collect();
        let at = labels
            .iter()
            .position(|(words, _)| status.starts_with(words))
            .expect("the download's first line");
        let lines = &labels[at..at
            + labels[at..]
                .iter()
                .take_while(|(w, _)| status.contains(w))
                .count()];
        assert!(lines.len() > 1, "it wraps: {lines:?}");
        let said: Vec<&str> = lines.iter().map(|(words, _)| *words).collect();
        assert_eq!(said.join(" "), status, "every word shows, the progress too");
        for (words, rect) in lines {
            assert!(text.small().width(words) <= rect.w, "{words:?} is cut");
        }
        // The row is as tall as its lines: the download's offer comes under the last one.
        let last = lines.last().expect("a line").1;
        let offer = find(&layout, SideHit::DownloadBank);
        assert!(last.y + last.h <= offer.y, "{last:?} {offer:?}");
    }

    #[test]
    fn the_split_is_offered_only_while_the_chord_played_is_named() {
        let lay_out = |state: &PanelState| {
            SidePanelLayout::new(
                &Text::debug(),
                (Scale::mouse(2.0), sm_locale::Locale::English),
                FRect::new(0.0, 100.0, 2560.0, 4000.0),
                PanelId::View,
                state,
                0.0,
            )
        };
        let has = |layout: &SidePanelLayout, hit: SideHit| {
            layout.rows.widgets.iter().any(|w| w.hit == Some(hit))
        };
        let on = lay_out(&state());
        assert!(has(&on, SideHit::PlayedChord));
        assert!(has(&on, SideHit::ChordSplit(true)));

        let mut off = state();
        off.played_chord = Some((false, "C4".into()));
        let off = lay_out(&off);
        assert!(has(&off, SideHit::PlayedChord), "the switch stays");
        assert!(
            !has(&off, SideHit::ChordSplit(true)),
            "the split is for when it is named"
        );

        // A build without MIDI has no instrument to play a chord on, and no rows for it.
        let mut none = state();
        none.played_chord = None;
        let none = lay_out(&none);
        assert!(!has(&none, SideHit::PlayedChord));
        assert!(has(&none, SideHit::LastChord), "the song's own chord stays");
    }

    #[test]
    fn the_band_of_the_players_own_keyboard_has_its_switch_and_its_size() {
        let state = || PanelState {
            played_chord: Some((true, "C4".into())),
            input_keyboard: Some((true, "61 keys, C2 to C7".into())),
            ..PanelState::default()
        };
        let lay_out = |state: &PanelState| {
            SidePanelLayout::new(
                &Text::debug(),
                (Scale::mouse(2.0), sm_locale::Locale::English),
                FRect::new(0.0, 100.0, 2560.0, 4000.0),
                PanelId::View,
                state,
                0.0,
            )
        };
        let has = |layout: &SidePanelLayout, hit: SideHit| {
            layout.rows.widgets.iter().any(|w| w.hit == Some(hit))
        };
        let on = lay_out(&state());
        assert!(has(&on, SideHit::InputKeyboard));
        assert!(has(&on, SideHit::InputSize(true)));

        let mut off = state();
        off.input_keyboard = Some((false, "61 keys, C2 to C7".into()));
        let off = lay_out(&off);
        assert!(has(&off, SideHit::InputKeyboard), "the switch stays");
        assert!(
            !has(&off, SideHit::InputSize(true)),
            "the size is for when the band is drawn"
        );

        // A build without MIDI has no instrument of the player's, and no rows for it.
        let mut none = state();
        none.input_keyboard = None;
        let none = lay_out(&none);
        assert!(!has(&none, SideHit::InputKeyboard));
        assert!(!has(&none, SideHit::InputSize(true)));
    }

    #[test]
    fn a_panel_taller_than_the_window_scrolls_and_hides_what_scrolled_away() {
        let tall = lay_out(PanelId::View, true, 5000.0, 0.0);
        let short = lay_out(PanelId::View, true, 1000.0, 0.0);
        assert!((tall.content_h - short.content_h).abs() < 0.01);
        assert!(short.max_scroll() > 0.0);
        assert_eq!(tall.max_scroll(), 0.0);
        // The lyrics switch is at the top: scrolled away, a click there is not on it.
        let top = find(&short, SideHit::Control(ControlHit::Lyrics));
        let scrolled = lay_out(PanelId::View, true, 1000.0, short.max_scroll());
        assert_ne!(
            scrolled.hit(top.x + top.w / 2.0, top.y + top.h / 2.0),
            Some(SideHit::Control(ControlHit::Lyrics))
        );
        let moved = find(&scrolled, SideHit::Control(ControlHit::Lyrics));
        assert!(moved.y < short.body.y);
    }

    #[test]
    fn the_loop_row_offers_the_next_step() {
        let mut state = state();
        let layout = |state: &PanelState| {
            SidePanelLayout::new(
                &Text::debug(),
                (Scale::mouse(2.0), sm_locale::Locale::English),
                FRect::new(0.0, 100.0, 2560.0, 3000.0),
                PanelId::Practice,
                state,
                0.0,
            )
        };
        let has = |layout: &SidePanelLayout, hit: ControlHit| {
            layout
                .rows
                .widgets
                .iter()
                .any(|w| w.hit == Some(SideHit::Control(hit)))
        };
        assert!(has(&layout(&state), ControlHit::LoopA));
        state.controls.loop_a = Some(1_000_000);
        assert!(has(&layout(&state), ControlHit::LoopB));
        state.controls.loop_b = Some(9_000_000);
        let set = layout(&state);
        assert!(has(&set, ControlHit::ClearLoop) && !has(&set, ControlHit::LoopA));
    }

    #[test]
    fn the_midi_settings_step_the_level() {
        let layout = SidePanelLayout::new(
            &Text::debug(),
            (Scale::mouse(1.0), sm_locale::Locale::English),
            FRect::new(0.0, 0.0, 1280.0, 2000.0),
            PanelId::Settings,
            &state(),
            0.0,
        );
        let hits: Vec<_> = layout.rows.widgets.iter().filter_map(|w| w.hit).collect();
        assert!(hits.contains(&SideHit::MidiLevel(false)));
        assert!(hits.contains(&SideHit::MidiLevel(true)));
    }

    #[test]
    fn without_midi_the_settings_have_no_ports() {
        let layout = SidePanelLayout::new(
            &Text::debug(),
            (Scale::mouse(1.0), sm_locale::Locale::English),
            FRect::new(0.0, 0.0, 1280.0, 2000.0),
            PanelId::Settings,
            &PanelState {
                midi: None,
                ..state()
            },
            0.0,
        );
        assert!(
            !layout
                .rows
                .widgets
                .iter()
                .any(|w| w.hit == Some(SideHit::MidiOut))
        );
        assert!(
            layout
                .rows
                .widgets
                .iter()
                .any(|w| w.hit == Some(SideHit::Language))
        );
    }

    #[test]
    fn a_panel_beside_the_notes_keeps_the_full_height() {
        let short = lay_out(PanelId::Practice, false, 4000.0, 0.0);
        assert!(!short.panel.card);
        assert!((short.panel.rect.h - 4000.0).abs() < 0.01);
        assert_eq!(short.max_scroll(), 0.0);
        // A taller panel than the room keeps it all, and scrolls.
        let full = lay_out(PanelId::View, true, 1000.0, 0.0);
        assert!(!full.panel.card);
        // A scroll kept from when the rows were longer is let go.
        let kept = lay_out(PanelId::Practice, false, 4000.0, 500.0);
        let speed = SideHit::Control(ControlHit::Slower);
        assert_eq!(find(&kept, speed), find(&short, speed));
    }

    #[test]
    fn the_screen_choice_shows_only_where_it_is_offered() {
        let has_choice = |screen_on| {
            SidePanelLayout::new(
                &Text::debug(),
                (Scale::touch(2.0), sm_locale::Locale::English),
                FRect::new(0.0, 100.0, 2560.0, 4000.0),
                PanelId::Settings,
                &PanelState {
                    screen_on,
                    ..state()
                },
                0.0,
            )
            .rows
            .widgets
            .iter()
            .any(|w| w.hit == Some(SideHit::ScreenOn(ScreenOn::Always)))
        };
        assert!(has_choice(Some(ScreenOn::Playing)), "on a tablet");
        assert!(!has_choice(None), "not on a computer");
    }

    #[test]
    fn by_channel_is_the_view_panel_s_for_a_packaged_song() {
        let switch = |by_channel| {
            SidePanelLayout::new(
                &Text::debug(),
                (Scale::touch(2.0), sm_locale::Locale::English),
                FRect::new(0.0, 100.0, 2560.0, 4000.0),
                PanelId::View,
                &PanelState {
                    by_channel,
                    ..state()
                },
                0.0,
            )
            .rows
            .widgets
            .iter()
            .find(|w| w.hit == Some(SideHit::Control(ControlHit::ByChannel)))
            .map(|w| w.kind.clone())
        };
        assert!(switch(None).is_none(), "a loose file has nothing to switch");
        assert!(matches!(
            switch(Some(true)),
            Some(Kind::Switch { on: true, .. })
        ));
        assert!(matches!(
            switch(Some(false)),
            Some(Kind::Switch { on: false, .. })
        ));
    }

    #[test]
    fn the_views_folder_shows_only_where_it_can_be_changed() {
        let has_folder = |views_folder_choice| {
            SidePanelLayout::new(
                &Text::debug(),
                (Scale::touch(2.0), sm_locale::Locale::English),
                FRect::new(0.0, 100.0, 2560.0, 4000.0),
                PanelId::Settings,
                &PanelState {
                    views_folder_choice,
                    ..state()
                },
                0.0,
            )
            .rows
            .widgets
            .iter()
            .any(|w| w.hit == Some(SideHit::ViewsFolder))
        };
        assert!(has_folder(true), "on a computer");
        assert!(!has_folder(false), "not on a tablet");
    }

    fn has(layout: &SidePanelLayout, hit: SideHit) -> bool {
        layout
            .chrome
            .widgets
            .iter()
            .chain(&layout.rows.widgets)
            .any(|w| w.hit == Some(hit))
    }

    #[test]
    fn every_section_heading_folds_its_rows_away() {
        for (id, section, row) in [
            (
                PanelId::View,
                PanelSection::Lyrics,
                SideHit::Control(ControlHit::Lyrics),
            ),
            (PanelId::View, PanelSection::Chords, SideHit::LastChord),
            (PanelId::Settings, PanelSection::Sound, SideHit::ChooseBank),
            (PanelId::Settings, PanelSection::MidiIn, SideHit::MidiIn),
            (
                PanelId::Settings,
                PanelSection::General,
                SideHit::Listening(Listening::Off),
            ),
            (
                PanelId::Settings,
                PanelSection::Updates,
                SideHit::CheckUpdates,
            ),
            (
                PanelId::Settings,
                PanelSection::About,
                SideHit::PrivacyPolicy,
            ),
        ] {
            let open = lay_out(id, false, 4000.0, 0.0);
            let heading = find(&open, SideHit::Fold(section));
            assert_eq!(
                open.hit(heading.x + 4.0, heading.y + heading.h / 2.0),
                Some(SideHit::Fold(section)),
                "{section:?}: the whole heading takes the click"
            );
            assert!(has(&open, row), "{section:?} open");
            let folded = SidePanelLayout::new(
                &Text::debug(),
                (Scale::mouse(2.0), sm_locale::Locale::English),
                FRect::new(0.0, 100.0, 2560.0, 4000.0),
                id,
                &PanelState {
                    folded: vec![section],
                    ..state()
                },
                0.0,
            );
            assert!(has(&folded, SideHit::Fold(section)), "the heading stays");
            assert!(!has(&folded, row), "{section:?} folded");
            assert!(folded.content_h < open.content_h);
        }
    }

    #[test]
    fn the_header_folds_every_section_or_unfolds_them_all() {
        let open = lay_out(PanelId::View, false, 4000.0, 0.0);
        assert!(has(&open, SideHit::FoldAll(true)), "all open: fold them");
        let one = SidePanelLayout::new(
            &Text::debug(),
            (Scale::mouse(2.0), sm_locale::Locale::English),
            FRect::new(0.0, 100.0, 2560.0, 4000.0),
            PanelId::View,
            &PanelState {
                folded: vec![PanelSection::Notes],
                ..state()
            },
            0.0,
        );
        assert!(has(&one, SideHit::FoldAll(false)), "one folded: unfold all");
        // A section of the other panel folded is not this one's.
        let other = SidePanelLayout::new(
            &Text::debug(),
            (Scale::mouse(2.0), sm_locale::Locale::English),
            FRect::new(0.0, 100.0, 2560.0, 4000.0),
            PanelId::View,
            &PanelState {
                folded: vec![PanelSection::Sound],
                ..state()
            },
            0.0,
        );
        assert!(has(&other, SideHit::FoldAll(true)));
        let practice = lay_out(PanelId::Practice, false, 4000.0, 0.0);
        assert!(!has(&practice, SideHit::FoldAll(true)), "no sections");
        // Every section of the View panel is the View panel's, and so on.
        for section in PanelSection::ALL {
            let layout = lay_out(section.panel(), false, 4000.0, 0.0);
            assert!(has(&layout, SideHit::Fold(section)), "{section:?}");
            assert_eq!(PanelSection::from_name(section.name()), Some(section));
        }
    }

    #[test]
    fn the_last_chord_is_offered_only_with_chords_on_the_lanes() {
        let mut off = state();
        off.controls.roll_chords = RollChords::Off;
        let layout = SidePanelLayout::new(
            &Text::debug(),
            (Scale::mouse(2.0), sm_locale::Locale::English),
            FRect::new(0.0, 100.0, 2560.0, 4000.0),
            PanelId::View,
            &off,
            0.0,
        );
        assert!(!has(&layout, SideHit::LastChord));
        assert!(has(
            &lay_out(PanelId::View, false, 4000.0, 0.0),
            SideHit::LastChord
        ));
    }

    #[test]
    fn the_screen_is_kept_on_as_chosen() {
        for (choice, paused, playing) in [
            (ScreenOn::Never, false, false),
            (ScreenOn::Playing, false, true),
            (ScreenOn::Always, true, true),
        ] {
            assert_eq!(choice.keeps_on(false), paused, "{choice:?} paused");
            assert_eq!(choice.keeps_on(true), playing, "{choice:?} playing");
            assert_eq!(ScreenOn::from_name(choice.name()), Some(choice));
        }
    }

    #[test]
    fn wait_mode_s_switch_needs_a_midi_input_and_a_build_with_midi() {
        let wait = SideHit::Control(ControlHit::Wait);
        let practice = |controls: Controls| {
            SidePanelLayout::new(
                &Text::debug(),
                (Scale::mouse(1.0), sm_locale::Locale::English),
                FRect::new(0.0, 0.0, 1280.0, 2000.0),
                PanelId::Practice,
                &PanelState {
                    controls,
                    ..state()
                },
                0.0,
            )
        };
        let says = |layout: &SidePanelLayout, words: &str| {
            layout
                .rows
                .widgets
                .iter()
                .any(|w| matches!(&w.kind, Kind::Label { text, .. } if text == words))
        };
        let with = |midi, wait_input| Controls {
            midi,
            wait_input,
            wait: true,
            ..state().controls
        };
        let any = SideHit::WaitOctaves(WaitOctaves::Any);
        let slow = SideHit::WaitChord(WaitChord::Slow);
        let layout = practice(with(true, true));
        assert!(has(&layout, wait) && says(&layout, "Wait for me"));
        assert!(has(&layout, any) && says(&layout, "Octaves"));
        assert!(has(&layout, slow) && says(&layout, "Chord time"));
        let one = SideHit::WaitDoubles(WaitDoubles::One);
        assert!(has(&layout, one) && says(&layout, "Doubled notes"));
        let (a, b) = (
            Letter::from_index(0).unwrap(),
            Letter::from_index(1).unwrap(),
        );
        assert!(
            !has(&layout, SideHit::WaitLane(a)),
            "no lanes said, no choice"
        );
        let lanes = SidePanelLayout::new(
            &Text::debug(),
            (Scale::mouse(1.0), sm_locale::Locale::English),
            FRect::new(0.0, 0.0, 1280.0, 2000.0),
            PanelId::Practice,
            &PanelState {
                controls: with(true, true),
                wait_lanes: vec![Some(false), None, Some(true)],
                ..state()
            },
            0.0,
        );
        assert!(says(&lanes, "Wait on"));
        assert!(has(&lanes, SideHit::WaitLane(a)) && !has(&lanes, SideHit::WaitLane(b)));
        assert!(has(
            &lanes,
            SideHit::WaitLane(Letter::from_index(2).unwrap())
        ));
        assert!(says(&lanes, "Both hands") && has(&lanes, SideHit::BothHands));
        assert!(!says(&lanes, "And on"), "one hand: no second lane");
        // Both hands: the second lane chosen on its own row.
        let c = Letter::from_index(2).unwrap();
        let both = SidePanelLayout::new(
            &Text::debug(),
            (Scale::mouse(1.0), sm_locale::Locale::English),
            FRect::new(0.0, 0.0, 1280.0, 2000.0),
            PanelId::Practice,
            &PanelState {
                controls: with(true, true),
                wait_lanes: vec![Some(true), None, Some(true)],
                both_hands: true,
                second_wait: Some(c),
                ..state()
            },
            0.0,
        );
        assert!(says(&both, "And on") && has(&both, SideHit::SecondWaitLane(a)));
        assert!(has(&both, SideHit::SecondWaitLane(c)));
        // No input: greyed out, nothing to switch, and the hint says why.
        let layout = practice(with(true, false));
        assert!(!has(&layout, wait) && !has(&layout, any) && !has(&layout, slow));
        assert!(says(&layout, "Wait for me") && says(&layout, "Needs a MIDI input"));
        // No MIDI in the build: no row at all.
        let layout = practice(with(false, true));
        assert!(!has(&layout, wait) && !says(&layout, "Wait for me"));
        assert!(!has(&layout, any));
    }

    #[test]
    fn the_practice_panel_switches_the_hit_line_and_darkening_too() {
        for midi in [true, false] {
            let layout = SidePanelLayout::new(
                &Text::debug(),
                (Scale::mouse(1.0), sm_locale::Locale::English),
                FRect::new(0.0, 0.0, 1280.0, 2000.0),
                PanelId::Practice,
                &PanelState {
                    controls: Controls {
                        midi,
                        ..state().controls
                    },
                    ..state()
                },
                0.0,
            );
            assert!(has(&layout, SideHit::HitLine), "midi {midi}");
            assert!(
                has(&layout, SideHit::Control(ControlHit::DimSounding)),
                "midi {midi}"
            );
        }
    }

    #[test]
    fn the_practice_panel_switches_the_reading_aids_too() {
        let layout = lay_out(PanelId::Practice, false, 2000.0, 0.0);
        for hit in [
            ControlHit::Names,
            ControlHit::StaffNames,
            ControlHit::StaffNoteColors,
            ControlHit::StaffDurations,
            ControlHit::NeckNames,
        ] {
            assert!(has(&layout, SideHit::Control(hit)), "{hit:?}");
        }
    }
}
