//! The practice aids and the display's switches as the panels show them ([`Controls`]), and what
//! each of their buttons does ([`ControlHit`]), the same as its key.

use crate::color::Scheme;
use crate::lyrics::LyricChords;
use crate::roll_chords::RollChords;

/// The practice aids and the display's switches as the panels show them, and where the song is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Controls {
    /// The speed, in percent.
    pub speed: u16,
    /// The player's transpose, in semitones.
    pub transpose: i8,
    /// The loop's A, in microseconds.
    pub loop_a: Option<u64>,
    /// The loop's B, in microseconds.
    pub loop_b: Option<u64>,
    /// Whether the metronome is on.
    pub metronome: bool,
    /// Whether the count-in is on.
    pub count_in: bool,
    /// Whether wait mode is on: the song stops at each note of the wait lane until it is played.
    pub wait: bool,
    /// Whether a MIDI input is connected, for wait mode to hear the notes played on: without one
    /// its switch is greyed out.
    pub wait_input: bool,
    /// In which octaves wait mode takes a note awaited.
    pub wait_octaves: WaitOctaves,
    /// How long apart wait mode takes the keys of one chord.
    pub wait_chord: WaitChord,
    /// Which keys of a note a chord has in more than one octave wait mode goes on without.
    pub wait_doubles: WaitDoubles,
    /// Whether the lyrics are shown.
    pub lyrics: bool,
    /// Whether falling notes carry their note's name.
    pub names: bool,
    /// Whether every note of a run of one key is named, not only the first.
    pub repeats: bool,
    /// Whether the keyboard fits the section of the song being played, not the whole song.
    pub auto_fit: bool,
    /// The color scheme, its button lit.
    pub scheme: Scheme,
    /// Whether the note colors are softened, in every scheme.
    pub soft_colors: bool,
    /// Whether the falling notes say how hard they are struck.
    pub note_strength: bool,
    /// Whether a note goes dark once it starts sounding.
    pub dim_sounding: bool,
    /// Whether a bent note shows the key it is bent to.
    pub bends: bool,
    /// Whether a bend to the next key joins the two notes in one box.
    pub bend_join: bool,
    /// Whether a lane of chords lights its keys in the notes' colors.
    pub chord_note_colors: bool,
    /// Whether a staff chord lane colors its noteheads in the notes' colors.
    pub staff_note_colors: bool,
    /// Whether the dots on a guitar or ukulele lane's neck carry their notes' letters.
    pub neck_names: bool,
    /// Whether a staff chord lane's noteheads carry their notes' letters beside them.
    pub staff_names: bool,
    /// Whether a staff lane of notes writes their lengths as note values, not tails.
    pub staff_durations: bool,
    /// Whether a lane of chords shows a slash chord's bass, where the lane does not say.
    pub chord_bass: bool,
    /// Whether a lane of chord names writes each in its root's pitch color.
    pub chord_name_colors: bool,
    /// The position, in microseconds.
    pub now_us: u64,
    /// The song's length, in microseconds.
    pub duration_us: u64,
    /// Whether a packaged song's parts are grouped by channel rather than curated, its button
    /// lit; `None` for a loose file, whose parts are already by channel, which has no button.
    pub by_channel: Option<bool>,
    /// Whether the song is playing: the transport button shows Pause, else Play.
    pub playing: bool,
    /// Which chords are drawn over the lyrics: none, the song's chart, or its chord part's.
    pub chords: LyricChords,
    /// Which chords the lanes show, the button saying which and lit unless none.
    pub roll_chords: RollChords,
    /// Whether a line falls across the lanes at every beat.
    pub beat_lines: bool,
    /// Whether the row of drum pads is shown whenever the song has drums.
    pub drums_always: bool,
    /// Whether the Parts panel draws each part's timeline under its name.
    pub part_timelines: bool,
    /// Whether the app plays and hears MIDI instruments, so the strip has the MIDI port lists'
    /// buttons.
    pub midi: bool,
}

/// In which octaves wait mode takes a note awaited: a keyboard's octaves are not always the
/// song's, a small keyboard or one shifted by its octave buttons playing the tune an octave away.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum WaitOctaves {
    /// Only in its own octave.
    Exact,
    /// In its own, or one above or one below.
    #[default]
    Near,
    /// In any octave.
    Any,
}

impl WaitOctaves {
    /// Every choice, in the order the Practice panel offers them.
    pub const ALL: [WaitOctaves; 3] = [WaitOctaves::Exact, WaitOctaves::Near, WaitOctaves::Any];

    /// The choice's name in `settings.json` and for `--wait-octaves`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            WaitOctaves::Exact => "exact",
            WaitOctaves::Near => "near",
            WaitOctaves::Any => "any",
        }
    }

    /// The choice named `name`, as [`WaitOctaves::name`] gives it.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|o| o.name() == name)
    }

    /// How many octaves away from its own a note may be played: what the player is told
    /// (`pm_audio::Command::WaitOctaves`), `u8::MAX` for any.
    #[must_use]
    pub fn reach(self) -> u8 {
        match self {
            WaitOctaves::Exact => 0,
            WaitOctaves::Near => 1,
            WaitOctaves::Any => u8::MAX,
        }
    }

    /// The key of the words for the choice, in the Practice panel.
    pub(crate) fn key(self) -> &'static str {
        match self {
            WaitOctaves::Exact => "panel-wait-octaves-exact",
            WaitOctaves::Near => "panel-wait-octaves-near",
            WaitOctaves::Any => "panel-wait-octaves-any",
        }
    }
}

/// Which keys of a note a chord has in more than one octave wait mode goes on without: a player
/// learning the shape of a chord, or one hand of it, need not strike every doubling.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum WaitDoubles {
    /// Every key is needed.
    #[default]
    All,
    /// The chord's lowest note, when the same note is in it higher up.
    NoBass,
    /// One key of each note, in whichever octave.
    One,
}

impl WaitDoubles {
    /// Every choice, in the order the Practice panel offers them.
    pub const ALL: [WaitDoubles; 3] = [WaitDoubles::All, WaitDoubles::NoBass, WaitDoubles::One];

    /// The choice's name in `settings.json` and for `--wait-doubles`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            WaitDoubles::All => "all",
            WaitDoubles::NoBass => "no-bass",
            WaitDoubles::One => "one",
        }
    }

    /// The choice named `name`, as [`WaitDoubles::name`] gives it.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|d| d.name() == name)
    }

    /// The key of the words for the choice, in the Practice panel.
    pub(crate) fn key(self) -> &'static str {
        match self {
            WaitDoubles::All => "panel-wait-doubles-all",
            WaitDoubles::NoBass => "panel-wait-doubles-no-bass",
            WaitDoubles::One => "panel-wait-doubles-one",
        }
    }
}

/// How long apart wait mode takes the keys of one chord: struck one at a time, each must come
/// within this long of the one before, or those struck are forgotten. A player still finding the
/// keys needs longer than one playing the chord at once.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum WaitChord {
    /// A second.
    #[default]
    Quick,
    /// Two seconds.
    Steady,
    /// Three seconds.
    Slow,
}

impl WaitChord {
    /// Every choice, in the order the Practice panel offers them.
    pub const ALL: [WaitChord; 3] = [WaitChord::Quick, WaitChord::Steady, WaitChord::Slow];

    /// The choice's name in `settings.json` and for `--wait-chord`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            WaitChord::Quick => "1s",
            WaitChord::Steady => "2s",
            WaitChord::Slow => "3s",
        }
    }

    /// The choice named `name`, as [`WaitChord::name`] gives it.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.name() == name)
    }

    /// How long apart the keys may come, in real microseconds: what the player is told
    /// (`pm_audio::Command::WaitChordTime`).
    #[must_use]
    pub fn micros(self) -> u64 {
        match self {
            WaitChord::Quick => 1_000_000,
            WaitChord::Steady => 2_000_000,
            WaitChord::Slow => 3_000_000,
        }
    }

    /// The key of the words for the choice, in the Practice panel.
    pub(crate) fn key(self) -> &'static str {
        match self {
            WaitChord::Quick => "panel-wait-chord-quick",
            WaitChord::Steady => "panel-wait-chord-steady",
            WaitChord::Slow => "panel-wait-chord-slow",
        }
    }
}

/// A practice aid or a switch changed, by its key or its button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlHit {
    /// Play, or pause while playing, as Space.
    PlayPause,
    /// Pause and go back to the start (the loop's A, if set), as Home while paused.
    Stop,
    /// Slower, as `-`.
    Slower,
    /// Faster, as `=`.
    Faster,
    /// A semitone down, as Down.
    TransposeDown,
    /// A semitone up, as Up.
    TransposeUp,
    /// The loop's start here, as `A`.
    LoopA,
    /// The loop's end here, as `B`.
    LoopB,
    /// No loop, as Backspace.
    ClearLoop,
    /// The metronome on or off, as `M`.
    Metronome,
    /// The count-in on or off, as Shift+M.
    CountIn,
    /// The lyrics shown or hidden, as `L`.
    Lyrics,
    /// The note names on the falling notes shown or hidden, as `K`.
    Names,
    /// The names of notes repeating their key shown or hidden, as Shift+K.
    Repeats,
    /// The keyboard fitted to the section being played or to the whole song, as `Z`.
    AutoFit,
    /// This color scheme, as F1 or F2.
    Scheme(Scheme),
    /// The Parts panel's timelines under the parts' names shown or hidden, as `G`.
    PartTimelines,
    /// The note colors softened or at full brightness, as F3.
    SoftColors,
    /// The falling notes saying how hard they are struck, or not, as the View panel's line.
    NoteStrength,
    /// The falling notes going dark once they sound, or not, as the View panel's line.
    DimSounding,
    /// The falling notes showing how their pitch bends, or not, as the View panel's line.
    Bends,
    /// A bend to the next key joined in one box, or drawn with an arrow, as the View panel's
    /// line.
    BendJoin,
    /// A lane of chords lighting its keys in the notes' colors, or in blue, as the View panel's
    /// line.
    ChordNoteColors,
    /// A staff chord lane coloring its noteheads in the notes' colors, or in blue, as the View
    /// panel's line.
    StaffNoteColors,
    /// The dots on a guitar or ukulele lane's neck lettered with their notes, or not, as the
    /// View panel's line.
    NeckNames,
    /// A staff chord lane's noteheads lettered with their notes, or not, as the View panel's line.
    StaffNames,
    /// A staff lane of notes writing their lengths as note values, or as tails, as the View
    /// panel's line.
    StaffDurations,
    /// A lane of chords showing a slash chord's bass, or not, as the View panel's line.
    ChordBass,
    /// A lane of chord names writing each in its root's pitch color, or in blue, as the View
    /// panel's line.
    ChordNameColors,
    /// The seek bar, at this position in microseconds.
    Seek(u64),
    /// A packaged song's parts by channel or curated, as `C`.
    ByChannel,
    /// Every part to the next lane, the last lane's to the first, as Alt+`]`.
    RotateLanes,
    /// The song's views, as `V`.
    Views,
    /// The Settings list, as Ctrl+`,`.
    Settings,
    /// Chords drawn over the lyrics or not: the song's chart on, or none, as the Settings
    /// list's line; the View panel's choice says which chords.
    Chords,
    /// The next source of the chords on the lanes, as the Settings list's line; a
    /// right-click steps back.
    RollChords,
    /// A line across the lanes at every beat or not, as the Settings list's line.
    BeatLines,
    /// The row of drum pads always shown or only under the all-parts grid, as `D`.
    DrumTracks,
    /// The list of MIDI inputs, as Shift+I.
    MidiIn,
    /// The list of MIDI outputs, as Shift+O.
    MidiOut,
    /// Wait mode on or off, as Shift+W.
    Wait,
}
