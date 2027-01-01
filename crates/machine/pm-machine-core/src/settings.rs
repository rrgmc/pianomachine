//! `settings.json`: what the app remembers between runs.
//!
//! One file in the per-user config folder (`%APPDATA%\PianoMachine\settings.json` on Windows), as
//! KaraokeMachine's. **Every field has a default and nothing is required**: a file from an older
//! build, edited by hand or deleted still starts the app, with missing keys at their defaults and
//! unknown ones ignored. A file that does not parse is kept as `settings.json.bad` and the defaults
//! are used.
//!
//! The file is written when the person changes a setting in the app, not at the start. A command
//! line switch applies to its run only and is not written. `PM_SETTINGS` names another file for
//! this run, and set but empty keeps none, so tests and trial runs leave a person's settings alone.
//! The codes of the home network are parted from it into a file of their own (`crate::codes`).
//! Recent and the favorites are not here, but in `song-lists.json` beside it (`crate::song_lists`).

use std::path::{Path, PathBuf};

use pm_display::{
    Listening, LyricChords, LyricsPosition, PanelSection, RollChords, Scheme, ScreenOn, SheetSize,
    StaffLine, WaitChord, WaitDoubles, WaitOctaves,
};
use serde::{Deserialize, Serialize};

use crate::codes::Codes;

/// The environment variable naming the file this run's settings live in.
pub const ENV: &str = "PM_SETTINGS";

/// The settings shape this build writes. 2: Chord keys in note colors on at first, an older
/// file's off read as on once ([`Settings::settled`]).
pub const CURRENT_SETTINGS_VERSION: u32 = 2;

fn current_settings_version() -> u32 {
    CURRENT_SETTINGS_VERSION
}

/// Everything the app remembers: the switches of the control strip that are the player's, not
/// a song's. The speed, the transpose, the loop and the parts belong to the song open, and are not
/// here.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Which settings shape this file was written in.
    #[serde(default = "current_settings_version")]
    pub settings_version: u32,
    /// The metronome and the count-in.
    pub practice: PracticeSettings,
    /// What the screen shows.
    pub display: DisplaySettings,
    /// What MIDI out remembers. Kept whether or not this build has the `midi` feature, so a
    /// build without it does not drop what a build with it wrote.
    pub midi: MidiSettings,
    /// The API: who it listens to, and the code the home network gives.
    pub api: ApiSettings,
    /// Whether the app looks for a newer release, and what it remembers of the last look.
    pub updates: UpdateSettings,
    /// The language the app speaks, as a tag (`en`, `pt-BR`), chosen with Ctrl+L. Unset follows
    /// the system's; a tag this build has no catalog for reads as unset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    /// The views folder, where the song views live, chosen in the Views list; when none,
    /// `views::default_folder`'s.
    pub views_folder: Option<String>,
    /// The sound bank file chosen in the Settings panel; when none, the downloaded Colombo bank,
    /// else the bundled one. `--soundfont` and `PM_SOUNDFONT` win over it for their run.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub soundfont: Option<String>,
    /// What the person answered when asked about downloading the recommended bank: `true` until it
    /// is in, so a download cut short starts again, and `false` for Not now. Unset, with no bank
    /// here, they are asked (`crate::bank`). Forgotten once the bank is in, so a device that these
    /// settings are restored to, without the bank, asks too; one asked for and not in yet is
    /// forgotten there ([`Settings::on_a_new_device`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank_download: Option<bool>,
    /// The songs opened from the song list, most recent first, by their catalog key
    /// (`pm_pkg::CatalogSong::key`), as kept before they had a file of their own: read only, to
    /// move into that file (`crate::song_lists`), and never written again.
    #[serde(skip_serializing)]
    pub recent: Vec<String>,
    /// The songs starred before favorites had folders, by their catalog key: read only, to
    /// become the first folder's ([`Settings::take_favorites`]), and never written again.
    #[serde(skip_serializing)]
    pub favorites: Vec<String>,
    /// The favorites' folders, as kept before they had a file of their own: read only, to move
    /// into that file (`crate::song_lists`), and never written again.
    #[serde(skip_serializing)]
    pub favorite_folders: Vec<FavoriteFolder>,
    /// The only language whose songs the song list shows (`pt`), chosen with its language chip;
    /// unset shows every song.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub song_language: Option<String>,
    /// The folder of the MIDI or KAR file opened last with the song list's Open a file, where
    /// its file dialog starts next time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub song_folder: Option<String>,
    /// The folders of loose MIDI and KAR files read by the song list's Folder, most recent first,
    /// at most [`SONG_FOLDERS_MOST`]. **The first is the folder open**, which the next run opens
    /// again; the rest are offered in the folders list. Empty means no folder is open.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub song_folders: Vec<String>,
    /// The song library this device uses beside its own songs, if one
    /// (`docs/decisions/library.md`): its copy is below the data folder's `library`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub library: Option<crate::library::LibraryChoice>,
    /// The app controlled last as a remote (*Remote* on the song list), offered again there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote: Option<crate::remote::RemoteTarget>,
    /// The codes of the apps controlled, by their ids (`pm_api::discover`): an app found on the
    /// home network whose code is here is connected to at once, at whatever address it has now.
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub remote_codes: std::collections::BTreeMap<String, String>,
    /// Whether the settings file itself held codes of the home network, as an older build writes
    /// it: the app then writes it at the start, which parts them (`crate::codes`).
    #[serde(skip)]
    pub held_codes: bool,
}

/// The API: who it listens to (*Playing from outside* in Settings), and the code the home network
/// is asked for.
///
/// **Off until the person chooses otherwise, but on a television**, which starts on the home
/// network since no song reaches it any other way ([`ApiSettings::listening`]). See `The app has an
/// API on the home network` in `docs/decisions/interface.md`.
///
/// **Older files read as before**: a file from before the choice has only `on`, the switch that
/// listened on this device, so `on` alone reads as [`Listening::ThisDevice`]. `on` is still
/// written, true unless off, so an older build reads a newer file as near as it can.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ApiSettings {
    /// Whether the app listens: the old switch, read when [`ApiSettings::reach`] is unset, and
    /// written beside it.
    pub on: bool,
    /// Who the app listens to, by [`Listening::name`], once chosen in Settings; unset follows
    /// `on`, and the device's default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reach: Option<String>,
    /// What the home network gives: the six digits made at the first start and kept, or a
    /// password the person chose on the admin page ([`ApiSettings::chosen`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Whether [`ApiSettings::code`] is a password the person chose, which the app's screen never
    /// shows, rather than the code it made.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub chosen: bool,
    /// The app's id, which it announces itself by on the home network (`pm_api::discover`), made
    /// at the first start and kept, so a remote knows it again at another address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

impl ApiSettings {
    /// Who the app listens to: the choice made in Settings; else the old switch, on this device;
    /// else nothing, but the home network on a `television`.
    #[must_use]
    pub fn listening(&self, television: bool) -> Listening {
        match self.reach.as_deref().and_then(Listening::from_name) {
            Some(chosen) => chosen,
            None if self.on => Listening::ThisDevice,
            None if television => Listening::HomeNetwork,
            None => Listening::Off,
        }
    }

    /// Remembers `listening` as chosen in Settings, and the old switch with it.
    pub fn choose(&mut self, listening: Listening) {
        self.reach = Some(listening.name().to_owned());
        self.on = listening != Listening::Off;
    }

    /// The code, made with `make` when there is none or what is kept is not one: six digits, or a
    /// password the person chose ([`pm_api::auth::is_password`]). Says whether it was made, so the
    /// settings are written.
    pub fn code_or(&mut self, make: impl FnOnce() -> String) -> (String, bool) {
        let kept = |c: &&String| {
            if self.chosen {
                pm_api::auth::is_password(c)
            } else {
                c.len() == 6 && c.bytes().all(|b| b.is_ascii_digit())
            }
        };
        if let Some(code) = self.code.as_ref().filter(kept) {
            return (code.clone(), false);
        }
        self.new_code(make)
    }

    /// Keeps `password`, a password the person chose on the admin page, as the code.
    pub fn choose_password(&mut self, password: &str) {
        self.code = Some(password.to_owned());
        self.chosen = true;
    }

    /// Drops what was kept, a password the person chose included, for a code made with `make`:
    /// the address card's New code. Says it was made, as [`ApiSettings::code_or`] does.
    pub fn new_code(&mut self, make: impl FnOnce() -> String) -> (String, bool) {
        let code = make();
        self.code = Some(code.clone());
        self.chosen = false;
        (code, true)
    }

    /// The id, made with [`pm_api::discover::new_id`] when there is none or what is kept is not
    /// one. Says whether it was made, so the settings are written.
    pub fn id_or_new(&mut self) -> (String, bool) {
        if let Some(id) = self.id.as_ref().filter(|id| pm_api::discover::is_id(id)) {
            return (id.clone(), false);
        }
        let id = pm_api::discover::new_id();
        self.id = Some(id.clone());
        (id, true)
    }
}

/// Looking for a newer release: the state `update-check` takes and gives back (`crate::updates`).
///
/// **On unless the person turns it off**: a look is one small download a day at most, and the
/// person learns of fixes they would otherwise never hear of. See `The app says when a newer release
/// is out` in `docs/decisions/distribution.md`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdateSettings {
    /// Whether the app looks on its own, as the Settings switch leaves it. Check now looks either
    /// way.
    pub auto: bool,
    /// When a release's `update.json` was last read, in seconds since 1970 (UTC); `None` before
    /// the first. An automatic look waits a day after it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_check: Option<u64>,
    /// A version the person chose to skip: automatic looks say nothing of it, or of an older one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skipped_version: Option<String>,
}

impl Default for UpdateSettings {
    fn default() -> Self {
        Self {
            auto: true,
            last_check: None,
            skipped_version: None,
        }
    }
}

/// A favorites folder: a name and the songs in it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FavoriteFolder {
    /// What the folder is called, as its filter says it; **empty for the first folder, the one
    /// made when there is none, until the person renames it**. That one is said from the catalog
    /// (`favorites-first-folder`) whenever it is shown ([`Self::shown_name`]), so it follows the
    /// app's language, even after a change of it. A person's names are never empty.
    pub name: String,
    /// The songs in it, by their catalog key (`pm_pkg::CatalogSong::key`), in the order added.
    pub songs: Vec<String>,
}

impl FavoriteFolder {
    /// The first folder, unnamed, holding `songs`.
    pub fn first(songs: Vec<String>) -> Self {
        Self {
            name: String::new(),
            songs,
        }
    }

    /// Whether this is the first folder, never renamed, its name said in the app's language.
    pub fn is_first(&self) -> bool {
        self.name.is_empty()
    }

    /// What the folder is called on the screen: its name, or the first folder's in the app's
    /// language now.
    pub fn shown_name(&self) -> String {
        self.name_in(crate::words::locale())
    }

    /// What the folder is called in `locale`: its name, or the first folder's in that language.
    pub fn name_in(&self, locale: sm_locale::Locale) -> String {
        if self.is_first() {
            crate::words::messages(locale)
                .msg(crate::song_lists::FIRST_FOLDER)
                .into_owned()
        } else {
            self.name.clone()
        }
    }
}

/// Whether `name` is the first folder's name in some language ("Favorites", "Favoritas"): what
/// builds before the unnamed first folder named it, in the language of the day.
pub fn is_first_name(name: &str) -> bool {
    sm_locale::Locale::ALL
        .iter()
        .any(|&locale| crate::words::messages(locale).msg(crate::song_lists::FIRST_FOLDER) == name)
}

/// Makes every folder an older build named as the first folder is in some language
/// ([`is_first_name`]) one unnamed first folder, said in the language now: the one unnamed
/// already, else the first so named, keeps its place, and the others' songs go into it after its
/// own, none twice. Two apps, or two languages, each made a first folder of their own
/// ("Favoritas" and "Favorites"), which would otherwise show as the same name twice.
pub fn adopt_first(folders: &mut Vec<FavoriteFolder>) {
    let first_like = |f: &FavoriteFolder| f.is_first() || is_first_name(&f.name);
    let Some(at) = folders
        .iter()
        .position(FavoriteFolder::is_first)
        .or_else(|| folders.iter().position(first_like))
    else {
        return;
    };
    let mut first = FavoriteFolder::first(Vec::new());
    let mut place = 0;
    let mut kept = Vec::with_capacity(folders.len());
    let mut others = Vec::new();
    for (i, folder) in std::mem::take(folders).into_iter().enumerate() {
        if i == at {
            place = kept.len();
            first.songs = folder.songs;
            kept.push(FavoriteFolder::default());
        } else if first_like(&folder) {
            others.push(folder);
        } else {
            kept.push(folder);
        }
    }
    for song in others.into_iter().flat_map(|folder| folder.songs) {
        if !first.songs.contains(&song) {
            first.songs.push(song);
        }
    }
    kept[place] = first;
    *folders = kept;
}

/// A window's place on the desktop.
///
/// Window coordinates rather than pixels, which is what SDL both reports and takes, so a rect read
/// on a high-density display goes back onto it at the same size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowRect {
    /// The top-left corner, or `None` for centered on the primary display.
    pub position: Option<(i32, i32)>,
    /// Width.
    pub width: u32,
    /// Height.
    pub height: u32,
}

/// How many songs the song list's Recent keeps.
pub const RECENT_MOST: usize = 50;

/// How many folders of loose files the song list's folders list keeps.
pub const SONG_FOLDERS_MOST: usize = 10;

/// Where the left hand ends at first, for the chord played on a MIDI instrument: middle C, where
/// a pianist's hands part.
pub const DEFAULT_CHORD_SPLIT: u8 = 60;

/// The note timings the person may set, in milliseconds: wide enough later for Bluetooth
/// headphones, whose delay the device does not always report, and earlier for a television's
/// picture processing, 50 to 100 ms in game mode and up to about 200 ms out of it.
pub const NOTE_TIMING_RANGE: std::ops::RangeInclusive<i16> = -300..=300;

/// How far one step of the note timing moves it, in milliseconds: under what a player tells apart.
pub const NOTE_TIMING_STEP: i16 = 10;

/// The keys the split may be set to: the 88 of a piano, so it cannot be put where no instrument
/// reaches.
pub const CHORD_SPLIT_RANGE: std::ops::RangeInclusive<u8> = 21..=108;

/// The usual sizes of a musical keyboard, for the band of the player's own keyboard: how many
/// keys it has, and the key its lowest one is.
/// The View panel steps through these; any other range at all is set with `--input-keys` or in
/// the settings file.
pub const INPUT_SIZES: [(u8, u8); 6] = [
    (25, 48), // C3 to C5
    (37, 36), // C2 to C5
    (49, 36), // C2 to C6
    (61, 36), // C2 to C7
    (76, 28), // E1 to G7
    (88, 21), // A0 to C8
];

/// The lowest key of the keyboard a player has at first: a 61-key instrument, C2 to C7, the
/// commonest size.
pub const DEFAULT_INPUT_FIRST: u8 = 36;

/// Its highest key.
pub const DEFAULT_INPUT_LAST: u8 = 96;

impl Default for Settings {
    fn default() -> Self {
        Self {
            settings_version: CURRENT_SETTINGS_VERSION,
            practice: PracticeSettings::default(),
            display: DisplaySettings::default(),
            midi: MidiSettings::default(),
            api: ApiSettings::default(),
            updates: UpdateSettings::default(),
            locale: None,
            views_folder: None,
            soundfont: None,
            bank_download: None,
            recent: Vec::new(),
            favorites: Vec::new(),
            favorite_folders: Vec::new(),
            song_language: None,
            song_folder: None,
            song_folders: Vec::new(),
            library: None,
            remote: None,
            remote_codes: std::collections::BTreeMap::new(),
            held_codes: false,
        }
    }
}

impl Settings {
    /// Takes the favorites' folders this file held, leaving none: with no folders kept but the
    /// songs starred before favorites had folders, the first folder holding them; with neither,
    /// none. A first folder these files named in a language is taken for the unnamed one
    /// ([`adopt_first`]).
    pub fn take_favorites(&mut self) -> Vec<FavoriteFolder> {
        let old = std::mem::take(&mut self.favorites);
        let mut folders = std::mem::take(&mut self.favorite_folders);
        if folders.is_empty() && !old.is_empty() {
            return vec![FavoriteFolder::first(old)];
        }
        adopt_first(&mut folders);
        folders
    }

    /// Whether this file still holds Recent or favorites, from before they had a file of their
    /// own (`crate::song_lists`).
    pub fn holds_song_lists(&self) -> bool {
        !(self.recent.is_empty() && self.favorites.is_empty() && self.favorite_folders.is_empty())
    }
}

/// The metronome and the count-in, and how wait mode takes the player's notes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PracticeSettings {
    /// Whether a click sounds on every beat (M).
    pub metronome: bool,
    /// Whether playing from the start or from A counts a bar in first (Shift+M).
    pub count_in: bool,
    /// How loud the clicks are, in percent of their own level.
    pub click_volume: u16,
    /// In which octaves wait mode takes a note awaited, by [`WaitOctaves::name`]: a property of
    /// the player's keyboard, so it carries from song to song.
    pub wait_octaves: String,
    /// How long apart wait mode takes the keys of one chord, by [`WaitChord::name`]: how far
    /// along the player is, so it carries from song to song.
    pub wait_chord: String,
    /// Which keys of a note doubled in a chord wait mode goes on without, by
    /// [`WaitDoubles::name`]: the player's, so it carries from song to song. Empty in a file from
    /// before it, which said only `wait_bass`.
    pub wait_doubles: String,
    /// Whether wait mode went on without a chord's doubled bass, from before `wait_doubles`:
    /// read, to be taken for `no-bass`, and never written.
    #[serde(skip_serializing)]
    pub wait_bass: bool,
}

impl Default for PracticeSettings {
    fn default() -> Self {
        Self {
            metronome: false,
            count_in: true,
            click_volume: 100,
            wait_octaves: WaitOctaves::default().name().to_owned(),
            wait_chord: WaitChord::default().name().to_owned(),
            // Empty, not the default's name: a file without it may still say `wait_bass`.
            wait_doubles: String::new(),
            wait_bass: false,
        }
    }
}

impl PracticeSettings {
    /// In which octaves wait mode takes a note; an unknown name is the default (`near`).
    pub fn wait_octaves(&self) -> WaitOctaves {
        WaitOctaves::from_name(&self.wait_octaves).unwrap_or_default()
    }

    /// Sets in which octaves wait mode takes a note.
    pub fn set_wait_octaves(&mut self, octaves: WaitOctaves) {
        octaves.name().clone_into(&mut self.wait_octaves);
    }

    /// How long apart wait mode takes a chord's keys; an unknown name is the default (`1s`).
    pub fn wait_chord(&self) -> WaitChord {
        WaitChord::from_name(&self.wait_chord).unwrap_or_default()
    }

    /// Sets how long apart wait mode takes a chord's keys.
    pub fn set_wait_chord(&mut self, chord: WaitChord) {
        chord.name().clone_into(&mut self.wait_chord);
    }

    /// Which keys of a note doubled in a chord wait mode goes on without; with none named, the
    /// older `wait_bass` (`no-bass` if it was on), else the default (`all`).
    pub fn wait_doubles(&self) -> WaitDoubles {
        WaitDoubles::from_name(&self.wait_doubles).unwrap_or(if self.wait_bass {
            WaitDoubles::NoBass
        } else {
            WaitDoubles::default()
        })
    }

    /// Sets which keys of a note doubled in a chord wait mode goes on without.
    pub fn set_wait_doubles(&mut self, doubles: WaitDoubles) {
        doubles.name().clone_into(&mut self.wait_doubles);
        self.wait_bass = false;
    }
}

/// What MIDI out remembers. The ports, thru and thinning are not here: they are a choice for
/// the run, while the level balances the song against an instrument that stays the same from
/// one run to the next.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MidiSettings {
    /// How loud the song is sent to the MIDI output, in percent of what it says (Shift+[ and
    /// Shift+]). A value outside what the app offers is held to it when it is read
    /// (`pm_midi::Level::new`), so a hand-edited file cannot silence the port.
    pub level: u16,
}

impl Default for MidiSettings {
    fn default() -> Self {
        Self { level: 100 }
    }
}

/// What the screen shows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DisplaySettings {
    /// Whether the lyrics are shown (L).
    pub lyrics: bool,
    /// Where the lyrics' strip sits in the compact layout: `top` (default) or `bottom`.
    pub lyrics_position: String,
    /// Whether the lyrics above the notes take two lines, one above the other, instead of one
    /// line side by side (the View panel).
    pub lyrics_two_lines: bool,
    /// How large the letters of a chord sheet are (the View panel), as `--sheet-size` names it:
    /// `small`, `medium` (default) or `large`.
    pub sheet_size: String,
    /// Whether falling notes carry their names (K).
    pub note_names: bool,
    /// Whether every note of a run of one key is named, not only the first (Shift+K).
    pub repeated_names: bool,
    /// Whether the keys fit the section of the song being played (Z), rather than the whole song.
    pub auto_fit: bool,
    /// Whether the row of drum pads is shown across the foot of the screen whenever the song has
    /// drums (D), rather than only under the all-parts grid.
    ///
    /// A key that is left unread: `narrow_lanes`, which kept the tracks of the drum strip beside
    /// the keys at their narrowest. That strip is gone.
    pub drums_always: bool,
    /// Whether the Parts panel shows each part's timeline faintly under its name (G). On at first.
    ///
    /// A new key: `part_timelines`, which drew the timelines in place of the roles and was off at
    /// first, is left unread, so a file that saved it off does not hide these.
    pub part_timelines_under_names: bool,
    /// Whether the Parts panel is slim (its header's width button): names only, with the lane
    /// and the role on each row. True at first on a touch screen ([`SLIM_AT_FIRST`]).
    pub parts_slim: bool,
    /// Whether the Lanes panel is slim (its header's width button): narrower width, with each
    /// unfolded part's controls opening on a line under its name. True at first on a touch screen
    /// ([`SLIM_AT_FIRST`]).
    pub lanes_slim: bool,
    /// Whether the Lanes panel is being edited (its header's Edit): each lane's *Add a part*, *New
    /// lane* and the parts on no lane show. On at first.
    pub lanes_editing: bool,
    /// The window's width, in window coordinates.
    ///
    /// **Written back when the app closes in a plain window**, with [`Self::height`], [`Self::x`]
    /// and [`Self::y`], so the window opens where it was left; only where the rect changed. A
    /// device never writes it. See `The window opens where it was left` in
    /// `docs/decisions/interface.md`.
    pub width: u32,
    /// The window's height. See [`Self::width`].
    pub height: u32,
    /// The left edge of the window, in desktop coordinates. `None` centers it.
    ///
    /// Only a pair with [`Self::y`] places the window, and a pair that lands on no connected
    /// display is ignored, so a monitor that has been unplugged cannot hold the window off screen.
    pub x: Option<i32>,
    /// The top edge of the window. See [`Self::x`].
    pub y: Option<i32>,
    /// How notes are colored (Shift+F1, Shift+F2, Shift+F4), as `--colors` names it: `pitch` or `part`.
    pub colors: String,
    /// Whether every note color is drawn softened, at 45% of its brightness (Shift+F3).
    pub soft_colors: bool,
    /// Whether the falling notes say how hard they are struck (the View panel): a strong note
    /// marked by a white triangle, and, with the colors by pitch, a soft one lighter. Off at
    /// first.
    pub note_strength: bool,
    /// Whether a falling note goes dark once it starts sounding, so the notes still to play
    /// stand out (the View panel). Off at first.
    pub dim_sounding: bool,
    /// Whether a note its channel bends shows the key it is bent to, as a note of its own with an
    /// arrow into it, and lights that key as it sounds (the View panel). On at first: a file
    /// without the key reads it on.
    pub bends: bool,
    /// Whether a bend to the next key joins the two notes in one box cut corner to corner,
    /// rather than an arrow (the View panel). Off at first.
    pub bend_join: bool,
    /// Whether a lane of chords lights its keys in the notes' colors, by the scheme the notes
    /// are colored by, rather than in blue (the View panel). On at first: a file without the key
    /// reads it on, and so does one of settings version 1, when it was off at first, once.
    pub chord_note_colors: bool,
    /// Whether a staff chord lane colors its noteheads in the notes' colors rather than in blue
    /// (the View panel). Off at first.
    pub staff_note_colors: bool,
    /// Whether the dots and rings on a guitar or ukulele lane's neck carry their notes' letters
    /// (the View panel), apart from the note names on the falling notes. Off at first.
    pub neck_names: bool,
    /// Whether a staff chord lane's noteheads carry their notes' letters beside them (the View
    /// panel), apart from the note names on the falling notes. Off at first.
    pub staff_names: bool,
    /// Whether a staff lane of notes writes each note's length as a note value (half, quarter,
    /// eighth…) rather than a line as long as it lasts (the View panel). On at first.
    pub staff_durations: bool,
    /// Whether a lane of chords shows a slash chord's bass under the chord where the lane does
    /// not say (the View panel). On at first: the bass is part of a slash chord.
    pub chord_bass: bool,
    /// Whether the song list shows the songs as a table rather than a grid.
    pub song_table: bool,
    /// Whether the General MIDI instrument names that name a part are said in the app's language
    /// (Ctrl+Shift+L), rather than in their original English.
    pub translate_instruments: bool,
    /// Whether chords are drawn over a song's lyrics (the View panel).
    pub chords: bool,
    /// Which chords [`Self::chords`] draws over the lyrics, as `--chords` names them: `chart`, the
    /// symbols the song marks, or `part`, those found in its chord part. A new key: a file
    /// without it keeps the chart, all there was before.
    pub chords_source: String,
    /// Whether a lane of chord names writes each in its root's pitch color rather than in blue
    /// (the View panel). Off at first.
    pub chord_name_colors: bool,
    /// Which chords the lanes show (the View panel), as `--roll-chords` names it:
    /// `off`, `chart`, `detected` or `struck`.
    pub roll_chords: String,
    /// Whether a line falls across the lanes at every beat, the bar's first in a color of its own
    /// (the View panel).
    pub beat_lines: bool,
    /// Whether notes are played as they cross a line a little above the keys, falling on to them
    /// after (the View panel), rather than as they reach the keys. Off at first.
    pub hit_line: bool,
    /// Where the play line stands on a staff lane, in percent of its width from its left (the
    /// View panel), as `--staff-line` names it: `25` (default), `33` or `50`.
    pub staff_line: String,
    /// Whether All parts, alone, is a grid of a box per kind of instrument (the View panel),
    /// rather than one lane. On at first.
    pub every_grid: bool,
    /// Whether the grid's boxes fall as fast as the whole stage, each showing as much less of the
    /// song ahead as it is shorter (the View panel). On at first.
    pub grid_speed: bool,
    /// Whether the drums are a box of their own in the grid, their hits falling in tracks
    /// (the View panel), rather than only a row of pads across its foot. On at first.
    pub grid_drums: bool,
    /// Whether the combined timeline of the parts on the lanes is shown under the seek bar in the
    /// bottom bar (the View panel). Off at first.
    pub seek_timeline: bool,
    /// Whether the parts band shows across the top of the Stage while it has lanes (the View
    /// panel); with no lane it shows whatever this says. On at first.
    pub parts_band: bool,
    /// Legacy: how many lanes fell on a row before the 4 × 4 reference grid; never written.
    #[serde(skip_serializing)]
    pub row_lanes: u8,
    /// Legacy: the configurable grid shape before the 4 × 4 reference grid; never written.
    #[serde(default, skip_serializing)]
    pub grid: Vec<u8>,
    /// Whether, with chords on the lanes, the chord that last reached the keyboard is named in
    /// each lane's top-right corner (the View panel).
    pub last_chord: bool,
    /// Whether the chord held on the MIDI instrument is named above the keys (the View
    /// panel).
    pub played_chord: bool,
    /// The key the left hand ends below, for that chord: only keys under it are read. Middle C
    /// (60) at first.
    pub chord_split: u8,
    /// Whether the player's own keyboard is drawn as a band across the foot of the screen, every
    /// key it has, with the keys held on the MIDI instrument marked (the View panel).
    pub input_keyboard: bool,
    /// The lowest key of that keyboard, and the highest: a 61-key instrument, C2 to C7, at first.
    pub input_first: u8,
    /// Its highest key.
    pub input_last: u8,
    /// How much later than the sound measured the falling notes, the keys they light and the
    /// lanes are drawn, in milliseconds; less than none is earlier (the Settings panel). For the
    /// delays the app cannot measure: the display's (a television's picture, late while a piano
    /// over MIDI sounds at once, wants it earlier), Bluetooth headphones', and the person's own
    /// feel. 0 at first.
    pub note_timing_ms: i16,
    /// Legacy: how much earlier the notes were drawn for the picture's delay, View's Notes earlier
    /// for a day before it became the note timing; read only, folded into
    /// [`Self::note_timing_ms`] as the file is read ([`Settings::read`]), and never written.
    #[serde(skip_serializing)]
    pub notes_earlier_ms: u16,
    /// When the screen is kept from sleeping (Settings, on a tablet or a phone only): `never`,
    /// `playing` (while a song plays) or `always`.
    pub screen_on: String,
    /// The View and Settings panels' sections folded to their heading, by name
    /// (`pm_display::PanelSection::name`); every other is open, as all are at first. A name this
    /// build does not know is left out.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub folded_sections: Vec<String>,
}

/// Whether the Parts panel opens slim the first time: on a tablet or a phone it does, where the
/// whole panel takes a third of the screen and its rows are as tall as a touch target.
pub const SLIM_AT_FIRST: bool = cfg!(any(target_os = "android", target_os = "ios"));

impl Default for DisplaySettings {
    fn default() -> Self {
        Self {
            lyrics: true,
            lyrics_position: LyricsPosition::default().name().to_owned(),
            lyrics_two_lines: false,
            sheet_size: SheetSize::default().name().to_owned(),
            note_names: true,
            repeated_names: true,
            auto_fit: true,
            drums_always: false,
            part_timelines_under_names: true,
            parts_slim: SLIM_AT_FIRST,
            lanes_slim: SLIM_AT_FIRST,
            lanes_editing: true,
            width: 1280,
            height: 720,
            // Centered until a window has been closed somewhere. New keys, so `#[serde(default)]`
            // fills them on every file ever written.
            x: None,
            y: None,
            colors: scheme_name(Scheme::default()).to_owned(),
            soft_colors: false,
            note_strength: false,
            dim_sounding: false,
            bends: true,
            bend_join: false,
            chord_note_colors: true,
            staff_note_colors: false,
            neck_names: false,
            staff_names: false,
            staff_durations: true,
            chord_bass: true,
            translate_instruments: true,
            song_table: false,
            chords: false,
            chords_source: LyricChords::Chart.name().to_owned(),
            chord_name_colors: false,
            roll_chords: RollChords::Off.name().to_owned(),
            beat_lines: false,
            hit_line: false,
            staff_line: StaffLine::default().name().to_owned(),
            every_grid: true,
            grid_speed: true,
            grid_drums: true,
            seek_timeline: false,
            parts_band: true,
            row_lanes: 0,
            grid: Vec::new(),
            last_chord: false,
            played_chord: false,
            chord_split: DEFAULT_CHORD_SPLIT,
            input_keyboard: false,
            input_first: DEFAULT_INPUT_FIRST,
            input_last: DEFAULT_INPUT_LAST,
            note_timing_ms: 0,
            notes_earlier_ms: 0,
            screen_on: ScreenOn::default().name().to_owned(),
            folded_sections: Vec::new(),
        }
    }
}

impl DisplaySettings {
    /// Folds a legacy Notes earlier ([`Self::notes_earlier_ms`]) into the note timing: as much
    /// earlier, within [`NOTE_TIMING_RANGE`], so the adjustment a person made is kept.
    fn fold_notes_earlier(&mut self) {
        if self.notes_earlier_ms == 0 {
            return;
        }
        let earlier = i16::try_from(self.notes_earlier_ms).unwrap_or(i16::MAX);
        let (first, last) = NOTE_TIMING_RANGE.into_inner();
        self.note_timing_ms = self
            .note_timing_ms
            .saturating_sub(earlier)
            .clamp(first, last);
        self.notes_earlier_ms = 0;
    }

    /// Where the window goes.
    ///
    /// A position is a pair or nothing: a file holding only `x` centers the window rather than
    /// guessing the other half.
    pub fn window_rect(&self) -> WindowRect {
        WindowRect {
            position: self.x.zip(self.y),
            width: self.width,
            height: self.height,
        }
    }

    /// Takes a window rect back into the four keys it is stored as.
    pub fn set_window_rect(&mut self, rect: WindowRect) {
        self.x = rect.position.map(|(x, _)| x);
        self.y = rect.position.map(|(_, y)| y);
        self.width = rect.width;
        self.height = rect.height;
    }

    /// The color scheme named; the default for a name this build does not know.
    pub fn scheme(&self) -> Scheme {
        Scheme::from_name(&self.colors).unwrap_or_default()
    }

    /// Which chords are drawn over the lyrics: none while [`Self::chords`] is off, else those
    /// [`Self::chords_source`] names, the chart for a name this build does not know.
    pub fn lyric_chords(&self) -> LyricChords {
        if !self.chords {
            return LyricChords::Off;
        }
        match LyricChords::from_name(&self.chords_source) {
            Some(LyricChords::Part) => LyricChords::Part,
            _ => LyricChords::Chart,
        }
    }

    /// Sets which chords are drawn over the lyrics: [`Self::chords`] off for none, and the source
    /// kept while off, so turning them on again brings the same ones back.
    pub fn set_lyric_chords(&mut self, chords: LyricChords) {
        self.chords = chords != LyricChords::Off;
        if chords != LyricChords::Off {
            chords.name().clone_into(&mut self.chords_source);
        }
    }

    /// Which chords the lanes show; none for a name this build does not know.
    pub fn roll_chords(&self) -> RollChords {
        RollChords::from_name(&self.roll_chords).unwrap_or_default()
    }

    /// Where the lyrics' strip sits; an unknown name is the default (`Top`).
    pub fn lyrics_position(&self) -> LyricsPosition {
        LyricsPosition::from_name(&self.lyrics_position).unwrap_or_default()
    }

    /// Sets where the lyrics' strip sits.
    pub fn set_lyrics_position(&mut self, position: LyricsPosition) {
        position.name().clone_into(&mut self.lyrics_position);
    }

    /// How large the letters of a chord sheet are; an unknown name is the default (`medium`).
    pub fn sheet_size(&self) -> SheetSize {
        SheetSize::from_name(&self.sheet_size).unwrap_or_default()
    }

    /// Sets how large the letters of a chord sheet are.
    pub fn set_sheet_size(&mut self, size: SheetSize) {
        size.name().clone_into(&mut self.sheet_size);
    }

    /// Where the play line stands on a staff lane; an unknown name is the default (`25`).
    pub fn staff_line(&self) -> StaffLine {
        StaffLine::from_name(&self.staff_line).unwrap_or_default()
    }

    /// Sets where the play line stands on a staff lane.
    pub fn set_staff_line(&mut self, line: StaffLine) {
        line.name().clone_into(&mut self.staff_line);
    }

    /// When the screen is kept from sleeping; an unknown name is the default.
    pub fn screen_on(&self) -> ScreenOn {
        ScreenOn::from_name(&self.screen_on).unwrap_or_default()
    }

    /// The panels' sections folded; a name this build does not know is left out.
    pub fn folded_sections(&self) -> Vec<PanelSection> {
        self.folded_sections
            .iter()
            .filter_map(|name| PanelSection::from_name(name))
            .collect()
    }

    /// Keeps `folded` as the panels' sections folded, in the order the panels show them.
    pub fn set_folded_sections(&mut self, folded: &[PanelSection]) {
        self.folded_sections = PanelSection::ALL
            .into_iter()
            .filter(|s| folded.contains(s))
            .map(|s| s.name().to_owned())
            .collect();
    }

    /// Names `scheme`.
    pub fn set_scheme(&mut self, scheme: Scheme) {
        scheme_name(scheme).clone_into(&mut self.colors);
    }
}

/// The name `--colors` and the file give `scheme`.
fn scheme_name(scheme: Scheme) -> &'static str {
    match scheme {
        Scheme::PitchClass => "pitch",
        Scheme::Part => "part",
        Scheme::Octave => "octave",
    }
}

/// The settings file's name.
const FILE_NAME: &str = "settings.json";

/// The settings file, or `None` when this run keeps none.
pub fn file() -> Option<PathBuf> {
    if let Some(named) = std::env::var_os(ENV) {
        return (!named.is_empty()).then(|| PathBuf::from(named));
    }
    if cfg!(test) {
        return None;
    }
    if let Some(dirs) = crate::folders::device_dirs() {
        return Some(dirs.support.join(FILE_NAME));
    }
    let name = if cfg!(any(windows, target_os = "macos")) {
        "PianoMachine"
    } else {
        "pianomachine"
    };
    directories::BaseDirs::new().map(|dirs| dirs.config_dir().join(name).join(FILE_NAME))
}

impl Settings {
    /// This run's settings: the file's, or the defaults when there is none.
    pub fn load() -> Self {
        file().map_or_else(Self::default, |file| Self::read(&file))
    }

    /// The settings in `file`; the defaults when it is missing, and when it does not parse, which
    /// moves it aside as `settings.json.bad`. What older builds kept another way is read into
    /// today's shape: a Notes earlier into the note timing. The codes of the home network are read
    /// from their own file beside it (`crate::codes`).
    pub fn read(file: &Path) -> Self {
        let mut settings = Self::read_file(file);
        let held = Codes::take(&mut settings);
        settings.held_codes = held.any();
        let kept = Codes::read(&crate::codes::file(file));
        held.over(kept).put(&mut settings);
        settings
    }

    /// The settings file alone, as it is.
    fn read_file(file: &Path) -> Self {
        match std::fs::read_to_string(file) {
            Ok(text) => serde_json::from_str(&text).map_or_else(
                |error| {
                    let broken = file.with_extension("json.bad");
                    tracing::error!(
                        %error,
                        kept = %broken.display(),
                        "settings.json could not be read; starting from defaults"
                    );
                    let _ = std::fs::rename(file, &broken);
                    Self::default()
                },
                Self::settled,
            ),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Self::default(),
            Err(error) => {
                tracing::error!(%error, file = %file.display(), "settings.json could not be opened");
                Self::default()
            }
        }
    }

    /// These settings in today's shape: a legacy Notes earlier folded into the note timing
    /// ([`DisplaySettings::fold_notes_earlier`]); a file from before Chord keys in note colors
    /// was on at first (settings version 1) has it on, as its off was the old default.
    #[must_use]
    fn settled(mut self) -> Self {
        self.display.fold_notes_earlier();
        if self.settings_version < 2 {
            self.display.chord_note_colors = true;
        }
        self
    }

    /// Forgets a download that was asked for on another device, which these settings were restored
    /// from: the person is asked here, as the bank is large. Not now stays. The app calls it when it
    /// makes its id, which no backup carries.
    pub fn on_a_new_device(&mut self) {
        self.bank_download = self.bank_download.filter(|asked| !asked);
    }

    /// Writes the settings to this run's file, if it keeps one. A failure is logged, not fatal:
    /// the app goes on with what it has.
    pub fn save(&self) {
        if let Some(file) = file()
            && let Err(error) = self.write(&file)
        {
            tracing::warn!(%error, file = %file.display(), "cannot remember the settings");
        }
    }

    /// Writes the settings to `file`, stamped with this build's version: a temporary file and then
    /// a rename, so an interrupted write cannot leave half a file. The codes of the home network go
    /// to their own file first (`crate::codes`), so none is lost between the two.
    pub fn write(&self, file: &Path) -> std::io::Result<()> {
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut stamped = Self {
            settings_version: CURRENT_SETTINGS_VERSION,
            ..self.clone()
        };
        Codes::take(&mut stamped).write(&crate::codes::file(file))?;
        let mut text = serde_json::to_string_pretty(&stamped)
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
        text.push('\n');
        let temporary = file.with_extension("json.tmp");
        std::fs::write(&temporary, text)?;
        std::fs::rename(&temporary, file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pm-settings-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn auto_fit_is_on_by_default() {
        assert!(Settings::default().display.auto_fit);
        assert_eq!(Settings::default().display.scheme(), Scheme::default());
        let missing = folder("missing").join("settings.json");
        assert!(Settings::read(&missing).display.auto_fit);
    }

    #[test]
    fn chord_keys_are_in_the_note_colors_at_first() {
        assert!(Settings::default().display.chord_note_colors);
        let unset: Settings =
            serde_json::from_str(r#"{"display": {"soft_colors": true}}"#).unwrap();
        assert!(unset.display.chord_note_colors, "a file without the key");
        // Off in a file of today's shape is the person's choice, and stays.
        let dir = folder("chord-note-colors");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("settings.json");
        let off = r#"{"settings_version": 2, "display": {"chord_note_colors": false}}"#;
        std::fs::write(&file, off).unwrap();
        assert!(
            !Settings::read(&file).display.chord_note_colors,
            "chosen off"
        );
        // Off in an older file was the old default: read as on, and written so.
        let old = r#"{"settings_version": 1, "display": {"chord_note_colors": false}}"#;
        std::fs::write(&file, old).unwrap();
        let read = Settings::read(&file);
        assert!(read.display.chord_note_colors, "the old default");
        read.write(&file).unwrap();
        assert!(
            Settings::read(&file).display.chord_note_colors,
            "written on"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_timelines_are_on_at_first_whatever_the_old_key_said() {
        assert!(Settings::default().display.part_timelines_under_names);
        let dir = folder("old-timelines");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("settings.json");
        std::fs::write(&file, r#"{"display": {"part_timelines": false}}"#).unwrap();
        assert!(Settings::read(&file).display.part_timelines_under_names);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn playing_from_outside_reads_old_files_as_before_and_a_television_starts_on_the_network() {
        let read = |json: &str| {
            serde_json::from_str::<Settings>(json)
                .expect("settings")
                .api
        };
        let off = read("{}");
        assert_eq!(off.listening(false), Listening::Off);
        assert_eq!(off.listening(true), Listening::HomeNetwork, "a television");
        let old_on = read(r#"{"api": {"on": true}}"#);
        assert_eq!(old_on.listening(false), Listening::ThisDevice);
        assert_eq!(
            old_on.listening(true),
            Listening::ThisDevice,
            "as it was left"
        );

        let mut chosen = ApiSettings::default();
        chosen.choose(Listening::Off);
        assert_eq!(chosen.listening(true), Listening::Off, "a choice wins");
        chosen.choose(Listening::HomeNetwork);
        let written = serde_json::to_value(&chosen).expect("json");
        assert_eq!(written["on"], true, "an older build listens on this device");
        assert_eq!(written["reach"], "home-network");
        let back: ApiSettings = serde_json::from_value(written).expect("read");
        assert_eq!(back.listening(false), Listening::HomeNetwork);
    }

    #[test]
    fn the_code_is_made_once_and_kept() {
        let mut api = ApiSettings::default();
        let (code, made) = api.code_or(|| "482913".to_owned());
        assert_eq!((code.as_str(), made), ("482913", true));
        let (again, made) = api.code_or(|| "111111".to_owned());
        assert_eq!((again.as_str(), made), ("482913", false));
        api.code = Some("12ab".to_owned());
        assert_eq!(
            api.code_or(|| "222222".to_owned()),
            ("222222".to_owned(), true)
        );
    }

    #[test]
    fn a_password_chosen_is_kept_until_a_new_code_is_made() {
        let mut api = ApiSettings {
            code: Some("Fur;Elise".to_owned()),
            ..ApiSettings::default()
        };
        assert_eq!(
            api.code_or(|| "482913".to_owned()),
            ("482913".to_owned(), true),
            "not six digits, and not chosen"
        );
        api.choose_password("Fur;Elise");
        assert_eq!(
            api.code_or(|| "111111".to_owned()),
            ("Fur;Elise".to_owned(), false)
        );
        let written = serde_json::to_string(&api).expect("json");
        assert!(written.contains(r#""chosen":true"#), "{written}");
        assert_eq!(
            api.new_code(|| "222222".to_owned()),
            ("222222".to_owned(), true)
        );
        assert!(!api.chosen);
        let written = serde_json::to_string(&api).expect("json");
        assert!(!written.contains("chosen"), "{written}");
        api.choose_password("ab c");
        assert_eq!(
            api.code_or(|| "333333".to_owned()),
            ("333333".to_owned(), true),
            "a password that is not one is made again"
        );
        assert!(!api.chosen);
    }

    #[test]
    fn the_id_is_made_once_and_kept() {
        let mut api = ApiSettings::default();
        let (id, made) = api.id_or_new();
        assert!(made && pm_api::discover::is_id(&id));
        assert_eq!(api.id_or_new(), (id, false));
        api.id = Some("not an id".to_owned());
        assert!(api.id_or_new().1, "made again");
    }

    #[test]
    fn a_setting_written_is_read_back() {
        let file = folder("round").join("settings.json");
        let mut settings = Settings::default();
        settings.display.auto_fit = false;
        settings.practice.metronome = true;
        settings.display.drums_always = true;
        settings.display.screen_on = ScreenOn::Always.name().to_owned();
        settings.display.part_timelines_under_names = false;
        settings.display.seek_timeline = true;
        settings.display.parts_band = false;
        settings.display.grid_drums = false;
        settings.display.parts_slim = true;
        settings.display.lanes_slim = true;
        settings.display.lanes_editing = false;
        settings
            .display
            .set_folded_sections(&[PanelSection::MidiIn, PanelSection::Lyrics]);
        settings.display.set_scheme(Scheme::Part);
        settings.midi.level = 60;
        settings.write(&file).unwrap();
        assert_eq!(Settings::read(&file), settings);
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
    }

    #[test]
    fn the_drums_have_a_box_in_the_grid_until_turned_off() {
        assert!(Settings::default().display.grid_drums);
        let read: Settings = serde_json::from_str(r#"{"display": {"every_grid": true}}"#).unwrap();
        assert!(
            read.display.grid_drums,
            "settings written before the switch get the box"
        );
    }

    #[test]
    fn every_section_is_open_until_one_is_folded() {
        assert!(Settings::default().display.folded_sections().is_empty());
        let read: Settings = serde_json::from_str(
            r#"{"display": {"folded_sections": ["midi-in", "gone", "lyrics"]}}"#,
        )
        .unwrap();
        assert_eq!(
            read.display.folded_sections(),
            [PanelSection::MidiIn, PanelSection::Lyrics],
            "an unknown name is left out"
        );
        let mut display = DisplaySettings::default();
        display.set_folded_sections(&[PanelSection::MidiIn, PanelSection::Lyrics]);
        assert_eq!(
            display.folded_sections,
            ["lyrics", "midi-in"],
            "panel order"
        );
        let written = serde_json::to_string(&Settings::default()).unwrap();
        assert!(!written.contains("folded_sections"), "{written}");
    }

    #[test]
    fn the_midi_level_is_full_until_it_is_set() {
        assert_eq!(Settings::default().midi.level, 100);
        let older: Settings = serde_json::from_str(r#"{"practice": {"metronome": true}}"#).unwrap();
        assert_eq!(older.midi.level, 100, "a file written before it existed");
        let set: Settings = serde_json::from_str(r#"{"midi": {"level": 40}}"#).unwrap();
        assert_eq!(set.midi.level, 40);
    }

    #[test]
    fn the_songs_starred_before_folders_become_the_first_folder() {
        let mut old: Settings = serde_json::from_str(r#"{"favorites": ["a", "b"]}"#).unwrap();
        assert!(old.holds_song_lists());
        let folders = old.take_favorites();
        assert_eq!(
            folders,
            [FavoriteFolder::first(vec!["a".into(), "b".into()])]
        );
        assert!(folders[0].is_first(), "unnamed, said in the language");
        assert!(!old.holds_song_lists(), "taken");
        assert!(Settings::default().take_favorites().is_empty());
        let mut both: Settings = serde_json::from_str(
            r#"{"favorites": ["a"], "favorite_folders": [{"name": "Bach", "songs": ["b"]}]}"#,
        )
        .unwrap();
        assert_eq!(both.take_favorites()[0].name, "Bach", "the folders win");
    }

    #[test]
    fn a_first_folder_named_in_a_language_is_said_in_the_language_now() {
        let folder = |name: &str| FavoriteFolder {
            name: name.into(),
            songs: vec!["a".into()],
        };
        // Older builds named it in the language of the day: in either, it is the first folder.
        for named in ["Favorites", "Favoritas"] {
            let mut folders = vec![folder("Bach"), folder(named)];
            adopt_first(&mut folders);
            assert!(folders[1].is_first(), "{named}");
            assert_eq!(folders[1].songs, ["a"], "its songs kept");
            assert_eq!(folders[0].name, "Bach", "a person's name is kept");
        }
        // One made in each language is one first folder, where the first of them was: shown in
        // English, the second would read "Favorites" beside it.
        let songs = |name: &str, songs: &[&str]| FavoriteFolder {
            name: name.into(),
            songs: songs.iter().map(|&s| s.into()).collect(),
        };
        let mut folders = vec![
            songs("Favoritas", &["a", "b"]),
            songs("Bach", &["c"]),
            songs("Favorites", &["b", "d"]),
        ];
        adopt_first(&mut folders);
        assert_eq!(
            folders,
            [
                FavoriteFolder::first(vec!["a".into(), "b".into(), "d".into()]),
                songs("Bach", &["c"]),
            ]
        );
        // One already unnamed is the first, and takes in one named as the first in a language.
        let mut folders = vec![
            songs("Bach", &[]),
            songs("Favorites", &["b"]),
            FavoriteFolder::first(vec!["a".into()]),
        ];
        adopt_first(&mut folders);
        assert_eq!(
            folders,
            [
                songs("Bach", &[]),
                FavoriteFolder::first(vec!["a".into(), "b".into()])
            ]
        );
        // A name another way is the person's own.
        let mut folders = vec![folder("favorites"), folder("Favorites to learn")];
        adopt_first(&mut folders);
        assert!(!folders.iter().any(FavoriteFolder::is_first));
        // From the settings, as from the shared file.
        let mut old: Settings = serde_json::from_str(
            r#"{"favorite_folders": [{"name": "Favorites", "songs": ["b"]}]}"#,
        )
        .unwrap();
        assert!(old.take_favorites()[0].is_first());
    }

    #[test]
    fn the_first_folder_is_said_in_the_language_and_a_name_as_it_is() {
        use sm_locale::Locale::{BrazilianPortuguese, English};
        let first = FavoriteFolder::first(Vec::new());
        let named = FavoriteFolder {
            name: "Bach".into(),
            songs: Vec::new(),
        };
        assert_eq!(first.name_in(BrazilianPortuguese), "Favoritas");
        assert_eq!(first.name_in(English), "Favorites");
        assert_eq!(named.name_in(BrazilianPortuguese), "Bach");
    }

    #[test]
    fn the_song_lists_are_read_and_never_written() {
        let read: Settings = serde_json::from_str(
            r#"{"recent": ["r"], "favorites": ["a"],
                "favorite_folders": [{"name": "Bach", "songs": ["b"]}]}"#,
        )
        .unwrap();
        assert_eq!(read.recent, ["r"]);
        assert!(read.holds_song_lists());
        let written = serde_json::to_string(&read).unwrap();
        assert!(!written.contains("recent"), "{written}");
        assert!(!written.contains("favorite"), "{written}");
    }

    #[test]
    fn missing_keys_take_their_defaults() {
        let dir = folder("partial");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("settings.json");
        std::fs::write(&file, r#"{"display": {}, "unknown": 3}"#).unwrap();
        assert_eq!(Settings::read(&file), Settings::default());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn notes_drawn_earlier_become_the_note_timing() {
        let dir = folder("notes-earlier");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("settings.json");
        std::fs::write(
            &file,
            r#"{"display": {"note_timing_ms": 20, "notes_earlier_ms": 120}}"#,
        )
        .unwrap();
        let read = Settings::read(&file);
        assert_eq!(read.display.note_timing_ms, -100, "earlier is less");
        assert_eq!(read.display.notes_earlier_ms, 0);
        read.write(&file).unwrap();
        let written = std::fs::read_to_string(&file).unwrap();
        assert!(!written.contains("notes_earlier"), "{written}");
        assert_eq!(Settings::read(&file).display.note_timing_ms, -100);
        // Past the range, the sum stops at its end.
        std::fs::write(
            &file,
            r#"{"display": {"note_timing_ms": -250, "notes_earlier_ms": 5000}}"#,
        )
        .unwrap();
        assert_eq!(
            Settings::read(&file).display.note_timing_ms,
            *NOTE_TIMING_RANGE.start()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_broken_file_is_kept_aside() {
        let dir = folder("broken");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("settings.json");
        std::fs::write(&file, "{ not json").unwrap();
        assert_eq!(Settings::read(&file), Settings::default());
        assert!(!file.exists());
        assert!(dir.join("settings.json.bad").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_window_position_is_a_pair_or_nothing() {
        // Half a position centers the window rather than inventing the other half.
        let display = DisplaySettings {
            x: Some(40),
            ..DisplaySettings::default()
        };
        assert_eq!(display.window_rect().position, None);

        let mut display = DisplaySettings::default();
        let rect = WindowRect {
            position: Some((-1600, 120)),
            width: 900,
            height: 500,
        };
        display.set_window_rect(rect);
        assert_eq!((display.x, display.y), (Some(-1600), Some(120)));
        assert_eq!(display.window_rect(), rect);
    }

    #[test]
    fn the_chord_sheet_s_size_is_kept_by_its_name() {
        let mut display = DisplaySettings::default();
        assert_eq!(display.sheet_size(), SheetSize::Medium);
        display.set_sheet_size(SheetSize::Large);
        assert_eq!(display.sheet_size, "large");
        let unknown: DisplaySettings = serde_json::from_str(r#"{"sheet_size": "huge"}"#).unwrap();
        assert_eq!(unknown.sheet_size(), SheetSize::Medium);
    }

    #[test]
    fn the_staff_play_line_is_kept_by_its_percent() {
        let mut display = DisplaySettings::default();
        assert_eq!(display.staff_line(), StaffLine::Quarter);
        display.set_staff_line(StaffLine::Half);
        assert_eq!(display.staff_line, "50");
        let read: DisplaySettings = serde_json::from_str(r#"{"staff_line": "33"}"#).unwrap();
        assert_eq!(read.staff_line(), StaffLine::Third);
        let unknown: DisplaySettings = serde_json::from_str(r#"{"staff_line": "90"}"#).unwrap();
        assert_eq!(unknown.staff_line(), StaffLine::Quarter);
    }

    #[test]
    fn wait_octaves_are_kept_by_name_and_default_to_one_either_way() {
        let mut practice = PracticeSettings::default();
        assert_eq!(practice.wait_octaves(), WaitOctaves::Near);
        practice.set_wait_octaves(WaitOctaves::Any);
        assert_eq!(practice.wait_octaves, "any");
        let read: PracticeSettings = serde_json::from_str(r#"{"wait_octaves": "exact"}"#).unwrap();
        assert_eq!(read.wait_octaves(), WaitOctaves::Exact);
        let unknown: PracticeSettings = serde_json::from_str(r#"{"wait_octaves": "x"}"#).unwrap();
        assert_eq!(unknown.wait_octaves(), WaitOctaves::Near);
        let older: PracticeSettings = serde_json::from_str(r#"{"metronome": true}"#).unwrap();
        assert_eq!(older.wait_octaves(), WaitOctaves::Near);
    }

    #[test]
    fn the_chord_time_and_the_doubled_notes_are_kept_by_name_and_all_needed_at_first() {
        let mut practice = PracticeSettings::default();
        assert_eq!(practice.wait_chord(), WaitChord::Quick);
        assert_eq!(practice.wait_doubles(), WaitDoubles::All);
        practice.set_wait_chord(WaitChord::Slow);
        assert_eq!(practice.wait_chord, "3s");
        practice.set_wait_doubles(WaitDoubles::One);
        let written = serde_json::to_string(&practice).unwrap();
        assert!(written.contains(r#""wait_doubles":"one""#), "{written}");
        assert!(
            !written.contains("wait_bass"),
            "the older key is never written"
        );
        let read: PracticeSettings =
            serde_json::from_str(r#"{"wait_chord": "2s", "wait_doubles": "no-bass"}"#).unwrap();
        assert_eq!(read.wait_chord(), WaitChord::Steady);
        assert_eq!(read.wait_doubles(), WaitDoubles::NoBass);
        let older: PracticeSettings = serde_json::from_str(r#"{"metronome": true}"#).unwrap();
        assert_eq!(older.wait_chord(), WaitChord::Quick);
        assert_eq!(older.wait_doubles(), WaitDoubles::All);
        let bass_on: PracticeSettings = serde_json::from_str(r#"{"wait_bass": true}"#).unwrap();
        assert_eq!(
            bass_on.wait_doubles(),
            WaitDoubles::NoBass,
            "Bass optional was on"
        );
        let bass_off: PracticeSettings = serde_json::from_str(r#"{"wait_bass": false}"#).unwrap();
        assert_eq!(bass_off.wait_doubles(), WaitDoubles::All);
    }
}
