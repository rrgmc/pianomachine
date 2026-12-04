//! Draws a frame: falling notes, the keyboard they fall onto, the parts, and text over them.
//! Keys and falling notes carry their note's name (C, D, E...) wherever it fits; a sharp's name
//! is left off a black key too narrow for it.
//!
//! **Only the parts the player plays are drawn.** Their notes fall in full color; the rest of the
//! song is not drawn, and with no part played nothing falls at all. Whether a part
//! sounds is a separate switch: a part being played can stay audible as a guide, and a part not
//! being played can be muted.
//!
//! **Drum notes fall in a strip of lanes left of the keyboard**, one lane per kind of drum, onto
//! pads labeled with its name: drum keys are sounds, not pitches, so they do not fall on piano
//! keys. The strip is there while a part with drums falls; the keyboard takes the rest of the
//! width. With [`Shown::drums_always`] it is there whenever the song has drums and a part falls:
//! the drums of parts not played fall in it dimmed, as a guide.
//!
//! **There can be several columns side by side** ([`Shown::columns`]), and each part falls on
//! one of them ([`Shown::column`]), so a part with many notes does not bury the rest. With more
//! than one, each column's keys run only over the notes of its own parts played, C to C, and a
//! column with no melodic part played on it shows an octave, dimmed, and no notes: a part's column
//! only says where it falls once played. They share a white key's width, so each takes the share of
//! the width its keys need.
//!
//! **With no part played the screen is empty**: the columns keep their keyboards and nothing
//! falls on them. Every part played falls, so playing them all shows the whole song.

use std::cell::{Cell, RefCell};

use pm_locale::Catalog;
use pm_song::{NO_PART, Note, Parts, Song};
use sdl3::pixels::Color;
use sdl3::render::{BlendMode, FPoint, FRect, WindowCanvas};

use crate::choices::{ChoiceHit, ChoiceLayout, ChoiceList};
use crate::color::{Coloring, Scheme};
use crate::color::{Rgb, shade, text_on, tint};
use crate::help::{HelpLayout, HelpSheet};
use crate::keyboard::{KeyRange, Keyboard, note_name};
use crate::lyrics::{self, LyricsView, draw_lyrics};
use crate::pictures;
use crate::played;
use crate::roll_chords::{self, Layer, RollChords};
use crate::sections::{Change, Glide, Sections, widest_together};
use crate::text::Text;
use crate::view::{
    self, DrumLane, DrumLanes, DrumStrip, Frame, Keys, Lit, Paint, PartView, PianoRoll, draw_label,
    draw_octave, pass_boxes, rgb, run_starts,
};

/// The text drawn over the screen.
#[derive(Debug, Clone, Default)]
pub struct Overlay {
    /// The keys sheet, over the whole screen below the title, if it is open.
    pub help: Option<HelpSheet>,
    /// The parts, for the pictures on each column's label; the Parts panel lists them.
    pub parts: Vec<PartLine>,
    /// The part the cursor is on, highlighted, if the cursor has been moved.
    pub parts_cursor: Option<usize>,
    /// Whether the cursor is on the Parts panel's Lyrics line rather than on a part: the column
    /// the lyrics have to themselves is framed instead of a part's.
    pub lyrics_cursor: bool,
    /// A list to pick from, over the middle of the screen, if one is open.
    pub choices: Option<ChoiceList>,
    /// The language the screen's own words are drawn in. What the app words for itself (the
    /// the parts' names, the lists' lines) arrives already in it.
    pub locale: pm_locale::Locale,
    /// Each column's name, by column number from 0, drawn at its top after its number; empty,
    /// or past the list, for a column with none. A column is labeled whenever one is named, even
    /// alone.
    pub column_names: Vec<String>,
    /// The column whose name is being typed: its name in [`Overlay::column_names`] is the text so
    /// far, drawn with a caret.
    pub column_naming: Option<u8>,
    /// Points to pixels, and whether the screen is touched.
    pub scale: crate::ui::Scale,
}

impl Overlay {
    /// The screen's words, in [`Overlay::locale`].
    #[must_use]
    pub fn words(&self) -> &'static pm_locale::Catalog {
        crate::words::messages(self.locale)
    }
}

/// One line of the parts list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartLine {
    /// The part's name.
    pub name: String,
    /// The key that toggles it, if any.
    pub key: Option<char>,
    /// Whether the player plays it, so its notes are drawn.
    pub played: bool,
    /// Whether it is silent.
    pub muted: bool,
    /// Whether it is soloed: while any part is, only the soloed parts sound.
    pub solo: bool,
    /// The column its notes fall on, from 0 for the first.
    pub column: u8,
    /// Whether its notes fall somewhere other than that column, so the Parts panel strikes its
    /// column chip: a drum part played beside a melody on its column falls in the drum strip
    /// beside the keys (see [`Screen::off_column`]).
    pub off_column: bool,
    /// Its color, when notes are colored by part: its name is drawn in it.
    pub color: Option<Rgb>,
    /// The color of its kind picture over the columns, whatever colors the notes: the color its
    /// part would have when notes are colored by part, so the pictures tell the parts apart even
    /// in the other schemes.
    pub icon_color: Rgb,
    /// Whether a note of it sounds now, lighting the light beside its name; `None` with the
    /// lights off.
    pub sounding: Option<bool>,
    /// Whether it plays the sung line, KaraokeMachine's melody channel: a note is drawn after its
    /// name.
    pub sings: bool,
    /// The broad kind of instrument it is, drawn as a small picture before its name.
    pub kind: PartKind,
}

/// The broad kind of instrument a part is, for the picture before its name in the parts list:
/// the sixteen GM families folded into the shapes a player tells apart at a glance, not one per
/// instrument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartKind {
    /// Pianos and organs.
    Keys,
    /// Struck pitched percussion: celesta to dulcimer, kalimba, tinkle bell, agogo, steel drums.
    Mallets,
    /// Guitars, and the plucked ethnic strings (sitar, banjo, shamisen, koto).
    Guitar,
    /// Basses.
    Bass,
    /// Bowed strings and string ensembles, and the fiddle.
    Strings,
    /// Choirs and synth voices.
    Voice,
    /// Brass.
    Brass,
    /// Reeds and pipes, the bagpipe and the shanai.
    Winds,
    /// Synth leads, pads and effects that play notes.
    Synth,
    /// Drum kits (a part with no program), and the unpitched percussion programs.
    Drums,
    /// The orchestra hit and the sound effects.
    Effects,
    /// The song's words: the Lyrics line heading the parts list, never a part's instrument.
    Lyrics,
}

impl PartKind {
    /// The kind of a part playing GM `program`, from 0; `None` is a drum part.
    pub fn of_program(program: Option<u8>) -> Self {
        let Some(program) = program else {
            return Self::Drums;
        };
        match program & 0x7F {
            0..=7 | 16..=23 => Self::Keys,
            8..=15 | 108 | 112..=114 => Self::Mallets,
            24..=31 | 104..=107 => Self::Guitar,
            32..=39 => Self::Bass,
            40..=51 | 110 => Self::Strings,
            52..=54 | 85 => Self::Voice,
            56..=63 => Self::Brass,
            64..=79 | 109 | 111 => Self::Winds,
            80..=103 => Self::Synth,
            115..=119 => Self::Drums,
            _ => Self::Effects,
        }
    }
}

/// A song as the screen shows it: its notes, its parts, and which parts the player plays.
#[derive(Debug, Clone, Copy)]
pub struct Shown<'a> {
    /// The song.
    pub song: &'a Song,
    /// Its parts.
    pub parts: &'a Parts,
    /// Whether the player plays each part, by part number.
    pub played: &'a [bool],
    /// The column each part's notes fall on, from 0 for the first, by part number; a part
    /// past the list, or on a column past [`Shown::columns`], falls on the first or the last.
    pub column: &'a [u8],
    /// How many columns there are, side by side: at least one.
    pub columns: u8,
    /// Whether a column of its own, left of [`Shown::columns`], shows every part falling, whatever
    /// is played (Show every part): the columns after it show the parts played, as without it.
    pub every: bool,
    /// Whether [the every column](Shown::every) is drawn as a grid instead: a box per kind of
    /// instrument ([`PartKind`]), each with its own keys fitted to its parts, or its own drum
    /// lanes; alone on the screen with no part played, else in the every column's place, left of
    /// the columns played. A song with a single kind keeps the one column.
    pub every_grid: bool,
    /// Whether, in [the grid](Shown::every_grid), notes fall as fast as on the whole stage: each
    /// box shows as much less of the song ahead as it is shorter. Off, every box shows the whole
    /// lookahead, and its notes fall slower the shorter it is.
    pub grid_speed: bool,
    /// How many columns fall on a row, the rest wrapping onto rows under it, each row a stage of
    /// its own with keys of its own: 0 keeps them all on one row, whatever there are. [The every
    /// column](Shown::every), where it shows beside the columns played rather than as [a
    /// grid](Shown::every_grid), is the first of them. The rows share the height evenly, so with
    /// [`Shown::grid_speed`] each shows as much less of the song ahead as it is shorter.
    pub row_columns: u8,
    /// Whether falling notes carry their note's name. While they do, the drum lanes narrow sooner,
    /// so the keys are wide enough for a sharp's name on one line.
    pub note_names: bool,
    /// Whether, with [`Shown::note_names`], every note of a run of one key in a part is named; off,
    /// only the first is.
    pub repeated_names: bool,
    /// Whether each part is muted, by part number.
    pub muted: &'a [bool],
    /// Whether each part is soloed, by part number. A part that is muted, or not soloed while
    /// another is, is silent: its notes fall as usual but light neither themselves nor any key.
    pub solo: &'a [bool],
    /// The loop's A and B, in microseconds, drawn across the falling notes as they come.
    pub loop_marks: [Option<u64>; 2],
    /// Semitones the player transposes by: melodic notes are drawn on the keys they sound on.
    pub transpose: i8,
    /// How the song's lyrics are drawn, in the row [`Screen::with_lyrics`] keeps; `None` hides
    /// them.
    pub lyrics: Option<LyricsView<'a>>,
    /// The column the Lyrics line is on, from 0, as a part's column is. While no part played
    /// falls on it, the lyrics have that column to themselves and are drawn there in two rows,
    /// KaraokeMachine's way, instead of in the row above the notes; `None` keeps them in the row.
    pub lyrics_column: Option<u8>,
    /// How notes are colored.
    pub scheme: Scheme,
    /// Whether the note colors are softened, in every scheme: each note, drum hit and lit key
    /// drawn at [`crate::color::SOFT`] of its color's own brightness.
    pub soft_colors: bool,
    /// Whether a note says how hard it is struck: a strong note marked by a white triangle
    /// across the top of its box, and, where the colors are the pitches', a soft one lifted
    /// toward white.
    /// The drum lanes show it whatever this says.
    pub note_strength: bool,
    /// Which chords the columns show: none, the song's chart, or those
    /// detected from each part's notes.
    pub roll_chords: RollChords,
    /// Whether a faint line falls across the columns at every beat, the bar's first in a
    /// color of its own.
    pub beat_lines: bool,
    /// Whether the moment to play is a line a little above the keys ([`Screen::HIT_LINE_US`] of
    /// fall), rather than the keys' top edge: a note crosses it as it sounds and falls on to the
    /// keys.
    pub hit_line: bool,
    /// Whether, with [`Shown::roll_chords`], the chord that last reached the keyboard is named in
    /// each column's top-right corner.
    pub last_chord: bool,
    /// Keys held down on a MIDI instrument, outside its drum channel, one bit per key: drawn with
    /// an outline and a mark, over whatever color the key has. 0 with no MIDI input.
    pub held: u128,
    /// The chord those keys spell, named above the left end of the keys: the app's
    /// to name, since it holds the split that says which of them are the left hand. `None` draws
    /// nothing, as when the setting is off, no MIDI instrument is playing, or the keys held spell
    /// no chord.
    pub played_chord: Option<&'a str>,
    /// Keys held on the instrument's drum channel (10), one bit per key: their drum lanes' pads are
    /// marked as held keys are, when the drum strip is shown; otherwise they mark nothing.
    pub held_drums: u128,
    /// Whether the drum strip is shown whenever the song has drums, even when the parts played
    /// have none: the drum notes of parts not played, or out of focus, fall in it dimmed. It also
    /// says whether [the grid](Shown::every_grid) has [a strip](Screen::grid_strip) at all:
    /// without it the grid shows no drum note, and its boxes take the whole width.
    pub drums_always: bool,
    /// Whether the drum lanes stay as narrow as they go, whatever room there is: the keys keep
    /// the rest of the width, and the pads' names are turned sideways.
    pub narrow_lanes: bool,
    /// Whether each column's keys fit the section of the song it is in, of at least
    /// fifteen seconds, rather than the whole song. The drum lanes keep the width the whole
    /// song's keys give them, so only the keys change.
    pub auto_fit: bool,
    /// The drum lanes silent, muted or left out of a solo, in [`DrumLane::ALL`]'s order: their
    /// pads are drawn switched off.
    pub muted_lanes: [bool; DrumLane::ALL.len()],
    /// The drum lanes soloed, in [`DrumLane::ALL`]'s order: their pads are framed.
    pub solo_lanes: [bool; DrumLane::ALL.len()],
    /// The part picked out on the screen, on every column its notes fall on, and how far back
    /// every other part is now, from 0 to 1 ([`crate::view::spotlight_strength`]); `None` while
    /// none is. The part picked out is drawn as it always is.
    pub spotlight: Option<(usize, f32)>,
}

/// The falling-notes screen for one song.
#[derive(Debug)]
pub struct Screen {
    range: KeyRange,
    /// How far ahead the screen shows, in microseconds: the time a note takes to fall.
    lookahead_us: u64,
    /// The lookahead of the box of [the grid](Shown::every_grid) being drawn, when it is not the
    /// screen's: see [`Shown::grid_speed`].
    box_lookahead_us: Cell<Option<u64>>,
    /// How each part is drawn, by part number.
    views: Vec<Box<dyn PartView>>,
    /// Whether each part, by part number, has drum notes.
    drum_parts: Vec<bool>,
    /// Each part's kind of instrument, by part number: which box of [the grid](Shown::every_grid)
    /// it falls in.
    part_kinds: Vec<PartKind>,
    /// Every part, as played: what falls on [the every column](Shown::every).
    all: Vec<bool>,
    /// Each part's color when notes are colored by part, by part number: see
    /// [`crate::color::part_colors`].
    part_colors: Vec<Rgb>,
    /// Whether the song has drum notes, in a part or in none.
    has_drums: bool,
    /// The lowest and highest melodic key each part plays, transposed, by part number, then the
    /// notes in no part's; `None` for a part with no melodic note. Empty for a screen not made
    /// for a song, which then has only the first column.
    part_keys: Vec<Option<(u8, u8)>>,
    /// Each part's melodic notes as `part_keys` counts them, `(start_us, end_us, key)`, for the
    /// sections of auto-fit.
    part_notes: Vec<Vec<(u64, u64, u8)>>,
    /// How long the song is, in microseconds.
    duration_us: u64,
    /// Where in the song each part plays and how busily, by part number: [`TIMELINE_BINS`] equal
    /// stretches of it, each the height of its bar in the part's timeline, from 0 (silent) to 1
    /// (the busiest stretch of any part); see [`timeline_heights`].
    activity: Vec<[f32; TIMELINE_BINS]>,
    /// Whether each of the song's notes starts a run of its key in its part, by note index; see
    /// [`run_starts`]. Empty for a screen not made for a song.
    run_starts: Vec<bool>,
    /// The sections of auto-fit for the last choices of parts it was asked for: a few, as [the
    /// grid](Shown::every_grid) asks for one per box every frame.
    fitted: RefCell<Vec<Fitted>>,
    /// Where the last frame drew each column's label, with the column's number from 0, for
    /// [`Screen::column_label_hit`]: a column's place depends on auto-fit's glide at that moment.
    column_labels: RefCell<Vec<(FRect, u8)>>,
    /// Where the last frame drew each part's notes on the columns, with the part's number, in the
    /// order they were drawn, for [`Screen::note_hit`]: the notes move with every frame.
    note_spots: RefCell<Vec<(FRect, usize)>>,
    /// Where the last frame drew each part's picture in a column's label, with the part's number,
    /// for [`Screen::icon_hit`].
    icon_spots: RefCell<Vec<(FRect, usize)>>,
    /// Where the last frame drew each box of [the grid](Shown::every_grid)'s falling notes, in the
    /// stage's pixels, and its parts by part number: a click there off a note picks among them.
    box_spots: RefCell<Vec<(FRect, Vec<usize>)>>,
    /// Where the last frame drew each column's falling notes, in the stage's own pixels, with the
    /// parts played on it, for [`Screen::column_box_hit`]: a click anywhere in a column picks its
    /// next part, as a click in a box of the grid does.
    column_spots: RefCell<Vec<(FRect, Vec<usize>)>>,
    /// How notes in no part are drawn, as drum guides.
    unassigned: DrumLanes,
    /// Whether the song has lyrics, so the screen keeps a row for them.
    has_lyrics: bool,
    /// Whether the song marks chords, so the lyrics row can keep a line for them.
    has_chords: bool,
    /// Height of the lyrics row over the falling notes; 0 with no row.
    lyrics_h: f32,
    /// Whether the frame being drawn has the lyrics on a column of their own, so the row above the
    /// notes is given back to them: see [`Shown::lyrics_column`].
    lyrics_apart: Cell<bool>,
    /// Where the drums of the stage being drawn fall: apart from it, or in it, or it is their
    /// strip. [`Screen::draw_columns`] sets it while the columns stand in rows of their own.
    drums_place: Cell<DrumsPlace>,
    /// The height the keys take in the stage being drawn, where it is not the one its own height
    /// asks for: [the rows' drum strip](Screen::draw_rows_strip) takes a row's, so its pads line
    /// up with the keyboards beside them rather than growing with its own height.
    keys_h_set: Cell<Option<f32>>,
    /// The chords detected from each part's notes, transposed, as the columns label them: each
    /// change's start and the chord's name, by part number. Empty for a screen not made for a
    /// song.
    part_chords: roll_chords::PartMarks,
    /// As [`Screen::part_chords`], each change where it is struck.
    part_chords_struck: roll_chords::PartMarks,
    /// How long each part names a chord, in microseconds, by part number: a column shows the
    /// chords of the part on it that names them longest.
    part_chords_us: Vec<u64>,
}

impl Default for Screen {
    fn default() -> Self {
        Self::new(KeyRange::PIANO)
    }
}

/// The sections of auto-fit for one choice of parts.
#[derive(Debug)]
struct Fitted {
    /// The parts played, each part's column, how many columns, whether the every column shows,
    /// and the lookahead, they were made for.
    key: (Vec<bool>, Vec<u8>, u8, bool, u64),
    /// Each column's sections.
    columns: Vec<Sections>,
}

/// What auto-fit shows at a moment.
#[derive(Debug, Clone)]
struct FitNow {
    /// Each column's keys.
    columns: Vec<Glide>,
    /// The change of keys coming into view on each column.
    coming: Vec<Option<Change>>,
}

impl Screen {
    /// The drum strip's widest share of the window.
    const DRUM_SHARE: f32 = 0.35;
    /// A white key's width the drum lanes leave the keys before taking their own, in pixels, with
    /// note names hidden; shown, [`view::WHITE_FOR_NAMES`].
    const COMFORT_WHITE: f32 = 22.0;
    /// The narrowest a drum lane gets however small the font is, in pixels: the floor under
    /// [`Self::narrowest_lane`].
    const MIN_LANE: f32 = 20.0;
    /// The room a lane keeps either side of a name turned sideways down it, in pixels.
    const LANE_NAME_ROOM: f32 = 10.0;
    /// A drum lane's share of its names' width while no drum part is played.
    const NARROW_LANE: f32 = 0.6;
    /// The room between two columns, in pixels.
    const COLUMN_GAP: f32 = 16.0;
    /// The room between the drum strip and the keys right of it, in pixels: the trench the
    /// divider is drawn in, as wide as the room between two columns.
    const STRIP_GAP: f32 = Self::COLUMN_GAP;
    /// How many choices of parts auto-fit keeps the sections of: one for each box of [the
    /// grid](Shown::every_grid), with room for the columns as played.
    const FITTED_KEPT: usize = 16;
    /// The room between two boxes of [the grid](Shown::every_grid), in pixels.
    const GRID_GAP: f32 = 6.0;
    /// The room between two [rows of columns](Shown::row_columns), in pixels: a box's room,
    /// since the rows read as boxes too.
    const ROW_GAP: f32 = Self::GRID_GAP;
    /// The room between [the grid](Shown::every_grid) and the columns played right of it, in
    /// pixels: wider than the room between two boxes, since the rule dividing the two halves of
    /// the stage is drawn down its middle and reads as a rule only with dark on either side.
    const GRID_SPLIT: f32 = 16.0;
    /// The color of that room: darker than the stage, so the boxes read as boxes.
    const GRID_GAP_COLOR: Rgb = (10, 10, 14);
    /// The width against the height a box of [the grid](Shown::every_grid) is laid out nearest
    /// to: wider than tall, as keys are.
    const GRID_SHAPE: f32 = 1.6;
    /// The least share of the width [the grid](Shown::every_grid) takes beside the columns played.
    const GRID_BESIDE: f32 = 0.4;
    /// The least width a pad of [the grid's row of drum pads](Screen::grid_pads) needs for its
    /// drum to read: under it the row shows the six lanes rather than every drum sound.
    const GRID_PAD_W: f32 = 56.0;
    /// The room [the grid's row of drum pads](Screen::grid_pads) keeps above and below a line of
    /// its labels, in pixels: the band is that line and a little more, and no taller.
    const GRID_PADS_ROOM: f32 = 9.0;
    /// The order of the boxes of [the grid](Shown::every_grid): the melodic percussion last,
    /// under the rest. The drums themselves have no box, but [a row of
    /// pads](Screen::grid_pads).
    const GRID_ORDER: [PartKind; 11] = [
        PartKind::Keys,
        PartKind::Mallets,
        PartKind::Guitar,
        PartKind::Bass,
        PartKind::Strings,
        PartKind::Voice,
        PartKind::Brass,
        PartKind::Winds,
        PartKind::Synth,
        PartKind::Effects,
        PartKind::Drums,
    ];
    /// The most columns there can be: a column's number is one digit.
    pub const MAX_COLUMNS: u8 = 9;

    /// How long a note falls below the hit line before it reaches the keys, in microseconds: a
    /// short way, so the line stays close to the keys, but long enough to see a note cross it.
    pub const HIT_LINE_US: u64 = 250_000;
    /// Each column's own color, by its number from 0, the same whichever song is shown: its number
    /// chip over the column and the Play box of every part played on it are filled with it, so a
    /// part's column is told at a glance. One for each of the [`Self::MAX_COLUMNS`].
    const COLUMN_COLORS: [Rgb; Self::MAX_COLUMNS as usize] = [
        (130, 210, 140),
        (110, 170, 240),
        (240, 150, 90),
        (200, 140, 235),
        (235, 210, 90),
        (90, 205, 205),
        (240, 120, 150),
        (175, 205, 95),
        (195, 165, 125),
    ];

    /// The color of [the every column](Shown::every)'s number chip: a neutral one, as no part's
    /// Play box is in it.
    const EVERY_COLOR: Rgb = (215, 215, 222);

    /// The color of column `column`, from 0, out of `columns`: the first column's own color even
    /// when it is the only one, so a part's chip reads the same whether or not the song has more
    /// columns. A column past the last is the last, as its parts fall there.
    pub(crate) fn column_color(column: u8, columns: u8) -> Rgb {
        let last = columns.clamp(1, Self::MAX_COLUMNS) - 1;
        Self::COLUMN_COLORS[usize::from(column.min(last))]
    }

    /// Each part's timeline, by part number: how busily it plays in each of [`TIMELINE_BINS`]
    /// stretches of the song, from 0 to 1. Empty for a screen not made for a song.
    #[must_use]
    pub fn timelines(&self) -> &[[f32; TIMELINE_BINS]] {
        &self.activity
    }

    /// How far into the song `now_us` is, from 0 to 1, for the mark across the timelines.
    #[must_use]
    pub fn progress(&self, now_us: u64) -> f32 {
        (now_us as f32 / self.duration_us.max(1) as f32).clamp(0.0, 1.0)
    }

    /// The keys of a column with no melodic part on it, beside others: the octave from middle C.
    const EMPTY_COLUMN: KeyRange = KeyRange {
        first: 60,
        last: 72,
    };
    /// A white key's widest, against the keyboard's height, so a few octaves on a wide window
    /// do not make fat notes; the keyboard is centered in the room left over.
    const MAX_WHITE_SHARE: f32 = 0.35;
    /// A box of [the grid](Shown::every_grid)'s share of its height the keys take; see
    /// [`Screen::grid_keys_h`].
    const GRID_KEYS_SHARE: f32 = 0.12;
    /// How tall the keys of a box of [the grid](Shown::every_grid) are asked to be at the least,
    /// in pixels: a comfortable keyboard, which a box only short of room gives up (see
    /// [`Screen::grid_keys_h`]).
    const GRID_KEYS_WANT: f32 = 36.0;
    /// The shortest the keys of a box of [the grid](Shown::every_grid) get, in pixels, however
    /// tight the box: a strip the eye can still read as a keyboard under the notes.
    const GRID_KEYS_MIN: f32 = 12.0;
    /// The most of a box of [the grid](Shown::every_grid)'s height its keys take while they are
    /// being lifted to [`Screen::GRID_KEYS_WANT`]: past this the keys would crowd out the notes
    /// falling, which is what the box is read for.
    const GRID_KEYS_LIFT: f32 = 0.18;
    /// The tallest the keys of a box of [the grid](Shown::every_grid) get, in pixels.
    const GRID_KEYS_MAX: f32 = 120.0;

    /// A screen showing `range`.
    pub fn new(range: KeyRange) -> Self {
        Self {
            range,
            lookahead_us: 3_000_000,
            box_lookahead_us: Cell::new(None),
            views: Vec::new(),
            drum_parts: Vec::new(),
            part_kinds: Vec::new(),
            all: Vec::new(),
            part_colors: Vec::new(),
            has_drums: false,
            part_keys: Vec::new(),
            part_notes: Vec::new(),
            duration_us: 0,
            activity: Vec::new(),
            fitted: RefCell::new(Vec::new()),
            column_labels: RefCell::new(Vec::new()),
            note_spots: RefCell::new(Vec::new()),
            icon_spots: RefCell::new(Vec::new()),
            box_spots: RefCell::new(Vec::new()),
            column_spots: RefCell::new(Vec::new()),
            unassigned: DrumLanes,
            run_starts: Vec::new(),
            has_lyrics: false,
            has_chords: false,
            lyrics_h: 0.0,
            lyrics_apart: Cell::new(false),
            drums_place: Cell::new(DrumsPlace::Together),
            keys_h_set: Cell::new(None),
            part_chords: Vec::new(),
            part_chords_struck: Vec::new(),
            part_chords_us: Vec::new(),
        }
    }

    /// Keeps a row above the falling notes for lyrics drawn in `font`, when the song has lyrics
    /// and `font` is given (the lyrics are shown); otherwise the notes take the room. With
    /// `chords`, and a song that marks chords, the row keeps a line for them over the words.
    pub fn with_lyrics(mut self, font: Option<&Text>, chords: bool) -> Self {
        self.set_lyrics(font, chords);
        self
    }

    /// As [`Screen::with_lyrics`], for the screen in place: when the lyrics or the chords are
    /// shown or hidden.
    pub fn set_lyrics(&mut self, font: Option<&Text>, chords: bool) {
        self.lyrics_h = match font {
            Some(font) if self.has_lyrics => lyrics::row_height(font, chords && self.has_chords),
            _ => 0.0,
        };
    }

    /// A screen fitted to the keys `song` plays transposed by `transpose` (leaving out stray
    /// keys, which are not drawn: see [`Song::shown_key_range`]), with a column for
    /// each melodic part of `parts` and drum lanes for each part with drum notes.
    pub fn for_song(song: &Song, parts: &Parts, transpose: i8) -> Self {
        let shift = |key: u8| (i16::from(key) + i16::from(transpose)).clamp(0, 127) as u8;
        let shown = song.shown_key_range();
        let mut screen = match shown {
            Some((lo, hi)) => Self::new(KeyRange::around(shift(lo), shift(hi))),
            None => Self::default(),
        };
        screen.has_lyrics = !song.lyrics.is_empty();
        screen.has_chords = !song.chord_marks.is_empty();
        screen.drum_parts = vec![false; parts.parts.len()];
        screen.all = vec![true; parts.parts.len()];
        screen.part_kinds = parts
            .parts
            .iter()
            .map(|part| PartKind::of_program(part.program))
            .collect();
        screen.part_colors = crate::color::part_colors(screen.part_kinds.iter().copied());
        screen.part_keys = vec![None; parts.parts.len() + 1];
        screen.part_notes = vec![Vec::new(); parts.parts.len() + 1];
        screen.duration_us = song.duration_us;
        screen.run_starts = run_starts(&song.notes, &parts.note_part);
        let mut sounding = vec![[false; TIMELINE_BINS]; parts.parts.len()];
        let mut onsets = vec![[0u32; TIMELINE_BINS]; parts.parts.len()];
        for (i, note) in song.notes.iter().enumerate() {
            let part = usize::from(parts.note_part.get(i).copied().unwrap_or(NO_PART));
            if let (Some(on), Some(starts)) = (sounding.get_mut(part), onsets.get_mut(part)) {
                let (from, to) = timeline_bins(note.start_us, note.end_us, song.duration_us);
                on[from..=to].fill(true);
                starts[from] += 1;
            }
            if !note.drums {
                // A stray key stretches neither column, as it does not stretch the one.
                if !shown.is_some_and(|(lo, hi)| (lo..=hi).contains(&note.key)) {
                    continue;
                }
                let part = parts.note_part.get(i).copied().unwrap_or(NO_PART);
                let slot = usize::from(part).min(parts.parts.len());
                let key = shift(note.key);
                let keys = &mut screen.part_keys[slot];
                *keys = Some(keys.map_or((key, key), |(lo, hi)| (lo.min(key), hi.max(key))));
                screen.part_notes[slot].push((note.start_us, note.end_us, key));
                continue;
            }
            screen.has_drums = true;
            let part = parts.note_part.get(i).copied().unwrap_or(NO_PART);
            if let Some(drums) = screen.drum_parts.get_mut(usize::from(part)) {
                *drums = true;
            }
        }
        screen.activity = timeline_heights(&sounding, &onsets);
        (
            screen.part_chords,
            screen.part_chords_struck,
            screen.part_chords_us,
        ) = roll_chords::part_marks(song, parts, transpose);
        screen.views = screen
            .drum_parts
            .iter()
            .map(|&drums| {
                if drums {
                    Box::new(DrumLanes) as Box<dyn PartView>
                } else {
                    Box::new(PianoRoll)
                }
            })
            .collect();
        screen
    }

    /// How far ahead the stage being drawn shows, in microseconds: the screen's lookahead, or the
    /// box of the grid's being drawn.
    fn lookahead(&self) -> u64 {
        self.box_lookahead_us.get().unwrap_or(self.lookahead_us)
    }

    /// The lookahead of a box of [the grid](Shown::every_grid) `rect` in a stage `size`, with
    /// [`Shown::grid_speed`]: the screen's, shortened as much as the box's falling area is shorter
    /// than the whole stage's, so notes fall as fast; `None` keeps the screen's.
    fn box_lookahead(
        &self,
        shown: &Shown,
        (_, height): (f32, f32),
        rect: FRect,
        keys_h: f32,
    ) -> Option<u64> {
        if !shown.grid_speed {
            return None;
        }
        let whole = height - self.top() - Self::keys_h(height);
        let fall = rect.h - keys_h;
        let share = (fall / whole.max(1.0)).clamp(0.05, 1.0);
        Some((self.lookahead_us as f64 * f64::from(share)) as u64)
    }

    /// The lyrics row, at the top of a stage `width` wide; `None` when no row is kept, or the
    /// lyrics are on a column of their own.
    fn lyrics_row(&self, width: f32) -> Option<FRect> {
        let h = self.top();
        (h > 0.0).then(|| FRect::new(0.0, 0.0, width, h))
    }

    /// Top of the falling area: under the lyrics row, if any.
    fn top(&self) -> f32 {
        if self.lyrics_apart.get() {
            0.0
        } else {
            self.lyrics_h
        }
    }

    /// The parts' own column, from 0, that the lyrics have to themselves for `shown`: the
    /// Lyrics line's, while the song has lyrics and they are shown, and no part played falls on
    /// it. It is theirs with no part played at all, [the every column](Shown::every) included,
    /// which then draws beside it rather than taking the whole width.
    fn lyrics_alone(&self, shown: &Shown) -> Option<usize> {
        let column = shown.lyrics_column?;
        if shown.lyrics.is_none() || !self.has_lyrics {
            return None;
        }
        let place = Place::of(shown);
        let own = usize::from(column).min(place.count.saturating_sub(1));
        let played = |part: usize| shown.played.get(part).copied().unwrap_or(false);
        let taken = (0..self.views.len()).any(|part| played(part) && place.own(part) == own);
        (!taken).then_some(own)
    }

    /// The column whose label the last frame drew at `(x, y)`, numbered from 0: a click there names
    /// it.
    pub fn column_label_hit(&self, x: f32, y: f32) -> Option<u8> {
        self.column_labels
            .borrow()
            .iter()
            .find(|(spot, _)| {
                x >= spot.x && x < spot.x + spot.w && y >= spot.y && y < spot.y + spot.h
            })
            .map(|&(_, column)| column)
    }

    /// The part whose picture the last frame drew at `(x, y)` in a column's label, or a box's of
    /// the grid, in the stage's pixels: a click there picks the part.
    pub fn icon_hit(&self, x: f32, y: f32) -> Option<usize> {
        self.icon_spots
            .borrow()
            .iter()
            .find(|(spot, _)| {
                x >= spot.x && x < spot.x + spot.w && y >= spot.y && y < spot.y + spot.h
            })
            .map(|&(_, part)| part)
    }

    /// The parts of the box of [the grid](Shown::every_grid) whose falling notes the last frame
    /// drew around `(x, y)`, in the stage's pixels, by part number: a click there off a note picks
    /// the next of them.
    pub fn grid_box_hit(&self, x: f32, y: f32) -> Option<Vec<usize>> {
        self.box_spots
            .borrow()
            .iter()
            .find(|(spot, _)| {
                x >= spot.x && x < spot.x + spot.w && y >= spot.y && y < spot.y + spot.h
            })
            .map(|(_, parts)| parts.clone())
    }

    /// The parts played on the column whose falling notes the last frame drew around `(x, y)`, in
    /// the stage's pixels, by part number: a click there off a note picks the next of them.
    pub fn column_box_hit(&self, x: f32, y: f32) -> Option<Vec<usize>> {
        self.column_spots
            .borrow()
            .iter()
            .find(|(spot, _)| {
                x >= spot.x && x < spot.x + spot.w && y >= spot.y && y < spot.y + spot.h
            })
            .map(|(_, parts)| parts.clone())
    }

    /// The part whose note the last frame drew at `(x, y)` on a column, in the stage's pixels: the
    /// one drawn on top where notes overlap. A click there picks the part.
    pub fn column_note_hit(&self, x: f32, y: f32) -> Option<usize> {
        self.note_spots
            .borrow()
            .iter()
            .rev()
            .find(|(spot, _)| {
                x >= spot.x && x < spot.x + spot.w && y >= spot.y && y < spot.y + spot.h
            })
            .map(|&(_, part)| part)
    }

    /// The part whose note the last frame drew at `(x, y)`, or nearest within `slop` pixels of
    /// it, in the stage's pixels: a finger is wider and less steady than a pointer, and a note of
    /// a black key, or one of a short note, is a thin box. A note the point is on wins over one
    /// only near it, then the nearest, then the one drawn later, which is the one on top.
    pub fn column_note_hit_near(&self, x: f32, y: f32, slop: f32) -> Option<usize> {
        if let Some(part) = self.column_note_hit(x, y) {
            return Some(part);
        }
        if slop <= 0.0 {
            return None;
        }
        self.note_spots
            .borrow()
            .iter()
            .enumerate()
            .filter_map(|(drawn, &(spot, part))| {
                let dx = (spot.x - x).max(x - (spot.x + spot.w)).max(0.0);
                let dy = (spot.y - y).max(y - (spot.y + spot.h)).max(0.0);
                let away = dx.hypot(dy);
                (away <= slop).then_some((away, drawn, part))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)))
            .map(|(_, _, part)| part)
    }

    /// The area the falling notes take in a frame `size` (width, height).
    fn falling_area(&self, size: (f32, f32)) -> FRect {
        let top = self.top();
        let hit_y = size.1 - Self::keys_h(size.1);
        FRect::new(0.0, top, size.0, (hit_y - top).max(1.0))
    }

    /// What a click at `(x, y)` hit while the overlay's list is open, in pixels of a frame
    /// `size`; `None` with no list open.
    pub fn choice_hit(
        &self,
        text: &Text,
        size: (f32, f32),
        overlay: &Overlay,
        x: f32,
        y: f32,
    ) -> Option<ChoiceHit> {
        let list = overlay.choices.as_ref()?;
        Some(ChoiceLayout::new(text, self.falling_area(size), list, overlay.scale).hit(list, x, y))
    }

    /// The area the keys sheet is laid out over in a stage `size`: all of it, less a margin.
    fn help_area(&self, size: (f32, f32)) -> FRect {
        FRect::new(8.0, 8.0, (size.0 - 16.0).max(1.0), (size.1 - 16.0).max(1.0))
    }

    /// Whether a click at `(x, y)` is on the keys sheet, in pixels of a frame `size`; `None`
    /// with the sheet closed.
    pub fn help_hit(
        &self,
        text: &Text,
        size: (f32, f32),
        overlay: &Overlay,
        x: f32,
        y: f32,
    ) -> Option<bool> {
        let sheet = overlay.help.as_ref()?;
        Some(HelpLayout::new(text, self.help_area(size), sheet).inside(x, y))
    }

    /// How many pages the keys sheet takes in a frame `size`; 0 with the sheet closed.
    pub fn help_pages(&self, text: &Text, size: (f32, f32), overlay: &Overlay) -> usize {
        overlay.help.as_ref().map_or(0, |sheet| {
            HelpLayout::new(text, self.help_area(size), sheet)
                .pages
                .len()
        })
    }

    fn keys_h(height: f32) -> f32 {
        (height * 0.18).clamp(60.0, 200.0)
    }

    /// How tall the keys are in a box of [the grid](Shown::every_grid) `height` pixels tall:
    /// [`Screen::GRID_KEYS_SHARE`] of it, a smaller share than a stage's. The grid is where a
    /// player looks for which part an instrument they hear is on, so what matters in a box is the
    /// notes falling, not the keys under them or the letters on either: the keys give their room
    /// to the falling area, and a key or a note too small for its letter simply loses it.
    ///
    /// A box short of that share is lifted to [`Screen::GRID_KEYS_WANT`], a keyboard that still
    /// reads, but only as far as [`Screen::GRID_KEYS_LIFT`] of the box: a grid of many small boxes
    /// keeps its notes falling and lets the keys go down to a strip
    /// [`Screen::GRID_KEYS_MIN`] tall. A white key is capped against the keys' height
    /// ([`Screen::max_white`]), which holds it at [`NARROW_WHITE`] however short they are.
    fn grid_keys_h(height: f32) -> f32 {
        let want = (height * Self::GRID_KEYS_SHARE).min(Self::GRID_KEYS_MAX);
        want.max(Self::GRID_KEYS_WANT.min(height * Self::GRID_KEYS_LIFT))
            .max(Self::GRID_KEYS_MIN)
    }

    /// The widest a white key gets under keys `keys_h` pixels tall: [`Screen::MAX_WHITE_SHARE`] of
    /// their height, never under [`NARROW_WHITE`], so keys shortened to fit a small box of
    /// [the grid](Shown::every_grid) leave the notes above them wide enough to read. A stage's
    /// keys are tall enough that the floor never binds.
    fn max_white(keys_h: f32) -> f32 {
        (keys_h * Self::MAX_WHITE_SHARE).max(NARROW_WHITE)
    }

    /// The height the keys take in the stage being drawn, `height` pixels tall: [what it is told
    /// to take](Screen::keys_h_set), or what its own height asks for.
    fn keys_height(&self, height: f32) -> f32 {
        self.keys_h_set
            .get()
            .unwrap_or_else(|| Self::keys_h(height))
    }

    /// The side of the note marking the part that plays the sung line, and of a part's kind
    /// picture.
    fn note_side(text: &Text) -> f32 {
        (text.small().line_height() * 0.8).max(8.0)
    }

    /// Draws one frame at `now_us` into `stage`, a rectangle of `canvas` in pixels, which is
    /// filled first: the notes, the keys, the columns' labels and the parts list. Everything is
    /// laid out in the stage's own pixels, from its top left, as every hit test takes them.
    pub fn draw(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        shown: Option<Shown>,
        now_us: u64,
        overlay: &Overlay,
        stage: FRect,
    ) -> Result<(), sdl3::Error> {
        self.note_spots.borrow_mut().clear();
        self.icon_spots.borrow_mut().clear();
        self.column_labels.borrow_mut().clear();
        self.box_spots.borrow_mut().clear();
        self.column_spots.borrow_mut().clear();
        self.lyrics_apart
            .set(shown.is_some_and(|s| self.lyrics_have_column(&s)));
        let cells = shown.and_then(|s| self.grid_cells(text, &s, (stage.w, stage.h)));
        if let Some(s) = shown
            && let Some(cells) = cells
        {
            let grid_w = self.grid_width(text, &s, (stage.w, stage.h));
            // The columns played start where the grid ends, taking the room it trimmed off its
            // boxes as well as the share it was never given.
            let beside = self.grid_room(&s, stage.w) < stage.w;
            let drawn = self
                .draw_beside_grid(canvas, text, s, now_us, overlay, (grid_w, beside, stage))
                .and_then(|()| {
                    self.draw_grid(
                        canvas,
                        text,
                        shown,
                        now_us,
                        overlay,
                        (&cells, stage, grid_w, beside),
                    )
                });
            canvas.set_viewport(None);
            return drawn;
        }
        self.draw_columns(canvas, text, shown, now_us, overlay, stage)
    }

    /// Draws the columns played right of [the grid](Shown::every_grid) `grid_w` wide in `stage`,
    /// as they are drawn without the every column, when a part is played: their lyrics row is left
    /// for the grid to draw across the whole stage. Where they drew their notes, pictures and
    /// labels is kept in the stage's pixels. `beside` says whether there are columns there at
    /// all: the grid alone keeps the stage even where it draws in less of it than it was given.
    fn draw_beside_grid(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        shown: Shown,
        now_us: u64,
        overlay: &Overlay,
        (grid_w, beside, stage): (f32, bool, FRect),
    ) -> Result<(), sdl3::Error> {
        if !beside || grid_w >= stage.w {
            return Ok(());
        }
        let x0 = grid_w + Self::GRID_SPLIT;
        let rest = FRect::new(stage.x + x0, stage.y, (stage.w - x0).max(1.0), stage.h);
        let beside = Some(self.beside_shown(&shown));
        let drawn = self.draw_columns(canvas, text, beside, now_us, overlay, rest);
        for (spot, _) in self.note_spots.borrow_mut().iter_mut() {
            spot.x += x0;
        }
        for (spot, _) in self.icon_spots.borrow_mut().iter_mut() {
            spot.x += x0;
        }
        for (spot, _) in self.column_labels.borrow_mut().iter_mut() {
            spot.x += x0;
        }
        for (spot, _) in self.column_spots.borrow_mut().iter_mut() {
            spot.x += x0;
        }
        drawn
    }

    /// Draws `shown` into `area`, a rectangle of the canvas: as one stage, or, where [the
    /// columns](Shown::row_columns) do not all fit one row, as a row of columns under another,
    /// each a stage of its own with keys of its own, under one lyrics row across the top. Where
    /// the notes, pictures and labels were drawn is kept in `area`'s own pixels.
    fn draw_columns(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        shown: Option<Shown>,
        now_us: u64,
        overlay: &Overlay,
        area: FRect,
    ) -> Result<(), sdl3::Error> {
        let rows = shown.as_ref().and_then(|s| self.column_rows(s));
        let (Some(whole), Some(rows)) = (shown, rows) else {
            canvas.set_viewport(Some(stage_rect(area)));
            let drawn = self.draw_stage(
                canvas,
                text,
                shown,
                now_us,
                overlay,
                ((area.w, area.h), Inside::Stage),
            );
            canvas.set_viewport(None);
            return drawn;
        };
        canvas.set_viewport(Some(stage_rect(area)));
        // The room between the rows, in the room's own color, as between the grid's boxes.
        canvas.set_draw_color(rgb(Self::GRID_GAP_COLOR));
        canvas.fill_rect(FRect::new(0.0, 0.0, area.w, area.h))?;
        if let (Some(view), Some(row)) = (whole.lyrics, self.lyrics_row(area.w)) {
            canvas.set_draw_color(rgb(crate::ui::theme::STAGE));
            canvas.fill_rect(row)?;
            draw_lyrics(canvas, view, whole.song, now_us, row)?;
        }
        // The rows share one strip of drum lanes, down the left of them all: each row drawing
        // lanes of its own showed the drums once a row.
        let strip_w = self
            .rows_strip(text, overlay.words(), whole, area.w)
            .unwrap_or(0.0);
        let rows_x = if strip_w > 0.0 {
            strip_w + Self::STRIP_GAP
        } else {
            0.0
        };
        let rows_w = (area.w - rows_x).max(1.0);
        let row_rects = self.row_rects(rows.len(), (rows_w, area.h));
        if strip_w > 0.0 {
            self.draw_rows_strip(
                canvas,
                text,
                &whole,
                now_us,
                overlay,
                (area, strip_w, row_rects.first().copied()),
            )?;
        }
        self.drums_place.set(DrumsPlace::Apart);
        for (row, rect) in rows.iter().zip(&row_rects) {
            let rect = *rect;
            let (played, column) = Self::row_parts(&whole, row);
            let shown = self.row_shown(&whole, row, (&played, &column));
            canvas.set_viewport(Some(stage_rect(FRect::new(
                area.x + rows_x + rect.x,
                area.y + rect.y,
                rect.w,
                rect.h,
            ))));
            let (notes, icons, labels, columns) = (
                self.note_spots.borrow().len(),
                self.icon_spots.borrow().len(),
                self.column_labels.borrow().len(),
                self.column_spots.borrow().len(),
            );
            self.box_lookahead_us.set(self.box_lookahead(
                &whole,
                (area.w, area.h),
                rect,
                Self::keys_h(rect.h),
            ));
            let drawn = self.draw_stage(
                canvas,
                text,
                Some(shown),
                now_us,
                overlay,
                ((rect.w, rect.h), Inside::Row),
            );
            self.box_lookahead_us.set(None);
            drawn?;
            for (spot, _) in &mut self.note_spots.borrow_mut()[notes..] {
                spot.y += rect.y;
                spot.x += rows_x;
            }
            for (spot, _) in &mut self.icon_spots.borrow_mut()[icons..] {
                spot.y += rect.y;
                spot.x += rows_x;
            }
            for (spot, _) in &mut self.column_labels.borrow_mut()[labels..] {
                spot.y += rect.y;
                spot.x += rows_x;
            }
            for (spot, _) in &mut self.column_spots.borrow_mut()[columns..] {
                spot.y += rect.y;
                spot.x += rows_x;
            }
        }
        self.drums_place.set(DrumsPlace::Together);
        canvas.set_viewport(None);
        Ok(())
    }

    /// Draws the strip of drum lanes [the rows of columns](Screen::rows_strip) share, or [the
    /// boxes of the grid](Screen::grid_strip), `strip_w` wide down the left of `area`, under the
    /// lyrics row: a stage of its own holding only the drums, every row's or box's alike. `row`
    /// is the first row's or box's place, which gives the strip the lookahead that has its notes
    /// fall as fast as that one's, however much further ahead its own height lets it show.
    fn draw_rows_strip(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        whole: &Shown,
        now_us: u64,
        overlay: &Overlay,
        (area, strip_w, row): (FRect, f32, Option<FRect>),
    ) -> Result<(), sdl3::Error> {
        let top = self.top();
        let height = (area.h - top).max(1.0);
        let zeros = vec![0u8; whole.column.len().max(self.views.len())];
        let shown = Shown {
            column: &zeros,
            columns: 1,
            every: false,
            every_grid: false,
            lyrics: None,
            lyrics_column: None,
            row_columns: 0,
            ..*whole
        };
        let was = self.drums_place.replace(DrumsPlace::Only);
        // The pads are as tall as a row's keys, so they line up with the keyboards beside them.
        let keys_h = row.map(|row| Self::keys_h(row.h));
        self.keys_h_set.set(keys_h);
        self.box_lookahead_us
            .set(self.strip_lookahead(whole, area, row, height));
        canvas.set_viewport(Some(stage_rect(FRect::new(
            area.x,
            area.y + top,
            strip_w,
            height,
        ))));
        let notes = self.note_spots.borrow().len();
        let drawn = self.draw_stage(
            canvas,
            text,
            Some(shown),
            now_us,
            overlay,
            ((strip_w, height), Inside::Row),
        );
        self.box_lookahead_us.set(None);
        self.keys_h_set.set(None);
        self.drums_place.set(was);
        drawn?;
        for (spot, _) in &mut self.note_spots.borrow_mut()[notes..] {
            spot.y += top;
        }
        Ok(())
    }

    /// The lookahead of [the rows' drum strip](Screen::draw_rows_strip), `height` pixels tall in
    /// a stage `area`, with `row` the first row: the one that has its notes fall as fast as that
    /// row's, so the strip shows more of what is coming rather than running faster than the
    /// columns beside it. Without a row, or with [`Shown::grid_speed`] off and no row to match,
    /// the screen's own.
    fn strip_lookahead(
        &self,
        shown: &Shown,
        area: FRect,
        row: Option<FRect>,
        height: f32,
    ) -> Option<u64> {
        let row = row?;
        let keys_h = Self::keys_h(row.h);
        let (fall, row_fall) = (height - keys_h, row.h - keys_h);
        if fall <= 0.0 || row_fall <= 0.0 {
            return None;
        }
        // A row's own lookahead, the screen's where every row shows the whole of it.
        let row_ahead = self
            .box_lookahead(shown, (area.w, area.h), row, keys_h)
            .unwrap_or(self.lookahead_us) as f64;
        Some((row_ahead * f64::from(fall / row_fall)) as u64)
    }

    /// The [rows of columns](Shown::row_columns) `shown` is drawn on, each the columns on it by
    /// their own numbers, [the every column](Shown::every) as `None` first where it shows; `None`
    /// when they all fit one row, which is how they are drawn without the setting.
    fn column_rows(&self, shown: &Shown) -> Option<Vec<Vec<Option<u8>>>> {
        let per = usize::from(shown.row_columns);
        if per == 0 {
            return None;
        }
        let (column, numbers) = self.columns_kept(shown);
        let items: Vec<Option<u8>> = shown
            .every
            .then_some(None)
            .into_iter()
            .chain(numbers.iter().copied().map(Some))
            .collect();
        // A column of drums takes no place of its own in the rows: its lanes are in the strip
        // they share, down the left of them all. With nothing else to draw, the rows keep it.
        let kept = self.kept_shown(*shown, &column, &numbers);
        let kinds = self.column_kinds(&kept);
        let melodic: Vec<Option<u8>> = items
            .iter()
            .enumerate()
            .filter(|(at, _)| kinds.get(*at) != Some(&ColumnKind::Drums))
            .map(|(_, item)| *item)
            .collect();
        let items = if melodic.is_empty() { items } else { melodic };
        (items.len() > per).then(|| items.chunks(per).map(<[Option<u8>]>::to_vec).collect())
    }

    /// Where each of `rows` [rows of columns](Shown::row_columns) lies in a stage `size`, under
    /// the lyrics row: an even share of the height left, [`Screen::ROW_GAP`] apart.
    fn row_rects(&self, rows: usize, (width, height): (f32, f32)) -> Vec<FRect> {
        let top = self.top();
        let gaps = Self::ROW_GAP * rows.saturating_sub(1) as f32;
        let h = ((height - top - gaps) / rows.max(1) as f32).max(1.0);
        (0..rows)
            .map(|row| FRect::new(0.0, top + row as f32 * (h + Self::ROW_GAP), width, h))
            .collect()
    }

    /// `shown` as [a row of columns](Shown::row_columns) `row` shows it: `played` and `column`
    /// from [`Screen::row_parts`], and [the every column](Shown::every) only where the row holds
    /// it. The lyrics go to the row holding [the column they have to
    /// themselves](Screen::lyrics_alone); without such a column they are drawn once over the
    /// rows, so no row keeps them.
    fn row_shown<'a>(
        &self,
        shown: &Shown<'a>,
        row: &[Option<u8>],
        (played, column): (&'a [bool], &'a [u8]),
    ) -> Shown<'a> {
        let lyrics = self
            .lyrics_alone(shown)
            .filter(|&own| row.contains(&Some(own as u8)))
            .and(shown.lyrics);
        Shown {
            played,
            column,
            every: row.contains(&None),
            lyrics,
            row_columns: 0,
            ..*shown
        }
    }

    /// The parts played, and each part's column, as [a row of columns](Shown::row_columns) `row`
    /// shows them: only the parts on its columns are played, and every other part is moved to the
    /// row's first column, so the columns of the other rows hold nothing and are left out, while
    /// each column of this row keeps its own number and color.
    fn row_parts(shown: &Shown, row: &[Option<u8>]) -> (Vec<bool>, Vec<u8>) {
        let place = Place::of(shown);
        let first = row.iter().find_map(|&column| column).unwrap_or(0);
        let here = |part: usize| row.contains(&Some(place.own(part) as u8));
        let parts = shown.column.len().max(shown.played.len());
        let played = (0..parts)
            .map(|part| here(part) && shown.played.get(part).copied().unwrap_or(false))
            .collect();
        let column = (0..parts)
            .map(|part| {
                if here(part) {
                    place.own(part) as u8
                } else {
                    first
                }
            })
            .collect();
        (played, column)
    }

    /// `shown` as the columns beside [the grid](Shown::every_grid) show it: without the every
    /// column, which the grid stands for, or the lyrics, which the grid draws across the stage,
    /// unless they have a column of their own among them.
    fn beside_shown<'a>(&self, shown: &Shown<'a>) -> Shown<'a> {
        let beside = Shown {
            every: false,
            every_grid: false,
            ..*shown
        };
        let apart = self.lyrics_alone(&beside).is_some();
        Shown {
            lyrics: shown.lyrics.filter(|_| apart),
            ..beside
        }
    }

    /// Whether the lyrics are drawn on a column of their own for `shown`, rather than in the row
    /// above the notes: beside [the grid](Shown::every_grid) when it shows, as the columns
    /// played are; otherwise among the columns.
    fn lyrics_have_column(&self, shown: &Shown) -> bool {
        if shown.every && shown.every_grid && self.grid_groups().len() >= 2 {
            return self.beside_shown(shown).lyrics.is_some();
        }
        self.lyrics_alone(shown).is_some()
    }

    /// The room [the grid](Shown::every_grid) of `shown` has in a stage `width` wide: all of it
    /// with no part played and no column for the lyrics; else the every column's place, left of
    /// the columns played and of the lyrics', an even share with them but at least
    /// [`Screen::GRID_BESIDE`] of the width, since it holds a box per kind. The grid draws in
    /// [as much of that room as its boxes need](Screen::grid_width).
    fn grid_room(&self, shown: &Shown, width: f32) -> f32 {
        let beside = self.beside_shown(shown);
        if !shown.played.contains(&true) && beside.lyrics.is_none() {
            return width;
        }
        let columns = self.columns_kept(&beside).1.len().max(1);
        (width / (columns + 1) as f32)
            .max(width * Self::GRID_BESIDE)
            .floor()
    }

    /// The area [the grid](Shown::every_grid)'s boxes are laid out over, `width` wide in a stage
    /// `height` tall: under the lyrics row and over [the row of drum
    /// pads](Screen::grid_pads_row) where one shows.
    fn grid_area(&self, text: &Text, width: f32, height: f32) -> FRect {
        let top = self.top();
        let taken = match self.grid_pads_row(text, (width, height)) {
            Some((_, row)) => row.h + Self::GRID_GAP,
            None => 0.0,
        };
        FRect::new(0.0, top, width.max(1.0), (height - top - taken).max(1.0))
    }

    /// How [the grid](Shown::every_grid) of `shown` is laid out in a stage `size`: its boxes'
    /// groups, how many stand across a row, how wide a box is drawn, and how wide the grid itself
    /// is. `None` when the grid is not shown: it is off, or the song has a single kind of melodic
    /// instrument, which the every column shows as well.
    ///
    /// A box is no wider than its own keys need: the keys of a box are capped against their
    /// height ([`Screen::max_white`]), so a box given more width than that would only pad its
    /// keyboard with dark on either side. The grid keeps the width its boxes use and leaves the
    /// rest, which the columns played beside it take.
    fn grid_layout(
        &self,
        text: &Text,
        shown: &Shown,
        (width, height): (f32, f32),
    ) -> Option<GridLayout> {
        if !(shown.every && shown.every_grid) {
            return None;
        }
        let groups = self.grid_groups();
        if groups.len() < 2 {
            return None;
        }
        let room = self.grid_room(shown, width);
        // The shape is chosen in the room the grid has, so trimming the width never moves a box
        // to another row: it only takes the dark off the boxes' sides.
        let across = grid_across(
            groups.len(),
            self.grid_area(text, room, height),
            Self::GRID_GAP,
            Self::GRID_SHAPE,
        );
        let rows = groups.len().div_ceil(across);
        let box_h = grid_box_size(
            across,
            rows,
            self.grid_area(text, room, height),
            Self::GRID_GAP,
        )
        .1;
        let most = Self::max_white(Self::grid_keys_h(box_h));
        let box_w = groups
            .iter()
            .map(|(_, parts)| self.grid_box_width(parts, most))
            .fold(0.0, f32::max);
        let gaps = Self::GRID_GAP * (across - 1) as f32;
        let width = (box_w * across as f32 + gaps).min(room).max(1.0).ceil();
        Some(GridLayout {
            groups,
            across,
            box_w,
            width,
        })
    }

    /// How wide a box of [the grid](Shown::every_grid) holding `parts` is drawn, with a white key
    /// `most` pixels wide at the most: its keys over the whole song, and the frame around them.
    /// Auto-fit only ever narrows a box's keys, so the whole song's are the widest it gets.
    fn grid_box_width(&self, parts: &[bool], most: f32) -> f32 {
        let on: Vec<usize> = (0..parts.len()).filter(|&part| parts[part]).collect();
        let keys = self
            .keys_of(&on)
            .map_or(Self::EMPTY_COLUMN, |(lo, hi)| KeyRange::around(lo, hi));
        f32::from(keys.white_keys()) * most + 2.0 * ROW_COLUMN_FRAME_WIDTH
    }

    /// How wide [the grid](Shown::every_grid) of `shown` draws in a stage `size`: [the room it
    /// has](Screen::grid_room), trimmed to what its boxes need.
    fn grid_width(&self, text: &Text, shown: &Shown, size: (f32, f32)) -> f32 {
        self.grid_layout(text, shown, size)
            .map_or_else(|| self.grid_room(shown, size.0), |grid| grid.width)
    }

    /// The boxes of [the grid](Shown::every_grid) for `shown` in a stage `size`, under the lyrics
    /// row and over [the row of drum pads](Screen::grid_pads) where one shows, in [its
    /// width](Screen::grid_width); `None` when the grid is not shown.
    fn grid_cells(
        &self,
        text: &Text,
        shown: &Shown,
        (width, height): (f32, f32),
    ) -> Option<Vec<GridCell>> {
        let grid = self.grid_layout(text, shown, (width, height))?;
        let area = self.grid_area(text, grid.width, height);
        let rects = grid_rects_across(
            grid.groups.len(),
            grid.across,
            area,
            Self::GRID_GAP,
            grid.box_w,
        );
        Some(
            grid.groups
                .into_iter()
                .zip(rects)
                .map(|((kind, parts), rect)| GridCell { rect, kind, parts })
                .collect(),
        )
    }

    /// The row of drum pads [the grid](Shown::every_grid) shows instead of lanes of its own: the
    /// pads alone, across the foot of the grid `width` pixels wide, each lighting while its drum
    /// is being hit. `None` where the song has no drum note. The grid is there to find the part
    /// to play, and notes falling in lanes took a strip of it the whole height; lit pads say
    /// which drums the song has and when they play, in a band as tall as a label. The row is
    /// there whatever [`Shown::drums_always`] says, since it costs the boxes so little.
    ///
    /// A pad per drum sound, as a column of drums shows them, where each is
    /// [`Screen::GRID_PAD_W`] wide; otherwise the six lanes of the strip beside the keys.
    fn grid_pads(&self, width: f32) -> Option<DrumStrip> {
        if !self.has_drums {
            return None;
        }
        let sounds = view::DrumSound::ALL.len();
        let detailed = width / sounds as f32 >= Self::GRID_PAD_W;
        let slots = if detailed {
            sounds
        } else {
            DrumLane::ALL.len()
        };
        Some(DrumStrip {
            x: 0.0,
            lane_w: width / slots as f32,
            detailed,
        })
    }

    /// [The grid's row of drum pads](Screen::grid_pads) and where it is drawn in a grid `width`
    /// by `height` pixels: across the foot of the grid, under the boxes and under the lyrics row,
    /// as tall as its labels and pictures need.
    fn grid_pads_row(
        &self,
        text: &Text,
        (width, height): (f32, f32),
    ) -> Option<(DrumStrip, FRect)> {
        let strip = self.grid_pads(width)?;
        let top = self.top();
        let area = (height - top).max(1.0);
        let h = (text.small().line_height() + Self::GRID_PADS_ROOM).min(area);
        Some((strip, FRect::new(0.0, top + area - h, width, h)))
    }

    /// The drums lit at `now_us` for [the grid's pads](Screen::grid_pads): every drum note of the
    /// song sounding now lights its pad, whatever part it is in and whether or not it is played,
    /// so the row says what the whole kit is doing. A hit stays lit for
    /// [`DrumLanes::FLASH_US`] however short it is, as it does in the lanes; a silenced part's
    /// hits and a muted lane's light nothing.
    fn grid_lit(&self, shown: &Shown, strip: DrumStrip, now_us: u64) -> Lit {
        let mut lit = Lit::default();
        let from = now_us.saturating_sub(DrumLanes::FLASH_US);
        for (i, note) in shown.song.notes_between(from, now_us + 1) {
            if !note.drums {
                continue;
            }
            let part = usize::from(shown.parts.note_part.get(i).copied().unwrap_or(NO_PART));
            let lane = DrumLane::of_key(note.key);
            if shown.muted_lanes[lane as usize]
                || shown.solo_lanes.contains(&true) && !shown.solo_lanes[lane as usize]
                || silent((part < self.views.len()).then_some(part), *shown)
            {
                continue;
            }
            if note.start_us <= now_us
                && now_us < note.end_us.max(note.start_us + DrumLanes::FLASH_US)
            {
                let slot = strip.slot_of_key(note.key);
                lit.lanes[slot] = Some(crate::color::soften(lane.color(), shown.soft_colors));
            }
        }
        lit
    }

    /// The parts of each kind of instrument with melodic notes in the song, in
    /// [`Screen::GRID_ORDER`]: each kind's parts by part number. A kind with no part with melodic
    /// notes is left out, as a part's drum notes fall in [the strip](Screen::grid_strip) the boxes
    /// share rather than in a box.
    fn grid_groups(&self) -> Vec<(PartKind, Vec<bool>)> {
        let parts = self.views.len().min(self.part_kinds.len());
        let notes = |part: usize| self.part_keys.get(part).is_some_and(Option::is_some);
        Self::GRID_ORDER
            .iter()
            .filter_map(|&kind| {
                let on: Vec<bool> = (0..parts)
                    .map(|part| self.part_kinds[part] == kind && notes(part))
                    .collect();
                on.contains(&true).then_some((kind, on))
            })
            .collect()
    }

    /// `shown` as a box of [the grid](Shown::every_grid) shows it: its parts played on a single
    /// column, `zeros` each part's column, without the lyrics (drawn once over the boxes), the
    /// chord held or the guides of the other parts' drums.
    fn cell_shown<'a>(shown: &Shown<'a>, cell: &'a GridCell, zeros: &'a [u8]) -> Shown<'a> {
        Shown {
            played: &cell.parts,
            column: zeros,
            columns: 1,
            every: false,
            every_grid: false,
            grid_speed: false,
            row_columns: 0,
            lyrics: None,
            played_chord: None,
            drums_always: false,
            ..*shown
        }
    }

    /// Draws [the grid](Shown::every_grid) of `shown` into the left `grid_w` of `stage`: the lyrics
    /// row across the whole top, and under it each of `cells` as a stage of its own, one column
    /// with its own keys and its kind's name over it. Where each box drew its notes is kept in the
    /// stage's pixels.
    fn draw_grid(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        shown: Option<Shown>,
        now_us: u64,
        overlay: &Overlay,
        (cells, stage, grid_w, beside): (&[GridCell], FRect, f32, bool),
    ) -> Result<(), sdl3::Error> {
        canvas.set_viewport(Some(stage_rect(stage)));
        canvas.set_draw_color(rgb(Self::GRID_GAP_COLOR));
        // The room between the boxes, and the trench beside them; with no columns there, the rest
        // of the stage is the grid's own backdrop too.
        let gaps = if beside {
            (grid_w + Self::GRID_SPLIT).min(stage.w)
        } else {
            stage.w
        };
        canvas.fill_rect(FRect::new(0.0, 0.0, gaps, stage.h))?;
        // With columns of the player's own beside it, a rule down the gap divides the grid from
        // them, as one divides the every column, drawn thicker since it splits the stage in two.
        if beside && grid_w < stage.w {
            canvas.set_draw_color(DIVIDER_COLOR);
            let rule = grid_w + (Self::GRID_SPLIT - GRID_DIVIDER_W) / 2.0;
            canvas.fill_rect(FRect::new(rule, 0.0, GRID_DIVIDER_W, stage.h))?;
        }
        let Some(shown) = shown else {
            return Ok(());
        };
        if let (Some(view), Some(row)) = (shown.lyrics, self.lyrics_row(stage.w)) {
            canvas.set_draw_color(rgb(crate::ui::theme::STAGE));
            canvas.fill_rect(row)?;
            draw_lyrics(canvas, view, shown.song, now_us, row)?;
        }
        // The drums have no box and no lanes of their own here: a row of pads across the foot of
        // the grid lights as they are hit, so they take a band rather than a strip the whole
        // height of it.
        if let Some((strip, row)) = self.grid_pads_row(text, (grid_w, stage.h)) {
            let lit = self.grid_lit(&shown, strip, now_us);
            let pads = Pads {
                lit: &lit,
                held: shown.held_drums,
                muted: shown.muted_lanes,
                solo: shown.solo_lanes,
                soft: shown.soft_colors,
            };
            draw_grid_pads(canvas, text, overlay.words(), strip, row, pads)?;
        }
        let zeros = vec![0u8; shown.column.len().max(self.views.len())];
        let side = Self::note_side(text);
        // A box draws none of its parts' drum notes: every one of them falls in the strip.
        let was = self.drums_place.replace(DrumsPlace::Apart);
        for cell in cells {
            let rect = cell.rect;
            canvas.set_viewport(Some(stage_rect(FRect::new(
                stage.x + rect.x,
                stage.y + rect.y,
                rect.w,
                rect.h,
            ))));
            let icons: Vec<Icon> = overlay
                .parts
                .iter()
                .enumerate()
                .filter(|&(i, _)| cell.parts.get(i).copied().unwrap_or(false))
                .map(|(i, part)| (i, part.kind, part.icon_color))
                .collect();
            let label = ColumnLabel {
                chip: overlay.words().msg(grid_name_id(cell.kind)).to_string(),
                name: "",
                typing: false,
                color: Self::EVERY_COLOR,
                icons: &icons,
                side,
            };
            let before = self.note_spots.borrow().len();
            let icons_before = self.icon_spots.borrow().len();
            let cell_shown = Self::cell_shown(&shown, cell, &zeros);
            // A box's keys are shorter than a stage's, so more of the box is notes falling.
            self.keys_h_set.set(Some(Self::grid_keys_h(rect.h)));
            self.box_lookahead_us.set(self.box_lookahead(
                &shown,
                (stage.w, stage.h),
                rect,
                Self::grid_keys_h(rect.h),
            ));
            let drawn = self.draw_stage(
                canvas,
                text,
                Some(cell_shown),
                now_us,
                overlay,
                ((rect.w, rect.h), Inside::Box(&label)),
            );
            self.box_lookahead_us.set(None);
            self.keys_h_set.set(None);
            drawn?;
            for (spot, _) in &mut self.note_spots.borrow_mut()[before..] {
                spot.x += rect.x;
                spot.y += rect.y;
            }
            for (spot, _) in &mut self.icon_spots.borrow_mut()[icons_before..] {
                spot.x += rect.x;
                spot.y += rect.y;
            }
            let hit_y = rect.h - Self::grid_keys_h(rect.h);
            let parts = (0..cell.parts.len()).filter(|&p| cell.parts[p]).collect();
            self.box_spots
                .borrow_mut()
                .push((FRect::new(rect.x, rect.y, rect.w, hit_y), parts));
            // The box of the part under the parts list's cursor, framed where its notes fall;
            // the cursor on the Lyrics line frames no box, as no box holds the words.
            if !overlay.lyrics_cursor
                && overlay
                    .parts_cursor
                    .is_some_and(|part| cell.parts.get(part).copied().unwrap_or(false))
            {
                let falling = FRect::new(0.0, 0.0, rect.w, hit_y - 2.0);
                draw_inner_frame(canvas, falling, CURSOR_FRAME_COLOR, COLUMN_FRAME)?;
            }
        }
        self.drums_place.set(was);
        Ok(())
    }

    /// Draws what lies over everything in `stage`, after the frame: the list to pick from, and the
    /// keys sheet.
    pub fn draw_over(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        overlay: &Overlay,
        stage: FRect,
    ) -> Result<(), sdl3::Error> {
        canvas.set_viewport(Some(stage_rect(stage)));
        let size = (stage.w, stage.h);
        let mut drawn = Ok(());
        if let Some(list) = &overlay.choices {
            drawn = ChoiceLayout::new(text, self.falling_area(size), list, overlay.scale)
                .draw(canvas, text, list);
        }
        if let (Ok(()), Some(sheet)) = (&drawn, &overlay.help) {
            drawn = HelpLayout::new(text, self.help_area(size), sheet).draw(canvas, text, sheet);
        }
        canvas.set_viewport(None);
        drawn
    }

    /// Where the moment to play lies in a stage whose notes fall from `top` to `hit_y`, the top of
    /// its keys: [`Screen::HIT_LINE_US`] of fall above the keys with the hit line on, and the keys
    /// themselves otherwise.
    ///
    /// A box of the all-parts grid never takes the line, whatever the setting says: a box is
    /// small, so the gap would take a good part of the height it has for notes, and nobody plays
    /// from the grid, which is there to watch every part at once.
    fn line_y(&self, hit_line: bool, inside: Inside<'_>, (top, hit_y): (f32, f32)) -> f32 {
        if !hit_line || matches!(inside, Inside::Box(_)) {
            return hit_y;
        }
        // Above the line the notes fall at the speed they always do: the gap is added below.
        let gap = Self::HIT_LINE_US as f32 / (self.lookahead() + Self::HIT_LINE_US) as f32;
        hit_y - (hit_y - top) * gap
    }

    /// Draws one frame of `shown` at `now_us` into a stage `(width, height)`, from its top left,
    /// `inside` saying whether it is the whole stage, a box of the grid labeled with its kind, or
    /// [a row of columns](Shown::row_columns); neither of the last two keeps a lyrics row.
    fn draw_stage(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        shown: Option<Shown>,
        now_us: u64,
        overlay: &Overlay,
        ((width, height), inside): ((f32, f32), Inside),
    ) -> Result<(), sdl3::Error> {
        // A box of the grid, and a row of columns, has no lyrics row of its own: it is drawn once
        // over the boxes or the rows.
        let cell = match inside {
            Inside::Box(label) => Some(label),
            Inside::Stage | Inside::Row => None,
        };
        let top = if matches!(inside, Inside::Stage) {
            self.top()
        } else {
            0.0
        };
        // Only the columns with a part on them are drawn, numbered from 0 in their order; `numbers`
        // keeps each one's own number, from 0, for its label and color.
        let columns_set = shown.map_or(1, |s| s.columns);
        let kept = shown.map(|s| self.columns_kept(&s));
        let shown = shown
            .zip(kept.as_ref())
            .map(|(s, (column, numbers))| self.kept_shown(s, column, numbers));
        let numbers: Vec<u8> = kept.as_ref().map_or_else(|| vec![0], |(_, n)| n.clone());
        let keys_h = self.keys_height(height);
        let hit_y = height - keys_h;
        let line_y = self.line_y(shown.is_some_and(|s| s.hit_line), inside, (top, hit_y));

        canvas.set_draw_color(rgb(crate::ui::theme::STAGE));
        canvas.fill_rect(FRect::new(0.0, 0.0, width, height))?;

        // The notes and keys take the width left of the parts list.
        let room = width;
        let stage = match shown {
            Some(s) => self.stage(text, overlay.words(), s, (room, height), now_us),
            None => Stage::bare(self.range, room, keys_h),
        };
        let Stage {
            kinds,
            boards,
            strip: drums,
            fit,
        } = &stage;
        let drums = *drums;
        // The columns whose keys are drawn; a column of drums has lanes instead.
        let drawn: Vec<&Keyboard> = boards
            .iter()
            .zip(kinds)
            .filter(|(_, kind)| **kind == ColumnKind::Keys)
            .map(|(board, _)| board)
            .collect();
        // Which columns have no part falling on them, drawn dimmed: a column of drums has its own.
        let empty: Vec<bool> = match shown {
            Some(s) if boards.len() > 1 => self
                .column_parts(s.played, Place::of(&s))
                .iter()
                .zip(kinds)
                .map(|(parts, kind)| *kind == ColumnKind::Keys && parts.is_empty())
                .collect(),
            _ => vec![false; boards.len()],
        };
        // The area showing every part, whatever is played, is washed a shade lighter than the
        // stage, so it reads as its own area and not as one more column: the every column, and
        // every box of the grid, each of which shows the parts of one kind.
        let wash = (hit_y - 2.0 - top).max(0.0);
        if matches!(inside, Inside::Box(_)) {
            canvas.set_draw_color(rgb(EVERY_BACK));
            canvas.fill_rect(FRect::new(0.0, top, width, wash))?;
        } else if shown.is_some_and(|s| s.every)
            && let Some(board) = boards.first()
        {
            let (left, right) = board.edges();
            canvas.set_draw_color(rgb(EVERY_BACK));
            canvas.fill_rect(FRect::new(left, top, right - left, wash))?;
        }
        let mut lits = vec![Lit::default(); boards.len()];
        let held = shown.map_or(0, |s| s.held);
        let held_drums = shown.map_or(0, |s| s.held_drums);
        let muted_lanes = shown.map_or([false; DrumLane::ALL.len()], |s| s.muted_lanes);
        let solo_lanes = shown.map_or([false; DrumLane::ALL.len()], |s| s.solo_lanes);
        let soft_colors = shown.is_some_and(|s| s.soft_colors);

        if let Some(shown) = shown {
            // The lanes of the strip beside the keys, and of every column of drums.
            for (strip, _) in stage.strips() {
                draw_lane_guides(canvas, strip, top, hit_y)?;
            }
            if let Some(strip) = drums {
                draw_strip_divider(canvas, strip, top, height)?;
            }
            for pair in boards.windows(2) {
                draw_column_gap(canvas, &pair[0], &pair[1], top, height)?;
            }
            // A rule in the gap divides the every column from the player's own: its frame and its
            // backdrop say what it is, and the rule says where it ends.
            if shown.every
                && let [every, beside, ..] = &boards[..]
            {
                draw_every_divider(canvas, every, beside, top, height)?;
            }
            // Octave guides: a faint line at each C.
            canvas.set_draw_color(Color::RGB(34, 34, 44));
            for &board in &drawn {
                let range = board.range();
                for key in (range.first..=range.last).filter(|k| k % 12 == 0) {
                    if let Some(span) = board.span(key) {
                        canvas.draw_line(FPoint::new(span.x, top), FPoint::new(span.x, hit_y))?;
                    }
                }
            }
            let frame = Frame {
                keyboard: &boards[0],
                top,
                hit_y,
                line_y,
                now_us,
                lookahead_us: self.lookahead(),
                drums,
                muted_lanes,
                names: shown.note_names,
                repeated_names: shown.repeated_names,
                chord_labels: &[],
            };
            // Each column's drums fall in its own lanes when it is a column of drums, else in the
            // strip beside the keys.
            let plain: Vec<Frame> = boards
                .iter()
                .enumerate()
                .map(|(column, keyboard)| Frame {
                    keyboard,
                    drums: stage.drums(column),
                    ..frame
                })
                .collect();
            // The chords each column of keys shows, and where their names will go. The names are
            // drawn over the notes, so the notes have to know: one under a name keeps its box and
            // loses its letter.
            let until = now_us + self.lookahead();
            let mut marks = self.roll_chord_marks(shown, plain.len(), (now_us, until));
            for (marks, kind) in marks.iter_mut().zip(kinds) {
                if *kind != ColumnKind::Keys {
                    marks.clear();
                }
            }
            let labels: Vec<Vec<FRect>> = plain
                .iter()
                .zip(&marks)
                .map(|(frame, marks)| {
                    roll_chords::name_boxes(text, frame, marks, &shown.song.tempo_map)
                        .into_iter()
                        .map(|(plate, _)| plate)
                        .collect()
                })
                .collect();
            let frames: Vec<Frame> = plain
                .iter()
                .zip(&labels)
                .map(|(plain, chord_labels)| Frame {
                    chord_labels,
                    ..*plain
                })
                .collect();
            if shown.beat_lines {
                for (frame, kind) in frames.iter().zip(kinds) {
                    if *kind == ColumnKind::Keys {
                        roll_chords::draw_beats(canvas, frame, &shown.song.tempo_map)?;
                    }
                }
                // The drum lanes too, so a hit reads against the beat.
                for (strip, _) in stage.strips() {
                    let span = (strip.x, strip.x + strip.width());
                    roll_chords::draw_beats_across(canvas, &frame, &shown.song.tempo_map, span)?;
                }
            }
            // The chords' lines under the notes, their names over them.
            draw_roll_chords(canvas, (text, Layer::Lines), &frames, &marks, shown)?;
            self.draw_notes(canvas, &frames, shown, kinds, &mut lits)?;
            draw_roll_chords(canvas, (text, Layer::Names), &frames, &marks, shown)?;
            if let Some(fit) = fit {
                for ((frame, change), kind) in frames.iter().zip(&fit.coming).zip(kinds) {
                    if let (Some(change), ColumnKind::Keys) = (change, kind) {
                        draw_fit_change(canvas, frame, *change)?;
                    }
                }
            }
            draw_loop_marks(canvas, &frame, shown.loop_marks, room)?;
            if let (Some(view), Some(row)) = (shown.lyrics, self.lyrics_row(width)) {
                draw_lyrics(canvas, view, shown.song, now_us, row)?;
            }
        }

        // Both lines are drawn over the keys and the drum lanes alone, not across the room left
        // of them, between two columns or right of the last: a line in the dark would belong to
        // no column.
        let over_keys: Vec<(f32, f32)> = drawn
            .iter()
            .map(|board| board.edges())
            .chain(
                stage
                    .strips()
                    .map(|(strip, _)| (strip.x, strip.x + strip.width())),
            )
            .collect();
        // The hit line, over the notes crossing it, but letting their names show through.
        if line_y < hit_y {
            canvas.set_blend_mode(BlendMode::Blend);
            canvas.set_draw_color(Color::RGBA(220, 220, 230, 170));
            for &(left, right) in &over_keys {
                canvas.fill_rect(FRect::new(left, line_y - 1.0, right - left, 2.0))?;
            }
            canvas.set_blend_mode(BlendMode::None);
        }
        // The line notes reach.
        canvas.set_draw_color(Color::RGB(200, 200, 210));
        for &(left, right) in &over_keys {
            canvas.fill_rect(FRect::new(left, hit_y - 2.0, right - left, 2.0))?;
        }

        for ((board, lit), kind) in boards.iter().zip(&lits).zip(kinds) {
            if *kind == ColumnKind::Keys {
                self.draw_keyboard(canvas, board, hit_y, keys_h, lit, held)?;
            }
        }
        // A column the lyrics have to themselves: their two rows, from its top to the foot of the
        // stage, where its keys would be.
        if let Some(s) = shown
            && let Some(view) = s.lyrics
        {
            for (board, kind) in boards.iter().zip(kinds) {
                if *kind == ColumnKind::Lyrics {
                    let (left, right) = board.edges();
                    let rect = FRect::new(left, top, right - left, height - top);
                    lyrics::draw_lyrics_column(canvas, view, s.song, now_us, rect)?;
                }
            }
        }
        // What the player is holding, over the left end of the keys: once, whatever the columns,
        // since one pair of hands plays one instrument.
        if let (Some(name), Some(board)) = (shown.and_then(|s| s.played_chord), drawn.first()) {
            played::draw(canvas, text, name, board.edges(), hit_y)?;
        }
        // A box of the grid is labeled with its kind, and is not named by a click.
        if let Some(label) = cell {
            if let Some(board) = boards.first() {
                let (_, icons) =
                    draw_column_number(canvas, text, board, label, false, (top, height))?;
                self.icon_spots.borrow_mut().extend(icons);
            }
        } else {
            self.draw_column_labels(
                canvas,
                text,
                shown,
                overlay,
                (boards, kinds, &empty, &numbers, columns_set),
                (top, height, hit_y),
            )?;
        }
        // On a row of columns, and in a box of the grid, each column is framed around everything
        // it holds, its keys included: the rows and the boxes break the one line of keys that told
        // the columns apart across the whole screen, and a column of one row meets a different one
        // on the row under it.
        if matches!(inside, Inside::Row | Inside::Box(_)) {
            for board in boards {
                draw_column_frame(
                    canvas,
                    board,
                    (top, height - 1.0),
                    (ROW_COLUMN_FRAME, ROW_COLUMN_FRAME_WIDTH),
                )?;
            }
        }
        // A column whose keys the window squeezes too narrow to read says so, rather than a column
        // being refused: the player widens the window or takes a column away.
        for &board in drawn.iter().filter(|b| too_narrow(b)) {
            draw_too_narrow(canvas, text, overlay.words(), board, top)?;
        }
        // Each set of lanes lights its pads from the hits of the columns whose drums fall in it.
        for (strip, columns) in stage.strips() {
            let mut lit = Lit::default();
            for column in columns {
                for (lane, hit) in lit.lanes.iter_mut().zip(lits[column].lanes) {
                    *lane = lane.or(hit);
                }
            }
            let pads = Pads {
                lit: &lit,
                held: held_drums,
                muted: muted_lanes,
                solo: solo_lanes,
                soft: soft_colors,
            };
            draw_pads(canvas, text, overlay.words(), strip, hit_y, keys_h, pads)?;
        }
        Ok(())
    }

    /// Draws each column's label over `boards` (of `kinds`, those `empty` shaded), the every
    /// column's first when it shows, then the parts' own columns, `numbers` each one's own number
    /// out of `columns_set`; and frames the column of the part under the parts list's cursor.
    /// Keeps where each own column's label is, for a click to name it.
    fn draw_column_labels(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        shown: Option<Shown>,
        overlay: &Overlay,
        (boards, kinds, empty, numbers, columns_set): (
            &[Keyboard],
            &[ColumnKind],
            &[bool],
            &[u8],
            u8,
        ),
        (top, height, hit_y): (f32, f32, f32),
    ) -> Result<(), sdl3::Error> {
        // Every column is labeled, even alone: its number and its parts' pictures say what it
        // holds, and its label is where a click names it.
        let every = shown.is_some_and(|s| s.every);
        // Kept, not cleared: a row of columns adds to the rows drawn before it. Every frame
        // clears them in `Screen::draw`.
        let mut labels = self.column_labels.borrow_mut();
        let icons = self.column_icons(&overlay.parts, usize::from(columns_set));
        let every_icons = self.every_icons(&overlay.parts);
        let every_name = overlay.words().msg("screen-every-column");
        let side = Self::note_side(text);
        // A column the lyrics have to themselves shows their picture, which picks no part.
        let lyrics_icon = [(LYRICS_ICON, PartKind::Lyrics, LYRICS_INK)];
        // The every column first, numbered 0 and never named; then the parts' own columns.
        let numbers = every
            .then_some(None)
            .into_iter()
            .chain(numbers.iter().map(|&n| Some(n)));
        for (((board, empty), number), kind) in boards.iter().zip(empty).zip(numbers).zip(kinds) {
            // The every column beside the others is framed in its own color down to the line its
            // notes reach, so it is told from them at a glance: the keys stay unframed.
            if number.is_none() && boards.len() > 1 {
                let frame = (rgb(Self::EVERY_COLOR), EVERY_FRAME);
                draw_column_frame(canvas, board, (top, hit_y - 2.0), frame)?;
            }
            let label = match number {
                None => ColumnLabel {
                    chip: "0".to_owned(),
                    name: &every_name,
                    typing: false,
                    color: Self::EVERY_COLOR,
                    icons: &every_icons,
                    side,
                },
                Some(number) => ColumnLabel {
                    chip: (u32::from(number) + 1).to_string(),
                    name: overlay
                        .column_names
                        .get(usize::from(number))
                        .map_or("", String::as_str),
                    typing: overlay.column_naming == Some(number),
                    color: Self::COLUMN_COLORS[usize::from(number) % Self::COLUMN_COLORS.len()],
                    icons: if *kind == ColumnKind::Lyrics {
                        &lyrics_icon
                    } else {
                        icons
                            .get(usize::from(number))
                            .map_or(&[][..], Vec::as_slice)
                    },
                    side,
                },
            };
            // Where the column's notes fall, down to the line they reach: a click anywhere in it
            // picks the next of its parts, as a click in a box of the grid does.
            if *kind != ColumnKind::Lyrics {
                let (left, right) = board.edges();
                let parts = label.icons.iter().map(|&(part, _, _)| part).collect();
                self.column_spots.borrow_mut().push((
                    FRect::new(left, top, right - left, (hit_y - 2.0 - top).max(0.0)),
                    parts,
                ));
            }
            let (spot, icons) =
                draw_column_number(canvas, text, board, &label, *empty, (top, height))?;
            self.icon_spots
                .borrow_mut()
                .extend(icons.into_iter().filter(|&(_, part)| part != LYRICS_ICON));
            if let Some(number) = number {
                labels.push((spot, number));
            }
        }
        drop(labels);
        // The column of the part under the parts list's cursor, framed where its notes fall, down
        // to the line they reach: the keys stay unframed. With the cursor on the Lyrics line, the
        // column the lyrics have to themselves is framed instead.
        let cursor_column = shown.and_then(|s| {
            let column = if overlay.lyrics_cursor {
                self.lyrics_alone(&s)?
            } else {
                self.cursor_column(
                    overlay.parts_cursor,
                    s.played,
                    s.column,
                    &kinds[usize::from(every)..],
                )?
            };
            Some(column + usize::from(every))
        });
        if let Some(board) = cursor_column.and_then(|r| boards.get(r)) {
            let frame = (CURSOR_FRAME_COLOR, COLUMN_FRAME);
            draw_column_frame(canvas, board, (top, hit_y - 2.0), frame)?;
        }
        Ok(())
    }

    /// The drum lane whose pad is at `(x, y)` in a frame `size` with `overlay` over it at `now_us`,
    /// when `shown` has drum lanes there: the strip beside the keys, or a column of drums.
    pub fn pad_hit(
        &self,
        text: &Text,
        size: (f32, f32),
        overlay: &Overlay,
        shown: Shown,
        now_us: u64,
        (x, y): (f32, f32),
    ) -> Option<DrumLane> {
        if let Some(cells) = self.grid_cells(text, &shown, size) {
            let grid_w = self.grid_width(text, &shown, size);
            let beside = self.grid_room(&shown, size.0) < size.0;
            if beside && grid_w < size.0 && x >= grid_w {
                let x0 = grid_w + Self::GRID_SPLIT;
                let rest = ((size.0 - x0).max(1.0), size.1);
                let beside = self.beside_shown(&shown);
                return self.pad_hit(text, rest, overlay, beside, now_us, (x - x0, y));
            }
            // The drums are a row of pads across the foot of the grid.
            if let Some((strip, row)) = self.grid_pads_row(text, (grid_w, size.1))
                && y >= row.y
                && y < row.y + row.h
            {
                let slot = (x / strip.lane_w) as usize;
                return (slot < strip.slots()).then(|| strip.slot_lane(slot));
            }
            let cell = cells.iter().find(|c| {
                x >= c.rect.x && x < c.rect.x + c.rect.w && y >= c.rect.y && y < c.rect.y + c.rect.h
            })?;
            let zeros = vec![0u8; shown.column.len().max(self.views.len())];
            let cell_shown = Self::cell_shown(&shown, cell, &zeros);
            let at = (x - cell.rect.x, y - cell.rect.y);
            let cell_size = (cell.rect.w, cell.rect.h);
            self.keys_h_set.set(Some(Self::grid_keys_h(cell.rect.h)));
            self.box_lookahead_us.set(self.box_lookahead(
                &shown,
                size,
                cell.rect,
                Self::grid_keys_h(cell.rect.h),
            ));
            // A box draws no drum lanes of its own, so it holds no pad to hit.
            let was = self.drums_place.replace(DrumsPlace::Apart);
            let hit = self.pad_hit(text, cell_size, overlay, cell_shown, now_us, at);
            self.drums_place.set(was);
            self.box_lookahead_us.set(None);
            self.keys_h_set.set(None);
            return hit;
        }
        // Rows of columns: the lanes are the strip they share, down the left of them all; any
        // other pad is in the row the point falls on, in that row's own pixels.
        if let Some(rows) = self.column_rows(&shown) {
            let strip_w = self
                .rows_strip(text, overlay.words(), shown, size.0)
                .unwrap_or(0.0);
            if strip_w > 0.0 && x < strip_w {
                let top = self.top();
                let height = (size.1 - top).max(1.0);
                let rows_w = (size.0 - strip_w - Self::STRIP_GAP).max(1.0);
                let row_h = self
                    .row_rects(rows.len(), (rows_w, size.1))
                    .first()
                    .map_or(height, |row| row.h);
                let hit_y = height - Self::keys_h(row_h);
                if y - top < hit_y || y >= size.1 {
                    return None;
                }
                let lanes = DrumLane::ALL.len();
                let strip = DrumStrip {
                    x: 0.0,
                    lane_w: strip_w / lanes as f32,
                    detailed: false,
                };
                let slot = (x / strip.lane_w) as usize;
                return (slot < lanes).then(|| strip.slot_lane(slot));
            }
            let rows_x = if strip_w > 0.0 {
                strip_w + Self::STRIP_GAP
            } else {
                0.0
            };
            let rows_w = (size.0 - rows_x).max(1.0);
            let rects = self.row_rects(rows.len(), (rows_w, size.1));
            let (row, rect) = rows
                .iter()
                .zip(&rects)
                .find(|(_, rect)| y >= rect.y && y < rect.y + rect.h)?;
            let (played, column) = Self::row_parts(&shown, row);
            let row_shown = self.row_shown(&shown, row, (&played, &column));
            self.box_lookahead_us.set(self.box_lookahead(
                &shown,
                (rows_w, size.1),
                *rect,
                Self::keys_h(rect.h),
            ));
            let was = self.drums_place.replace(DrumsPlace::Apart);
            let hit = self.pad_hit(
                text,
                (rect.w, rect.h),
                overlay,
                row_shown,
                now_us,
                (x - rows_x, y - rect.y),
            );
            self.drums_place.set(was);
            self.box_lookahead_us.set(None);
            return hit;
        }
        let hit_y = size.1 - Self::keys_h(size.1);
        if y < hit_y || y >= size.1 {
            return None;
        }
        let (column, numbers) = self.columns_kept(&shown);
        let shown = Shown {
            column: &column,
            columns: numbers.len() as u8,
            ..shown
        };
        let stage = self.stage(text, overlay.words(), shown, size, now_us);
        let (strip, _) = stage
            .strips()
            .find(|(strip, _)| x >= strip.x && x < strip.x + strip.width())?;
        let slot = ((x - strip.x) / strip.lane_w) as usize;
        (slot < strip.slots()).then(|| strip.slot_lane(slot))
    }

    /// Lays out the stage of `shown`, its columns already [kept](Screen::columns_kept), `size`
    /// pixels, at `now_us`: what each column shows and where, and the drum strip beside the keys.
    fn stage(
        &self,
        text: &Text,
        words: &Catalog,
        shown: Shown,
        (room, height): (f32, f32),
        now_us: u64,
    ) -> Stage {
        let keys_h = self.keys_height(height);
        let kinds = self.column_kinds(&shown);
        let strip = self.drum_strip(text, words, shown, &kinds, room);
        let keys_x = Self::keys_x(strip);
        let fit = (shown.auto_fit && kinds.contains(&ColumnKind::Keys))
            .then(|| self.fitted_at(&shown, now_us));
        let lay_out = |ranges: &[KeyRange]| {
            lay_out_columns(
                ranges,
                &kinds,
                keys_x,
                room - keys_x,
                Self::max_white(keys_h),
            )
        };
        let boards: Vec<Keyboard> = match &fit {
            // Each column glides between its sections' keys; laid out at either end, as a column's
            // place depends on the keys of the columns left of it.
            Some(fit) => {
                let from: Vec<KeyRange> = fit.columns.iter().map(|g| g.from).collect();
                let to: Vec<KeyRange> = fit.columns.iter().map(|g| g.to).collect();
                lay_out(&from)
                    .iter()
                    .zip(&lay_out(&to))
                    .zip(&fit.columns)
                    .map(|((a, b), glide)| Keyboard::blend(a, b, glide.progress))
                    .collect()
            }
            None => lay_out(&self.column_ranges(shown.played, Place::of(&shown))),
        };
        Stage {
            kinds,
            boards,
            strip,
            fit,
        }
    }

    /// What each column of `shown` shows, its columns already [kept](Screen::columns_kept), the
    /// every column first when it shows: [drums](ColumnKind::Drums) when the only parts falling on
    /// it are drum parts, [keys](ColumnKind::Keys) otherwise, an empty column's included.
    fn column_kinds(&self, shown: &Shown) -> Vec<ColumnKind> {
        // The drums' own strip draws its lanes as the strip beside the keys, not as a column of
        // drums, which would be a lane per drum sound rather than the six the strip shows.
        if self.drums_place.get() == DrumsPlace::Only {
            return vec![ColumnKind::Keys; Place::of(shown).total()];
        }
        let place = Place::of(shown);
        let parts = self.views.len().min(self.drum_parts.len());
        let lyrics = self
            .lyrics_alone(shown)
            .map(|own| own + usize::from(place.every));
        (0..place.total())
            .map(|column| {
                if Some(column) == lyrics {
                    return ColumnKind::Lyrics;
                }
                let falls = |part: usize| {
                    if place.every && column == 0 {
                        return true;
                    }
                    place.column(part) == column && shown.played.get(part).copied().unwrap_or(false)
                };
                let on = (0..parts).filter(|&part| falls(part));
                let (mut melody, mut drums) = (false, false);
                for part in on {
                    melody |= self.part_keys[part].is_some();
                    drums |= self.drum_parts[part];
                }
                if drums && !melody {
                    ColumnKind::Drums
                } else {
                    ColumnKind::Keys
                }
            })
            .collect()
    }

    /// The drum strip beside the keys, for the drums that fall on a [column of
    /// keys](ColumnKind::Keys): those of [the every column](Shown::every), of a part played on a
    /// column with a melody, or with [`Shown::drums_always`] the guides of the drum parts not
    /// played. None when no column shows keys, as a column of drums has lanes of its own, and none
    /// while no part falls at all. Its lanes are as wide as the widest label in `text`'s small size
    /// needs while a drum part falls in it, and [`Screen::NARROW_LANE`] of that otherwise; narrower
    /// still when the keys shown, on one column or two, would otherwise get less than
    /// [`Screen::COMFORT_WHITE`] a white key, or with note names shown [`view::WHITE_FOR_NAMES`];
    /// the pads' pictures shrink to fit, and their labels too, or turn sideways where shrinking
    /// would cramp them. With [`Shown::narrow_lanes`] a lane is [`Screen::narrowest_lane`]
    /// whatever room there is. `width` is the whole stage's, `kinds` its columns'.
    fn drum_strip(
        &self,
        text: &Text,
        words: &Catalog,
        shown: Shown,
        kinds: &[ColumnKind],
        width: f32,
    ) -> Option<DrumStrip> {
        let drums_place = self.drums_place.get();
        if drums_place == DrumsPlace::Apart {
            return None;
        }
        let falling = self.falling(&shown);
        let keys = kinds.iter().filter(|k| **k == ColumnKind::Keys).count();
        // The strip of its own has no keys to stand beside: it is the whole width it is given.
        if !falling.iter().any(|p| *p) || (keys == 0 && drums_place != DrumsPlace::Only) {
            return None;
        }
        let place = Place::of(&shown);
        let played = |part: usize| shown.played.get(part).copied().unwrap_or(false);
        // The strip of its own holds every drum note, whichever column its part falls on.
        let on_keys = |part: usize| {
            drums_place == DrumsPlace::Only
                || kinds.get(place.column(part)) == Some(&ColumnKind::Keys)
        };
        let drum_parts = || (0..self.drum_parts.len()).filter(|&part| self.drum_parts[part]);
        let every = shown.every && kinds.first() == Some(&ColumnKind::Keys) && self.has_drums;
        let beside_melody = drum_parts().any(|part| played(part) && on_keys(part));
        // Guides: a drum part not played, or drums in no part.
        let guides = shown.drums_always
            && self.has_drums
            && (drum_parts().any(|part| !played(part)) || drum_parts().next().is_none());
        let falls = every || beside_melody;
        if !falls && !guides {
            return None;
        }
        // The columns of drums take their share of the width first.
        let width = if drums_place == DrumsPlace::Only {
            width
        } else {
            width * keys as f32 / kinds.len() as f32
        };
        let small = text.small();
        let label_w = DrumLane::ALL
            .iter()
            .map(|lane| small.width(&words.msg(lane.name_id())))
            .fold(0.0, f32::max);
        let lanes = DrumLane::ALL.len() as f32;
        // The keys shown, on every column, want a comfortable white key each; the lanes give up
        // their width to them, down to a narrow lane.
        let (whites, gaps) = self.keys_shown(shown, kinds);
        let keys_need = whites * Self::comfort(shown) + gaps + Self::STRIP_GAP;
        let narrowest = Self::narrowest_lane(small.line_height());
        let room = ((width - keys_need) / lanes).max(narrowest);
        // Lanes as wide as their names only while a drum part is played: beside a melody played,
        // they are narrower, their names shrunk or turned sideways. Narrow lanes asked for, they
        // stay at their narrowest whatever room there is.
        let named = (label_w + 12.0).max(36.0);
        let wanted = if shown.narrow_lanes {
            narrowest
        } else if falls {
            named
        } else {
            (named * Self::NARROW_LANE).max(narrowest)
        };
        let lane_w = if drums_place == DrumsPlace::Only {
            width / lanes
        } else {
            wanted.min(width * Self::DRUM_SHARE / lanes).min(room)
        };
        Some(DrumStrip {
            x: 0.0,
            lane_w,
            detailed: false,
        })
    }

    /// The narrowest a drum lane gets, in pixels, with `line_height` the small size's line: a
    /// name turned sideways down the lane, drawn whole, with [`Self::LANE_NAME_ROOM`] either side
    /// of its line. It follows the font, which is opened against the display's scale, so a narrow
    /// lane on a dense screen is as wide against its name as on a plain one, rather than half of
    /// it; never below [`Self::MIN_LANE`], which holds the lanes open under a tiny font.
    fn narrowest_lane(line_height: f32) -> f32 {
        (line_height + Self::LANE_NAME_ROOM).max(Self::MIN_LANE)
    }

    /// The strip of drum lanes [the rows of columns](Shown::row_columns) share, drawn down the
    /// left of them all rather than once in every row: how wide its lanes make it, in pixels, or
    /// `None` where no drum note falls and the rows take the whole width. Its lanes are as wide
    /// as their names need, [`Screen::DRUM_SHARE`] of the width at the most, or
    /// [`Screen::narrowest_lane`] with [`Shown::narrow_lanes`]; the keys do not squeeze them, as
    /// the rows keep the room left of the strip whatever it takes.
    fn rows_strip(&self, text: &Text, words: &Catalog, shown: Shown, width: f32) -> Option<f32> {
        let lanes = DrumLane::ALL.len() as f32;
        let small = text.small();
        let label_w = DrumLane::ALL
            .iter()
            .map(|lane| small.width(&words.msg(lane.name_id())))
            .fold(0.0, f32::max);
        let narrowest = Self::narrowest_lane(small.line_height());
        let wanted = if shown.narrow_lanes {
            narrowest
        } else {
            (label_w + 12.0).max(36.0)
        };
        let lane_w = wanted.min(width * Self::DRUM_SHARE / lanes).max(narrowest);
        let strip_w = lane_w * lanes;
        // Whether a drum note falls at all is the strip's own question, asked as its own stage.
        let was = self.drums_place.replace(DrumsPlace::Only);
        let falls = self
            .drum_strip(text, words, shown, &[ColumnKind::Keys], strip_w)
            .is_some();
        self.drums_place.set(was);
        falls.then_some(strip_w)
    }

    /// Where the columns start with `drums` the strip beside the keys: right of the strip and of
    /// the [`Screen::STRIP_GAP`] trench the divider is drawn in, so the divider covers no key and
    /// no pad. With no strip, at the left edge.
    fn keys_x(drums: Option<DrumStrip>) -> f32 {
        drums.map_or(0.0, |strip| strip.width() + Self::STRIP_GAP)
    }

    /// The parts that fall somewhere for `shown`: every part while [the every
    /// column](Shown::every) shows, otherwise those played.
    fn falling<'a>(&'a self, shown: &Shown<'a>) -> &'a [bool] {
        if shown.every { &self.all } else { shown.played }
    }

    /// Whether a melodic note falls on any column for `shown`: a part with melodic notes falls.
    /// Without one the drums are alone on the screen.
    fn draws_melody(&self, shown: Shown) -> bool {
        let falling = self.falling(&shown);
        (0..self.part_keys.len()).any(|part| {
            self.part_keys[part].is_some() && falling.get(part).copied().unwrap_or(false)
        })
    }

    /// The columns of `shown` drawn: those with a melodic part on them, played or not, those where
    /// only drums fall, and the first when there is none; none at all while [the every
    /// column](Shown::every) shows and no part is played, so it has the whole width to itself.
    /// With no melodic note falling anywhere, only the columns of drums are drawn, sharing the
    /// width. As each part's column among them, from 0 in their order, by part number; and each
    /// one's own column, from 0. A column with no part is left out of the screen rather than drawn
    /// empty, though it is still counted as a column.
    fn columns_kept(&self, shown: &Shown) -> (Vec<u8>, Vec<u8>) {
        // With the every column alone falling, it takes the whole width: the parts' own columns
        // would all be empty, but for one the lyrics have to themselves, which is kept beside it.
        if shown.every && !shown.played.iter().any(|played| *played) {
            let numbers = self
                .lyrics_alone(shown)
                .map(|own| vec![own as u8])
                .unwrap_or_default();
            return (vec![0; shown.column.len()], numbers);
        }
        let place = Place::of(shown);
        let mut used = vec![false; place.count];
        let (mut melody, mut drums) = (vec![false; place.count], vec![false; place.count]);
        for part in 0..self.views.len() {
            let own = place.own(part);
            let melodic = self.part_keys[part].is_some();
            used[own] |= melodic;
            if shown.played.get(part).copied().unwrap_or(false) {
                melody[own] |= melodic;
                drums[own] |= self.drum_parts.get(part).copied().unwrap_or(false);
            }
        }
        let drums_alone: Vec<bool> = drums.iter().zip(&melody).map(|(d, m)| *d && !m).collect();
        if drums_alone.contains(&true) {
            if self.draws_melody(*shown) {
                for (used, alone) in used.iter_mut().zip(&drums_alone) {
                    *used |= alone;
                }
            } else {
                used = drums_alone;
            }
        }
        // A column the lyrics have to themselves is drawn, as one with a part on it.
        if let Some(own) = self.lyrics_alone(shown) {
            used[own] = true;
        }
        if !used.contains(&true) {
            used[0] = true;
        }
        let numbers: Vec<u8> = (0..place.count)
            .filter(|&r| used[r])
            .map(|r| r as u8)
            .collect();
        let column = (0..shown.column.len())
            .map(|part| {
                // Past every kept column, or on a dropped one: then the part has no melodic notes,
                // so any column does; the first kept one at or before it.
                let own = place.own(part) as u8;
                numbers.iter().rposition(|&n| n <= own).unwrap_or(0) as u8
            })
            .collect();
        (column, numbers)
    }

    /// `shown` with only its columns [kept](Screen::columns_kept): `column`, each part's among
    /// them, and `numbers`, each one's own number; the lyrics' column too, when they have one to
    /// themselves.
    fn kept_shown<'a>(&self, shown: Shown<'a>, column: &'a [u8], numbers: &[u8]) -> Shown<'a> {
        let lyrics_column = self.lyrics_alone(&shown).and_then(|own| {
            numbers
                .iter()
                .position(|&n| usize::from(n) == own)
                .map(|at| at as u8)
        });
        Shown {
            column,
            columns: numbers.len() as u8,
            lyrics_column,
            ..shown
        }
    }

    /// The column drawn, among the parts' own columns of `kinds`, that the part under the parts
    /// list's `cursor` falls on, with `column` each part's column among those drawn: framed, so the
    /// player sees which column is the part's. None with one column drawn, which needs no telling,
    /// none for a part not `played`, whose notes do not light its column, and none for drums
    /// beside a melody, which fall in the strip beside the keys rather than on their column.
    fn cursor_column(
        &self,
        cursor: Option<usize>,
        played: &[bool],
        column: &[u8],
        kinds: &[ColumnKind],
    ) -> Option<usize> {
        let part = cursor?;
        let at = usize::from(column.get(part).copied().unwrap_or(0));
        let melodic = self.part_keys.get(part).is_some_and(Option::is_some);
        let drums = self.drum_parts.get(part).copied().unwrap_or(false)
            && kinds.get(at) == Some(&ColumnKind::Drums);
        (kinds.len() > 1 && (melodic || drums) && played.get(part).copied().unwrap_or(false))
            .then_some(at)
            .filter(|&r| r < kinds.len())
    }

    /// Whether `part`'s notes fall somewhere other than the column its chip says, so the Parts
    /// panel strikes the chip: a part with drum notes alone falls in the drum strip beside the
    /// keys while a melodic part is played on its column, and has the column to itself only
    /// while none is. A part not played lights no column and is never struck.
    #[must_use]
    pub fn off_column(&self, parts: &[PartLine], part: usize) -> bool {
        let melodic = |i: usize| self.part_keys.get(i).is_some_and(Option::is_some);
        let drums = |i: usize| self.drum_parts.get(i).copied().unwrap_or(false);
        let Some(line) = parts.get(part) else {
            return false;
        };
        if !line.played || melodic(part) || !drums(part) {
            return false;
        }
        parts
            .iter()
            .enumerate()
            .any(|(i, other)| other.played && melodic(i) && other.column == line.column)
    }

    /// Whether the lyrics put on `column` do not have it to themselves, so they are drawn in the
    /// row above the notes instead and the Lyrics line's chip is struck: a part played falls
    /// there. See [`Screen::lyrics_alone`], which decides it while drawing.
    #[must_use]
    pub fn lyrics_off_column(parts: &[PartLine], column: u8) -> bool {
        parts
            .iter()
            .any(|part| part.played && part.column == column)
    }

    /// The kind pictures over [the every column](Shown::every): every melodic part of `parts`, in
    /// the list's order, each in its own part color, whatever colors the notes.
    fn every_icons(&self, parts: &[PartLine]) -> Vec<Icon> {
        parts
            .iter()
            .enumerate()
            .filter(|&(i, _)| self.part_keys.get(i).is_some_and(Option::is_some))
            .map(|(i, part)| (i, part.kind, part.color.unwrap_or((200, 200, 212))))
            .collect()
    }

    /// The kind pictures over each of `columns` columns, beside its number: every melodic part
    /// of `parts` played on it, in the list's order, each in its own part color, whatever colors
    /// the notes. A drum part falls in the drum strip, on no column, unless no melodic part is played on
    /// its column, which is then a column of drums and shows it; a part on a column past the last
    /// is on the last, where its notes fall.
    fn column_icons(&self, parts: &[PartLine], columns: usize) -> Vec<Vec<Icon>> {
        let mut icons = vec![Vec::new(); columns];
        let Some(last) = columns.checked_sub(1) else {
            return icons;
        };
        let melodic = |i: usize| self.part_keys.get(i).is_some_and(Option::is_some);
        let drums = |i: usize| self.drum_parts.get(i).copied().unwrap_or(false);
        let at = |part: &PartLine| usize::from(part.column).min(last);
        let ink = |part: &PartLine| part.icon_color;
        for (i, part) in parts
            .iter()
            .enumerate()
            .filter(|&(i, part)| melodic(i) && part.played)
        {
            icons[at(part)].push((i, part.kind, ink(part)));
        }
        // The columns of drums, where no melodic part is played.
        let melody: Vec<bool> = icons.iter().map(|icons| !icons.is_empty()).collect();
        for (i, part) in parts
            .iter()
            .enumerate()
            .filter(|&(i, part)| drums(i) && part.played && !melody[at(part)])
        {
            icons[at(part)].push((i, part.kind, ink(part)));
        }
        icons
    }

    /// The parts whose keys each column covers with `played` the parts played and `place` their
    /// columns, as slots of `part_keys`, one list per column: on each, its melodic parts played.
    /// A column with no melodic part played on it has none, and so has every column while no part
    /// is played. [The every column](Shown::every), first when there is one, has every part's.
    fn column_parts(&self, played: &[bool], place: Place) -> Vec<Vec<usize>> {
        let on = |part: usize| played.get(part).copied().unwrap_or(false);
        let melodic = |part: &usize| self.part_keys[*part].is_some();
        let slots = 0..self.part_keys.len();
        let parts = self.views.len();
        (0..place.total())
            .map(|column| {
                if place.every && column == 0 {
                    // The every column: every part's melodic notes, but the notes in no part.
                    return slots
                        .clone()
                        .filter(melodic)
                        .filter(|&p| p < parts)
                        .collect();
                }
                slots
                    .clone()
                    .filter(melodic)
                    .filter(|&part| place.column(part) == column && on(part))
                    .collect()
            })
            .collect()
    }

    /// The most white keys every column shows together for `shown` at any moment of the song,
    /// over the whole song or, with auto-fit, section by section; and the room the gaps between
    /// the columns take, in pixels. A column of `kinds` other than keys has none.
    fn keys_shown(&self, shown: Shown, kinds: &[ColumnKind]) -> (f32, f32) {
        let keys = |column: usize| kinds.get(column).is_none_or(|k| *k == ColumnKind::Keys);
        let ranges: Vec<KeyRange> = self
            .column_ranges(shown.played, Place::of(&shown))
            .into_iter()
            .enumerate()
            .filter(|&(column, _)| keys(column))
            .map(|(_, range)| range)
            .collect();
        let whites: u16 = if shown.auto_fit {
            self.with_fitted(&shown, |columns| {
                if kinds.iter().all(|k| *k == ColumnKind::Keys) {
                    return widest_together(columns);
                }
                let kept: Vec<Sections> = columns
                    .iter()
                    .enumerate()
                    .filter(|&(column, _)| keys(column))
                    .map(|(_, sections)| sections.clone())
                    .collect();
                widest_together(&kept)
            })
        } else {
            ranges.iter().map(KeyRange::white_keys).sum()
        };
        let gaps = ranges.len().saturating_sub(1) as f32 * Self::COLUMN_GAP;
        (f32::from(whites), gaps)
    }

    /// The white key's width the keys want for `shown`: wider with note names, so a sharp's
    /// name fits on one line.
    fn comfort(shown: Shown) -> f32 {
        if shown.note_names {
            view::WHITE_FOR_NAMES
        } else {
            Self::COMFORT_WHITE
        }
    }

    /// The lowest and highest key of `parts`, slots of `part_keys`.
    fn keys_of(&self, parts: &[usize]) -> Option<(u8, u8)> {
        parts
            .iter()
            .filter_map(|&part| self.part_keys[part])
            .reduce(|(lo, hi), (l, h)| (lo.min(l), hi.max(h)))
    }

    /// The keys of each column over the whole song, each covering the keys of its
    /// [parts](Screen::column_parts): with one column, in whole octaves of at least three (the
    /// screen's range with no melodic note); with more, each C to C over only its own keys, and
    /// [`Screen::EMPTY_COLUMN`] for a column with no melodic part.
    fn column_ranges(&self, played: &[bool], place: Place) -> Vec<KeyRange> {
        let parts = self.column_parts(played, place);
        if parts.len() <= 1 {
            let keys = parts.first().and_then(|parts| self.keys_of(parts));
            return vec![keys.map_or(self.range, |(lo, hi)| KeyRange::around(lo, hi))];
        }
        parts
            .iter()
            .map(|parts| {
                self.keys_of(parts)
                    .map_or(Self::EMPTY_COLUMN, |(lo, hi)| KeyRange::fitting(lo, hi))
            })
            .collect()
    }

    /// As [`Screen::column_ranges`], at `now_us` with auto-fit on: each column's keys are those of
    /// the [section](Sections) of the song it is in, made once for each choice of parts, gliding
    /// between sections; with the change of keys each column has coming into view, if any.
    fn fitted_at(&self, shown: &Shown, now_us: u64) -> FitNow {
        let until = now_us + self.lookahead();
        self.with_fitted(shown, |columns| FitNow {
            columns: columns.iter().map(|s| s.glide_at(now_us)).collect(),
            coming: columns
                .iter()
                .map(|s| s.change_within(now_us, until))
                .collect(),
        })
    }

    /// Calls `f` with each column's [sections](Sections) for `shown`, made once for each choice of
    /// parts.
    fn with_fitted<R>(&self, shown: &Shown, f: impl FnOnce(&[Sections]) -> R) -> R {
        let place = Place::of(shown);
        let key = (
            shown.played.to_vec(),
            shown.column.to_vec(),
            shown.columns,
            shown.every,
            self.lookahead(),
        );
        let mut fitted = self.fitted.borrow_mut();
        let at = fitted.iter().position(|f| f.key == key);
        let at = if let Some(at) = at {
            at
        } else {
            let ranges = self.column_ranges(shown.played, place);
            let parts = self.column_parts(shown.played, place);
            let several = ranges.len() > 1;
            let sections = |parts: &[usize], whole: KeyRange| {
                let notes = parts
                    .iter()
                    .flat_map(|&part| self.part_notes[part].iter().copied());
                // Beside other columns, one with no note in view for a while (a long rest, or past
                // its last note) shrinks to the empty column's octave, leaving the others its room;
                // alone, it keeps its keys.
                let (fit, idle): (fn(u8, u8) -> KeyRange, _) = if several {
                    (KeyRange::fitting, Self::EMPTY_COLUMN)
                } else {
                    (KeyRange::around, whole)
                };
                Sections::new(
                    notes,
                    self.duration_us,
                    self.lookahead(),
                    fit,
                    (whole, idle),
                )
            };
            if fitted.len() >= Self::FITTED_KEPT {
                fitted.remove(0);
            }
            fitted.push(Fitted {
                columns: parts
                    .iter()
                    .zip(ranges)
                    .map(|(parts, whole)| sections(parts, whole))
                    .collect(),
                key,
            });
            fitted.len() - 1
        };
        f(&fitted[at].columns)
    }

    /// Draws the notes of the parts the player plays, each part on its column, lighting the keys
    /// of that column: a column with no part played on it shows no notes, and with no part played
    /// at all no note falls anywhere. With [`Shown::drums_always`], the drum notes of the parts
    /// not played are drawn dimmed too, under the rest, as a guide. `kinds` is what each frame's
    /// column shows.
    fn draw_notes(
        &self,
        canvas: &mut WindowCanvas,
        frames: &[Frame],
        shown: Shown,
        kinds: &[ColumnKind],
        lits: &mut [Lit],
    ) -> Result<(), sdl3::Error> {
        // One column per frame: a part on a column past them falls on the last.
        let place = Place {
            count: frames.len().saturating_sub(usize::from(shown.every)).max(1),
            ..Place::of(&shown)
        };
        // A part's notes fall in one color, played or not, the part's own, as its number is drawn
        // in the Parts panel: a color that changed at every click read as another part.
        let look = crate::view::FALLING;
        let [guide, every, by_part] =
            self.sort_notes(shown, kinds, frames[0].now_us, frames[0].past_us());
        // Guides fall in the strip beside the keys, which the columns of keys share; with no
        // column of keys, in the first column's lanes.
        let guides_on = kinds
            .iter()
            .position(|k| *k == ColumnKind::Keys)
            .unwrap_or(0);
        // Each list with its look, whether it holds guides, and whether it falls on the every
        // column.
        let layers = [
            (&guide, look, true, false),
            (&every, look, false, true),
            (&by_part, look, false, false),
        ];
        let last = frames.len() - 1;
        for (layer, keys, part) in draw_order(layers.len(), self.views.len() + 1) {
            let (lists, look, is_guide, on_every) = layers[layer];
            let (notes, starts) = (&lists.notes[part], &lists.starts[part]);
            if notes.is_empty() {
                continue;
            }
            // The last list, past the parts, is the notes in no part.
            let silent = silent((part < self.views.len()).then_some(part), shown);
            let view: &dyn PartView = if is_guide {
                // Only drum notes are guides: the drum lanes draw them, whatever the part's view.
                &self.unassigned
            } else {
                self.views.get(part).map_or(&self.unassigned, |v| &**v)
            };
            let paint = Paint {
                look,
                silent,
                coloring: Coloring {
                    scheme: shown.scheme,
                    soft: shown.soft_colors,
                    part_color: (part < self.views.len())
                        .then(|| self.part_colors.get(part).copied())
                        .flatten(),
                },
                keys,
                strength: shown.note_strength,
                // The last list is the notes in no part, so it is never the part picked out.
                faded: match shown.spotlight {
                    Some((picked, strength)) if picked != part => strength,
                    _ => 0.0,
                },
            };
            let column = if is_guide {
                guides_on
            } else if on_every {
                0
            } else {
                place.column(part).min(last)
            };
            view.draw(
                canvas,
                &frames[column],
                notes,
                starts,
                paint,
                &mut lits[column],
            )?;
            // In the order drawn, so the last spot holding a point is the note on top there.
            if !is_guide && part < self.views.len() {
                self.note_spots
                    .borrow_mut()
                    .extend(pass_boxes(&frames[column], notes, keys).map(|spot| (spot, part)));
            }
        }
        Ok(())
    }

    /// The chords each of `columns` columns shows between `from_us` and `until_us`, as
    /// `(start, end, name)`: the song's chart, the same on every column, or on each the chords of
    /// the part drawn on it that names chords longest. A column whose parts name none, and every
    /// column with the setting off, gets an empty list.
    fn roll_chord_marks(
        &self,
        shown: Shown,
        columns: usize,
        (from_us, until_us): (u64, u64),
    ) -> Vec<Vec<(u64, u64, String)>> {
        let mut out = match shown.roll_chords {
            RollChords::Off => Vec::new(),
            RollChords::Chart => {
                let marks = &shown.song.chord_marks;
                // The chord before the view too: its name may be repeated in it.
                let first = marks
                    .partition_point(|m| m.time_us < from_us)
                    .saturating_sub(1);
                let in_view: Vec<(u64, u64, String)> = marks[first..]
                    .iter()
                    .enumerate()
                    .take_while(|(_, m)| m.time_us <= until_us)
                    .map(|(i, m)| {
                        // A chart's chord lasts until the next, the last until the song ends.
                        let end = marks
                            .get(first + i + 1)
                            .map_or(shown.song.duration_us, |n| n.time_us);
                        (m.time_us, end, m.symbol.clone())
                    })
                    .collect();
                vec![in_view; columns]
            }
            RollChords::Detected | RollChords::Struck => {
                let marks = if shown.roll_chords == RollChords::Struck {
                    &self.part_chords_struck
                } else {
                    &self.part_chords
                };
                let place = Place::of(&shown);
                self.column_parts(shown.played, place)
                    .iter()
                    .map(|parts| {
                        let named = |p: &&usize| self.part_chords_us.get(**p).copied().unwrap_or(0);
                        parts
                            .iter()
                            .filter(|p| named(p) > 0)
                            .max_by_key(named)
                            .map(|&part| {
                                roll_chords::in_view(&marks[part], from_us, until_us)
                                    .map(|(start, end, name)| (start, end, name.to_string()))
                                    .collect()
                            })
                            .unwrap_or_default()
                    })
                    .collect()
            }
        };
        out.resize(columns, Vec::new());
        out
    }

    /// The notes falling at `now_us`, sorted for [`Screen::draw_notes`] into the guide drums, the
    /// notes of [the every column](Shown::every) and the notes drawn on the parts' own columns,
    /// each as one list per part and then one for notes in no part. While the every column shows,
    /// it holds every part's notes, the drums' included, and the drum notes are in no other list
    /// unless their part is played on a [column of drums](ColumnKind::Drums) of `kinds`, which
    /// shows them in its own lanes.
    fn sort_notes(
        &self,
        shown: Shown,
        kinds: &[ColumnKind],
        now_us: u64,
        past_us: u64,
    ) -> [Falling; 3] {
        let place = Place::of(&shown);
        let drum_column = |part: usize| kinds.get(place.column(part)) == Some(&ColumnKind::Drums);
        // With no part falling at all the screen is empty: not even the drum guides fall.
        let falls = shown.every || shown.played.iter().any(|played| *played);
        let [mut guide, mut every, mut by_part] =
            std::array::from_fn(|_| Falling::new(self.views.len() + 1));
        let until = now_us + self.lookahead();
        // From a moment back, so a drum hit shorter than a frame still lights its pad, and a note
        // past the hit line falls on to the keys.
        let from = now_us.saturating_sub(DrumLanes::FLASH_US.max(past_us));
        for (i, note) in shown.song.notes_between(from, until) {
            let part = shown.parts.note_part.get(i).copied().unwrap_or(NO_PART);
            let played = shown
                .played
                .get(usize::from(part))
                .copied()
                .unwrap_or(false);
            let list = usize::from(part).min(self.views.len());
            let starts = self.run_starts.get(i).copied().unwrap_or(true);
            match self.drums_place.get() {
                // The rows share one strip, drawn apart from them; the strip draws only drums.
                DrumsPlace::Apart if note.drums => continue,
                DrumsPlace::Only if !note.drums => continue,
                _ => {}
            }
            let mut moved = *note;
            if !moved.drums {
                moved.key = (i16::from(moved.key) + i16::from(shown.transpose)).clamp(0, 127) as u8;
            }
            // On the every column, its drums falling in the lanes once.
            let on_every = shown.every && list < self.views.len();
            if on_every {
                every.push(list, moved, starts);
            }
            if !played {
                if shown.drums_always && falls && note.drums && !on_every {
                    guide.push(list, *note, starts);
                }
                continue;
            }
            if !(on_every && note.drums) || drum_column(list) {
                by_part.push(list, moved, starts);
            }
        }
        [guide, every, by_part]
    }

    fn draw_keyboard(
        &self,
        canvas: &mut WindowCanvas,
        keyboard: &Keyboard,
        y: f32,
        h: f32,
        lit: &Lit,
        held: u128,
    ) -> Result<(), sdl3::Error> {
        let range = keyboard.range();
        for black_pass in [false, true] {
            for key in range.first..=range.last {
                let Some(span) = keyboard.span(key) else {
                    continue;
                };
                if span.black != black_pass {
                    continue;
                }
                let lit = lit[usize::from(key)];
                let (rect, base): (FRect, Rgb) = if span.black {
                    (FRect::new(span.x, y, span.w, h * 0.62), (20, 20, 24))
                } else {
                    (FRect::new(span.x, y, span.w, h), (235, 235, 230))
                };
                canvas.set_draw_color(rgb(lit.unwrap_or(base)));
                canvas.fill_rect(rect)?;
                canvas.set_draw_color(Color::RGB(60, 60, 66));
                canvas.draw_rect(rect)?;
                let label = match (lit, span.black) {
                    (Some(color), _) => text_on(color),
                    (None, true) => (150, 150, 158),
                    (None, false) => (110, 110, 118),
                };
                draw_label(canvas, note_name(key), rect, rgb(label))?;
                // A C carries its octave above its name, the name itself drawn as on any key.
                if key % 12 == 0 {
                    draw_octave(canvas, key, note_name(key), rect, rgb(label))?;
                }
                if held & (1u128 << key) != 0 {
                    draw_held(canvas, rect, lit.unwrap_or(base))?;
                }
            }
        }
        Ok(())
    }
}

/// How many stretches of the song a part's timeline marks.
pub const TIMELINE_BINS: usize = 96;

/// The first and last of the [`TIMELINE_BINS`] stretches of a song `duration_us` long that a note
/// from `start_us` to `end_us` sounds in.
fn timeline_bins(start_us: u64, end_us: u64, duration_us: u64) -> (usize, usize) {
    let bin = |t: u64| {
        let at = u128::from(t) * TIMELINE_BINS as u128 / u128::from(duration_us.max(1));
        (at as usize).min(TIMELINE_BINS - 1)
    };
    let from = bin(start_us);
    (from, bin(end_us.saturating_sub(1)).max(from))
}

/// How high a stretch where a part only holds notes stands, of the row; a stretch where notes
/// start stands from there to the full row as more of them start.
const TIMELINE_HELD: f32 = 0.2;

/// The heights of each part's timeline bars, from where its notes sound (`sounding`) and how many
/// start in each stretch (`onsets`). How many notes start is how busy a part is there, which a
/// held chord and a run of quick notes alike would fill with an on-or-off bar. The busiest stretch
/// of any part stands at full height, so the parts compare with each other; the square root keeps
/// a dense drum part from flattening every other row.
fn timeline_heights(
    sounding: &[[bool; TIMELINE_BINS]],
    onsets: &[[u32; TIMELINE_BINS]],
) -> Vec<[f32; TIMELINE_BINS]> {
    let busiest = onsets.iter().flatten().copied().max().unwrap_or(0).max(1) as f32;
    sounding
        .iter()
        .zip(onsets)
        .map(|(on, starts)| {
            std::array::from_fn(|at| match starts[at] {
                0 if on[at] => TIMELINE_HELD,
                0 => 0.0,
                n => TIMELINE_HELD + (1.0 - TIMELINE_HELD) * (n as f32 / busiest).sqrt(),
            })
        })
        .collect()
}

/// `stage` as SDL's whole-pixel rectangle, for the viewport.
fn stage_rect(stage: FRect) -> sdl3::rect::Rect {
    sdl3::rect::Rect::new(
        stage.x.round() as i32,
        stage.y.round() as i32,
        stage.w.round().max(1.0) as u32,
        stage.h.round().max(1.0) as u32,
    )
}

fn draw_order(layers: usize, parts: usize) -> impl Iterator<Item = (usize, Keys, usize)> {
    (0..layers).flat_map(move |layer| {
        Keys::PASSES
            .into_iter()
            .flat_map(move |keys| (0..parts).map(move |part| (layer, keys, part)))
    })
}

/// Which column each part falls on, and how many there are.
#[derive(Debug, Clone, Copy)]
struct Place<'a> {
    /// Each part's own column, by part number, from 0.
    columns: &'a [u8],
    /// How many columns of their own the parts have: at least one, unless [the every
    /// column](Shown::every) is alone on the screen, when it is none.
    count: usize,
    /// Whether [the every column](Shown::every) comes first, left of the parts' own columns, which
    /// then start at 1 on the screen.
    every: bool,
}

impl<'a> Place<'a> {
    /// The columns `shown` puts its parts on.
    fn of(shown: &Shown<'a>) -> Self {
        Self {
            columns: shown.column,
            // Without the every column there is always a column: an empty one, with no part
            // played on it.
            count: usize::from(if shown.every {
                shown.columns
            } else {
                shown.columns.max(1)
            }),
            every: shown.every,
        }
    }

    /// The part's own column, from 0, leaving out the every column: the first for a part past
    /// the list, such as the notes in no part, and the last for one past the columns.
    fn own(&self, part: usize) -> usize {
        self.columns.get(part).map_or(0, |&column| {
            usize::from(column).min(self.count.saturating_sub(1))
        })
    }

    /// The column `part` falls on as played, among every column drawn: its [own](Place::own),
    /// after the every column when there is one.
    fn column(&self, part: usize) -> usize {
        self.own(part) + usize::from(self.every)
    }

    /// How many columns are drawn: the parts' own, and the every column when there is one.
    fn total(&self) -> usize {
        self.count + usize::from(self.every)
    }
}

/// Draws `layer` of the chords of each column of `frames`, its own `marks`: the lines under the
/// notes, the names over them. A column with no chords to show draws nothing.
fn draw_roll_chords(
    canvas: &mut WindowCanvas,
    (text, layer): (&Text, Layer),
    frames: &[Frame],
    marks: &[Vec<(u64, u64, String)>],
    shown: Shown,
) -> Result<(), sdl3::Error> {
    for (frame, marks) in frames.iter().zip(marks) {
        if marks.is_empty() {
            continue;
        }
        roll_chords::draw(
            canvas,
            (text, layer),
            frame,
            marks,
            (&shown.song.tempo_map, shown.last_chord),
        )?;
    }
    Ok(())
}

/// What a column of the stage shows. A column's kind follows from the parts falling on it; each
/// kind lays out and draws its own way, so a new kind is a new arm here and in [`Stage`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ColumnKind {
    /// Keys, its parts' melodic notes falling onto them; its drums fall in the strip beside the
    /// keys. An empty column is one of keys too.
    Keys,
    /// Drum lanes, a lane per [`view::DrumSound`] across the column: a column where only drum
    /// parts fall.
    Drums,
    /// The lyrics in two rows, KaraokeMachine's way: the Lyrics line's column, while no part
    /// played falls on it.
    Lyrics,
}

/// Where the drums of the stage being drawn fall.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DrumsPlace {
    /// In the stage itself, as they always have: the strip beside its keys, or a column of drums
    /// of its own.
    Together,
    /// In a strip drawn apart from this stage, so it draws neither lanes nor a drum note: [the
    /// rows of columns](Shown::row_columns) share one strip down the left of them all, rather
    /// than each row drawing lanes of its own.
    Apart,
    /// This stage is that strip: only its drum notes fall, across lanes of the whole width.
    Only,
}

/// The stage laid out: what each column shows and where, and the drum strip beside the keys.
struct Stage {
    /// Each column's kind, left to right, [the every column](Shown::every) first when it shows.
    kinds: Vec<ColumnKind>,
    /// Each column's place: its keys, for a column of keys; for any other kind, keys laid out
    /// across the column only so its edges are the column's.
    boards: Vec<Keyboard>,
    /// The drum lanes beside the keys, where the drums falling on columns of keys go.
    strip: Option<DrumStrip>,
    /// Auto-fit's glide at the moment laid out, when it is on.
    fit: Option<FitNow>,
}

impl Stage {
    /// The stage with no song: one column of the screen's keys, `room` wide, `keys_h` tall.
    fn bare(range: KeyRange, room: f32, keys_h: f32) -> Self {
        let kinds = vec![ColumnKind::Keys];
        let boards = lay_out_columns(&[range], &kinds, 0.0, room, Screen::max_white(keys_h));
        Self {
            kinds,
            boards,
            strip: None,
            fit: None,
        }
    }

    /// Where `column`'s drum notes fall: its own lanes, across it, for a column of drums; the
    /// strip beside the keys otherwise.
    fn drums(&self, column: usize) -> Option<DrumStrip> {
        match self.kinds.get(column) {
            Some(ColumnKind::Drums) => {
                let (left, right) = self.boards[column].edges();
                Some(DrumStrip {
                    x: left,
                    lane_w: (right - left) / view::DrumSound::ALL.len() as f32,
                    detailed: true,
                })
            }
            _ => self.strip,
        }
    }

    /// Every set of drum lanes on the stage, with the columns whose hits light its pads: the strip
    /// beside the keys, lit by every column of keys, then each column of drums, by itself.
    fn strips(&self) -> impl Iterator<Item = (DrumStrip, Vec<usize>)> + '_ {
        let of_kind = |kind: ColumnKind| {
            (0..self.kinds.len())
                .filter(move |&column| self.kinds[column] == kind)
                .collect::<Vec<usize>>()
        };
        let beside = self.strip.map(|strip| (strip, of_kind(ColumnKind::Keys)));
        let own = of_kind(ColumnKind::Drums)
            .into_iter()
            .filter_map(|column| Some((self.drums(column)?, vec![column])));
        beside.into_iter().chain(own)
    }
}

/// Lays the columns out in the `width` pixels from `left`, left to right in the order of `ranges`,
/// each of `kinds`, [`Screen::COLUMN_GAP`] apart. A column of drums takes an even share of the
/// width, as many columns as there are; the columns of keys share what is left, every white key as
/// wide, no wider than `max_white`, and all are centered together when that leaves room. One
/// column of keys alone is centered on its own. A column that is not of keys gets keys across its
/// width only for its edges.
fn lay_out_columns(
    ranges: &[KeyRange],
    kinds: &[ColumnKind],
    left: f32,
    width: f32,
    max_white: f32,
) -> Vec<Keyboard> {
    let keys = |column: usize| kinds.get(column).is_none_or(|k| *k == ColumnKind::Keys);
    if let ([range], true) = (ranges, keys(0)) {
        return vec![Keyboard::centered(*range, left, width, max_white)];
    }
    let gaps = ranges.len().saturating_sub(1) as f32 * Screen::COLUMN_GAP;
    let share = (width - gaps).max(0.0) / ranges.len().max(1) as f32;
    let others = (0..ranges.len()).filter(|&c| !keys(c)).count() as f32 * share;
    let whites: f32 = ranges
        .iter()
        .enumerate()
        .filter(|&(c, _)| keys(c))
        .map(|(_, r)| f32::from(r.white_keys()))
        .sum();
    let white = ((width - gaps - others).max(1.0) / whites.max(1.0)).min(max_white);
    let used = white * whites + others + gaps;
    let mut x = left + ((width - used) / 2.0).max(0.0);
    ranges
        .iter()
        .enumerate()
        .map(|(column, &range)| {
            let w = if keys(column) {
                white * f32::from(range.white_keys())
            } else {
                share
            };
            let board = Keyboard::within(range, x, w);
            x += w + Screen::COLUMN_GAP;
            board
        })
        .collect()
}

/// Where a stage is drawn: the whole of it, a box of [the grid](Shown::every_grid), or [a row of
/// columns](Shown::row_columns). Neither of the last two keeps a lyrics row of its own.
#[derive(Clone, Copy)]
enum Inside<'a> {
    /// The whole stage: its own lyrics row, and a label over each of its columns.
    Stage,
    /// A box of the grid, labeled with its kind over its one column.
    Box(&'a ColumnLabel<'a>),
    /// A row of columns, each with its own label, under the lyrics row drawn over the rows.
    Row,
}

/// How [the grid](Shown::every_grid) is laid out: the boxes' groups (a kind of instrument and
/// its parts), how many stand across a row, how wide one is drawn, and how wide the grid is.
struct GridLayout {
    groups: Vec<(PartKind, Vec<bool>)>,
    across: usize,
    box_w: f32,
    width: f32,
}

/// A box of [the grid](Shown::every_grid): where it lies in the stage, its kind of instrument,
/// and its parts, by part number.
struct GridCell {
    rect: FRect,
    kind: PartKind,
    parts: Vec<bool>,
}

/// The catalog key of the name over a box of [the grid](Shown::every_grid) of `kind`.
fn grid_name_id(kind: PartKind) -> &'static str {
    match kind {
        PartKind::Keys => "screen-grid-keys",
        PartKind::Mallets => "screen-grid-mallets",
        PartKind::Guitar => "screen-grid-guitar",
        PartKind::Bass => "screen-grid-bass",
        PartKind::Strings => "screen-grid-strings",
        PartKind::Voice => "screen-grid-voice",
        PartKind::Brass => "screen-grid-brass",
        PartKind::Winds => "screen-grid-winds",
        PartKind::Synth => "screen-grid-synth",
        PartKind::Drums => "screen-grid-drums",
        PartKind::Effects => "screen-grid-effects",
        // No part is of it, so no box of the grid is either.
        PartKind::Lyrics => "parts-lyrics",
    }
}

/// What a place left empty in the last row of [the grid](Shown::every_grid) costs against a box's
/// shape: a full grid is worth boxes a little off the shape.
const GRID_EMPTY_COST: f32 = 0.2;

/// How many boxes [the grid](Shown::every_grid) stands across `area` for `count` of them, `gap`
/// pixels apart: as many as make a box's width against its height nearest to `shape`, counting
/// the places a short last row would leave empty against it.
fn grid_across(count: usize, area: FRect, gap: f32, shape: f32) -> usize {
    (1..=count.max(1))
        .min_by(|&a, &b| {
            let off = |across: usize| {
                let rows = count.div_ceil(across);
                let (w, h) = grid_box_size(across, rows, area, gap);
                (w / h / shape).ln().abs() + GRID_EMPTY_COST * (across * rows - count) as f32
            };
            off(a).total_cmp(&off(b))
        })
        .unwrap_or(1)
}

/// A box's width and height with `across` of them in a row and `rows` of those in `area`, `gap`
/// pixels apart.
fn grid_box_size(across: usize, rows: usize, area: FRect, gap: f32) -> (f32, f32) {
    let w = (area.w - gap * (across - 1) as f32) / across as f32;
    let h = (area.h - gap * (rows - 1) as f32) / rows as f32;
    (w.max(1.0), h.max(1.0))
}

/// Lays out `count` boxes in `area`, `across` of them to a row, `gap` pixels apart, no box wider
/// than `most`: a last row with fewer boxes shares the whole width among them, as far as `most`
/// lets them use it. Each box is in whole pixels, as a viewport is.
fn grid_rects_across(count: usize, across: usize, area: FRect, gap: f32, most: f32) -> Vec<FRect> {
    if count == 0 {
        return Vec::new();
    }
    let rows = count.div_ceil(across);
    let h = grid_box_size(across, rows, area, gap).1;
    let mut rects = Vec::with_capacity(count);
    for row in 0..rows {
        let here = (count - row * across).min(across);
        let w = grid_box_size(here, rows, area, gap).0.min(most);
        let y = area.y + row as f32 * (h + gap);
        for n in 0..here {
            let x = area.x + n as f32 * (w + gap);
            let (x0, y0) = (x.round(), y.round());
            rects.push(FRect::new(
                x0,
                y0,
                (x + w).round() - x0,
                (y + h).round() - y0,
            ));
        }
    }
    rects
}

/// A part's picture in a column's label: the part's number, its kind and its ink.
type Icon = (usize, PartKind, Rgb);

/// The number the lyrics' picture in a column's label carries in place of a part's: no part's.
const LYRICS_ICON: usize = usize::MAX;

/// The ink of the lyrics' picture in a column's label: the amber the words are wiped in.
const LYRICS_INK: Rgb = (255, 193, 7);

/// The color of the frame around the column, or the box of the grid, of the part under the parts
/// list's cursor.
const CURSOR_FRAME_COLOR: Color = Color::RGB(150, 150, 235);

/// What labels a column at its top left: its number, from 1, on a chip in its color, its name, and
/// the kind pictures of the parts on it, `side` pixels square, after the chip.
struct ColumnLabel<'a> {
    /// What its chip says: its number, or a box of the grid's kind.
    chip: String,
    /// The name the player gave it; empty for none.
    name: &'a str,
    /// Whether its name is being typed: drawn with a caret, even empty.
    typing: bool,
    color: Rgb,
    icons: &'a [Icon],
    side: f32,
}

/// Draws `label` at the top left of a column's falling area (`top` down to `bottom`) over `board`;
/// a column with no melodic part played on it, `empty`, is shaded too. A name too long for the
/// column's width is cut short with an ellipsis, and the pictures that do not fit after it are left
/// out. Returns where the label is, chip and band, and where each part's picture is, with the
/// part's number.
fn draw_column_number(
    canvas: &mut WindowCanvas,
    text: &Text,
    board: &Keyboard,
    label: &ColumnLabel,
    empty: bool,
    (top, bottom): (f32, f32),
) -> Result<(FRect, Vec<(FRect, usize)>), sdl3::Error> {
    let (left, right) = board.edges();
    if empty {
        canvas.set_blend_mode(BlendMode::Blend);
        canvas.set_draw_color(Color::RGBA(12, 12, 16, 150));
        canvas.fill_rect(FRect::new(left, top, right - left, bottom - top))?;
        canvas.set_blend_mode(BlendMode::None);
    }
    let small = text.small();
    let number = &label.chip;
    let pad = 4.0;
    let chip = FRect::new(
        left + pad,
        top + pad,
        small.width(number) + 2.0 * pad,
        small.line_height() + pad,
    );
    canvas.set_draw_color(rgb(label.color));
    canvas.fill_rect(chip)?;
    small.draw(
        canvas,
        number,
        chip.x + pad,
        chip.y + pad / 2.0,
        Color::RGB(24, 22, 28),
    )?;
    // The name, then the parts' pictures, on a dark band after the chip, as tall, so they read
    // over the notes.
    let room = right - pad - (chip.x + chip.w);
    let caret = if label.typing { 2.0 } else { 0.0 };
    let name = fit_name(small, label.name, room - 2.0 * pad - caret);
    let name_w = if name.is_empty() && !label.typing {
        0.0
    } else {
        pad + small.width(&name) + caret
    };
    let step = label.side + pad;
    let fit = ((room - name_w - pad) / step).floor().max(0.0) as usize;
    let shown = label.icons.len().min(fit);
    if shown == 0 && name_w == 0.0 {
        return Ok((chip, Vec::new()));
    }
    let icons_w = if shown == 0 { 0.0 } else { shown as f32 * step };
    let band = FRect::new(chip.x + chip.w, chip.y, name_w + pad + icons_w, chip.h);
    canvas.set_blend_mode(BlendMode::Blend);
    canvas.set_draw_color(Color::RGBA(12, 12, 16, 190));
    canvas.fill_rect(band)?;
    canvas.set_blend_mode(BlendMode::None);
    if name_w > 0.0 {
        let x = band.x + pad;
        small.draw(canvas, &name, x, chip.y + pad / 2.0, rgb(label.color))?;
        if label.typing {
            canvas.set_draw_color(Color::RGB(235, 235, 240));
            canvas.fill_rect(FRect::new(
                x + small.width(&name),
                chip.y + pad / 2.0,
                caret,
                small.line_height(),
            ))?;
        }
    }
    let y = chip.y + (chip.h - label.side) / 2.0;
    let mut spots = Vec::with_capacity(shown);
    for (n, &(part, kind, ink)) in label.icons[..shown].iter().enumerate() {
        let x = band.x + name_w + pad + n as f32 * step;
        let spot = FRect::new(x, y, label.side, label.side);
        pictures::kind(canvas, spot, kind, ink)?;
        // The whole height of the band, and half the room either side, so a click need not be
        // on the picture's few pixels.
        spots.push((
            FRect::new(x - pad / 2.0, chip.y, label.side + pad, chip.h),
            part,
        ));
    }
    Ok((FRect::new(chip.x, chip.y, chip.w + band.w, chip.h), spots))
}

/// `name` as it fits in `width` pixels of `font`: whole when it does, else as many of its first
/// characters as fit with an ellipsis after them; empty when not even the ellipsis does.
fn fit_name(font: &Text, name: &str, width: f32) -> String {
    if font.width(name) <= width {
        return name.to_owned();
    }
    let mut cut = name.to_owned();
    while cut.pop().is_some() {
        let shorter = format!("{}\u{2026}", cut.trim_end());
        if font.width(&shorter) <= width {
            return shorter;
        }
    }
    String::new()
}

/// The room between two columns: darker than the falling area, from its top to the bottom of
/// the keys, so the columns read apart.
/// The narrowest a white key gets before its column says it is too narrow, in pixels: below it the
/// keys' names and the notes over them no longer read.
const NARROW_WHITE: f32 = 12.0;

/// What a column too narrow says, longest first, as message ids: the first that fits its width is
/// drawn, and a `!` when none does.
const TOO_NARROW: [&str; 2] = ["screen-too-narrow-long", "screen-too-narrow-short"];

/// Whether `board`'s white keys are narrower than [`NARROW_WHITE`].
fn too_narrow(board: &Keyboard) -> bool {
    board.white_width() < NARROW_WHITE
}

/// Warns across the top of a column too narrow, under its number: an amber band with the longest
/// of [`TOO_NARROW`] that fits.
fn draw_too_narrow(
    canvas: &mut WindowCanvas,
    text: &Text,
    words: &Catalog,
    board: &Keyboard,
    top: f32,
) -> Result<(), sdl3::Error> {
    let (left, right) = board.edges();
    let small = text.small();
    let pad = 4.0;
    let width = right - left;
    let Some(message) = TOO_NARROW
        .into_iter()
        .map(|id| words.msg(id).into_owned())
        .chain(["!".to_owned()])
        .find(|m| small.width(m) + 2.0 * pad <= width)
    else {
        return Ok(());
    };
    // Below the column's number chip, which is a line and two pads tall from `top + pad`.
    let band = FRect::new(
        left,
        top + small.line_height() + 3.0 * pad,
        width,
        small.line_height() + pad,
    );
    canvas.set_blend_mode(BlendMode::Blend);
    canvas.set_draw_color(Color::RGBA(70, 50, 10, 210));
    canvas.fill_rect(band)?;
    canvas.set_blend_mode(BlendMode::None);
    let x = left + (width - small.width(&message)) / 2.0;
    small.draw(
        canvas,
        &message,
        x,
        band.y + pad / 2.0,
        Color::RGB(250, 205, 100),
    )
}

/// How thick the frame around the cursor part's column is, in pixels: it sits in the gap beside
/// the column, [`Screen::COLUMN_GAP`] wide, so it covers no key.
const COLUMN_FRAME: f32 = 3.0;

/// Frames `rect` inside its edges, `thickness` pixels in `color`: a box of the grid has no gap of
/// its own beside it to frame it in.
fn draw_inner_frame(
    canvas: &mut WindowCanvas,
    rect: FRect,
    color: Color,
    thickness: f32,
) -> Result<(), sdl3::Error> {
    canvas.set_draw_color(color);
    for i in 0..thickness as i32 {
        let i = i as f32;
        canvas.draw_rect(FRect::new(
            rect.x + i,
            rect.y + i,
            rect.w - 2.0 * i,
            rect.h - 2.0 * i,
        ))?;
    }
    Ok(())
}

/// The color of the frame around a column of [a row of columns](Shown::row_columns): quiet, as
/// it is drawn around every column, but brighter than the line between two columns.
const ROW_COLUMN_FRAME: Color = Color::RGB(124, 124, 142);

/// How thick that frame is, in pixels.
const ROW_COLUMN_FRAME_WIDTH: f32 = 2.0;

/// How thick the frame around [the every column](Shown::every) is beside the others, in pixels:
/// thinner than the cursor's, and in the every column's own color.
const EVERY_FRAME: f32 = 2.0;

/// Behind the notes of the area showing every part: [the every column](Shown::every), and each
/// box of [the grid](Shown::every_grid). A shade lighter than the stage, enough to read as its
/// own area beside the columns played without lifting the notes off it.
const EVERY_BACK: Rgb = (31, 33, 43);

/// Frames `board`'s column, from `top` down to `bottom`, the line its notes reach, just outside its
/// edges, `thickness` pixels in `color`: the column of the part under the parts list's cursor, or
/// the every column.
fn draw_column_frame(
    canvas: &mut WindowCanvas,
    board: &Keyboard,
    (top, bottom): (f32, f32),
    (color, thickness): (Color, f32),
) -> Result<(), sdl3::Error> {
    let (left, right) = board.edges();
    canvas.set_draw_color(color);
    for i in 0..thickness as i32 {
        let i = i as f32 + 1.0;
        canvas.draw_rect(FRect::new(
            left - i,
            top + i - 1.0,
            right - left + 2.0 * i,
            bottom - top - 2.0 * (i - 1.0),
        ))?;
    }
    Ok(())
}

fn draw_column_gap(
    canvas: &mut WindowCanvas,
    main: &Keyboard,
    second: &Keyboard,
    top: f32,
    bottom: f32,
) -> Result<(), sdl3::Error> {
    let (Some(last), Some(first)) = (
        main.span(main.range().last),
        second.span(second.range().first),
    ) else {
        return Ok(());
    };
    let right = last.x + last.w;
    canvas.set_draw_color(Color::RGB(8, 8, 12));
    canvas.fill_rect(FRect::new(
        right,
        top,
        (first.x - right).max(1.0),
        bottom - top,
    ))?;
    canvas.set_draw_color(Color::RGB(70, 70, 84));
    for x in [right, first.x] {
        canvas.draw_line(FPoint::new(x, top), FPoint::new(x, bottom))?;
    }
    Ok(())
}

/// The color that marks a held key whose fill is `fill`: near black on a light fill, near
/// white on a dark one, so it reads over a white or black key and over every pitch color.
fn held_mark(fill: Rgb) -> Rgb {
    let (r, g, b) = fill;
    let luma = 0.299 * f32::from(r) + 0.587 * f32::from(g) + 0.114 * f32::from(b);
    if luma > 110.0 {
        (16, 16, 20)
    } else {
        (250, 250, 250)
    }
}

/// Room left under a held key's bar for the key's name, in pixels.
const HELD_LABEL_ROOM: f32 = 22.0;

/// Marks a key held on a MIDI instrument: a thick outline just inside the key, and a bar across
/// it above its name, in [`held_mark`]'s color. The key keeps its fill, so a key lit by a note and
/// held shows both: the player's key matches the note's.
fn draw_held(canvas: &mut WindowCanvas, key: FRect, fill: Rgb) -> Result<(), sdl3::Error> {
    let mark = rgb(held_mark(fill));
    canvas.set_draw_color(mark);
    let edge = (key.w * 0.12).clamp(2.0, 4.0);
    let inner = FRect::new(key.x + 1.0, key.y + 1.0, key.w - 2.0, key.h - 2.0);
    for i in 0..edge as i32 {
        let i = i as f32;
        canvas.draw_rect(FRect::new(
            inner.x + i,
            inner.y + i,
            inner.w - 2.0 * i,
            inner.h - 2.0 * i,
        ))?;
    }
    // Above the key's name, which stays readable.
    let bar_h = (key.h * 0.07).clamp(5.0, 12.0);
    let bar = FRect::new(
        inner.x + edge + 1.0,
        inner.y + inner.h - edge - HELD_LABEL_ROOM - bar_h,
        (inner.w - 2.0 * edge - 2.0).max(1.0),
        bar_h,
    );
    canvas.fill_rect(bar)
}

/// Faint lines between the drum lanes, over the falling area.
fn draw_lane_guides(
    canvas: &mut WindowCanvas,
    strip: DrumStrip,
    top: f32,
    hit_y: f32,
) -> Result<(), sdl3::Error> {
    canvas.set_draw_color(Color::RGB(24, 24, 32));
    canvas.fill_rect(FRect::new(strip.x, top, strip.width(), hit_y - top))?;
    canvas.set_draw_color(Color::RGB(44, 44, 56));
    for slot in 1..strip.slots() {
        // Brighter between two drums than between two sounds of one.
        let between_drums = strip.slot_lane(slot) != strip.slot_lane(slot - 1);
        let line = if between_drums {
            (44, 44, 56)
        } else {
            (34, 34, 44)
        };
        canvas.set_draw_color(rgb(line));
        let x = strip.slot_x(slot);
        canvas.draw_line(FPoint::new(x, top), FPoint::new(x, hit_y))?;
    }
    Ok(())
}

/// The divider between the drum lanes and the keys right of them, drawn in the
/// [`Screen::STRIP_GAP`] trench the columns leave clear: the trench dark, a bright rule two
/// pixels wide down its middle. It runs the whole height, `top` to `bottom`, so it marks where
/// the pads end as well as where the falling lanes do. Brighter and thicker than the line between
/// two columns, since a hit's lane and a key's note are read differently: the eye has to land on
/// the right side of it at a glance.
fn draw_strip_divider(
    canvas: &mut WindowCanvas,
    strip: DrumStrip,
    top: f32,
    bottom: f32,
) -> Result<(), sdl3::Error> {
    let right = strip.x + strip.width();
    canvas.set_draw_color(Color::RGB(8, 8, 12));
    canvas.fill_rect(FRect::new(right, top, Screen::STRIP_GAP, bottom - top))?;
    canvas.set_draw_color(DIVIDER_COLOR);
    let rule = right + (Screen::STRIP_GAP - DIVIDER_W) / 2.0;
    canvas.fill_rect(FRect::new(rule, top, DIVIDER_W, bottom - top))?;
    Ok(())
}

/// Draws the rule dividing [the every column](Shown::every) from the player's own columns, down
/// the gap between `every`'s keys and `beside`'s, in the same ink as [the drum strip's
/// divider](draw_strip_divider). A gap too narrow for the rule is left as it is.
fn draw_every_divider(
    canvas: &mut WindowCanvas,
    every: &Keyboard,
    beside: &Keyboard,
    top: f32,
    bottom: f32,
) -> Result<(), sdl3::Error> {
    let (Some(last), Some(first)) = (
        every.span(every.range().last),
        beside.span(beside.range().first),
    ) else {
        return Ok(());
    };
    let right = last.x + last.w;
    let gap = first.x - right;
    if gap < DIVIDER_W {
        return Ok(());
    }
    canvas.set_draw_color(DIVIDER_COLOR);
    canvas.fill_rect(FRect::new(
        right + (gap - DIVIDER_W) / 2.0,
        top,
        DIVIDER_W,
        bottom - top,
    ))
}

/// The ink of the rules dividing one area of the stage from another: the drum strip's, the every
/// column's, and the grid's.
const DIVIDER_COLOR: Color = Color::RGB(140, 140, 160);

/// How thick the drum strip's divider rule is, in pixels.
const DIVIDER_W: f32 = 2.0;

/// How thick the rule dividing [the grid](Shown::every_grid) of all parts from the columns played
/// is, in pixels: thicker than the rest, since it splits the stage in two and has to be seen at a
/// glance. It fits inside the [`Screen::GRID_SPLIT`] trench it is drawn in, with room to spare
/// on either side.
const GRID_DIVIDER_W: f32 = 4.0;

/// Whether `part` is silent as switched: muted, or not soloed while another part is. `None`, the
/// notes in no part, is never muted and is silent during any solo, as the player has it.
fn silent(part: Option<usize>, shown: Shown) -> bool {
    let on = |of: &[bool]| part.and_then(|p| of.get(p).copied()).unwrap_or(false);
    on(shown.muted) || shown.solo.contains(&true) && !on(shown.solo)
}

/// What the drum pads show: the lanes lit by a hit, the drum keys held on a MIDI instrument, the
/// lanes silent and the lanes soloed.
struct Pads<'a> {
    lit: &'a Lit,
    held: u128,
    muted: [bool; DrumLane::ALL.len()],
    solo: [bool; DrumLane::ALL.len()],
    /// Whether the lanes' colors are softened, as their hits are.
    soft: bool,
}

/// [The grid's row of drum pads](Screen::grid_pads) across `row`: a band one line of text tall, a
/// pad per drum, each in a dark shade of its own color until a hit lights it. A pad says which
/// drum it is by its name, where the name reads across it at [`GRID_PAD_NAME`] of its size or
/// better, and by the drum's picture where it does not. A silenced drum's pad is darker still,
/// and a soloed one is framed in the parts list's Solo color.
fn draw_grid_pads(
    canvas: &mut WindowCanvas,
    text: &Text,
    words: &Catalog,
    strip: DrumStrip,
    row: FRect,
    pads: Pads,
) -> Result<(), sdl3::Error> {
    let small = text.small();
    // One answer for the whole row, so the pads read alike: names only where every name fits.
    let widest = (0..strip.slots())
        .map(|slot| small.width(&strip.slot_name(slot, words)))
        .fold(0.0, f32::max);
    let scale = shrink_to_fit(widest, strip.lane_w - 8.0);
    let named = scale >= GRID_PAD_NAME;
    // The drum keys held on a MIDI instrument's drum channel.
    let mut held_slots = [false; view::DrumSound::ALL.len()];
    for key in (0..128u8).filter(|key| pads.held & (1u128 << key) != 0) {
        held_slots[strip.slot_of_key(key)] = true;
    }
    for (slot, held) in held_slots.into_iter().enumerate().take(strip.slots()) {
        let lane = strip.slot_lane(slot);
        let rect = FRect::new(strip.slot_x(slot), row.y, strip.lane_w, row.h);
        let muted = pads.muted[lane as usize];
        let color = crate::color::soften(lane.color(), pads.soft);
        // Unlit, the pad is its drum's own color held right down, so the row still reads as the
        // kit laid out in order; a hit lights it in the color the lanes use.
        let fill = pads.lit.lanes[slot].unwrap_or(shade(color, if muted { 0.12 } else { 0.22 }));
        canvas.set_draw_color(rgb(fill));
        canvas.fill_rect(rect)?;
        canvas.set_draw_color(Color::RGB(20, 20, 26));
        canvas.draw_rect(rect)?;
        let ink = match (pads.lit.lanes[slot], muted) {
            (Some(_), _) => text_on(fill),
            (None, true) => shade(color, 0.5),
            (None, false) => tint(color, 0.45),
        };
        if named {
            let name = &*strip.slot_name(slot, words);
            let w = small.width(name) * scale;
            let x = rect.x + (rect.w - w) / 2.0;
            let y = rect.y + (rect.h - small.line_height() * scale) / 2.0;
            small.draw_scaled(canvas, name, x, y, rgb(ink), scale)?;
        } else {
            let side = (rect.h - 4.0).min(rect.w - 4.0);
            let room = FRect::new(
                rect.x + (rect.w - side) / 2.0,
                rect.y + (rect.h - side) / 2.0,
                side,
                side,
            );
            pictures::draw(canvas, room, lane, ink, fill)?;
        }
        if held {
            draw_held(canvas, rect, fill)?;
        }
        if pads.solo[lane as usize] {
            canvas.set_draw_color(Color::RGB(110, 190, 250));
            for inset in [1.0, 2.0] {
                let w = rect.w - 2.0 * inset;
                let frame = FRect::new(rect.x + inset, rect.y + inset, w, rect.h - 2.0 * inset);
                canvas.draw_rect(frame)?;
            }
        }
    }
    Ok(())
}

/// The least of its size a name may be drawn at in [the grid's row of drum pads](Screen::grid_pads)
/// before the pads show the drums' pictures instead.
const GRID_PAD_NAME: f32 = 0.8;

/// The drum lanes' pads under the line notes reach, each labeled with its drum and lit in the
/// color of a hit; a silent lane's pad is dark, its stripe and picture dimmed, and a soloed one is
/// framed in the parts list's Solo color.
fn draw_pads(
    canvas: &mut WindowCanvas,
    text: &Text,
    words: &Catalog,
    strip: DrumStrip,
    y: f32,
    h: f32,
    pads: Pads,
) -> Result<(), sdl3::Error> {
    let small = text.small();
    let sideways = sideways_labels(small, words, strip, h);
    // The lanes of the drum keys held on a MIDI instrument's drum channel.
    let mut held_slots = [false; view::DrumSound::ALL.len()];
    for key in (0..128u8).filter(|key| pads.held & (1u128 << key) != 0) {
        held_slots[strip.slot_of_key(key)] = true;
    }
    for (slot, held) in held_slots.into_iter().enumerate().take(strip.slots()) {
        let lane = strip.slot_lane(slot);
        let rect = FRect::new(strip.slot_x(slot), y, strip.lane_w, h);
        let muted = pads.muted[lane as usize];
        let lit = pads.lit.lanes[slot];
        let fill = lit.unwrap_or(if muted { (26, 26, 32) } else { (48, 48, 58) });
        let color = crate::color::soften(lane.color(), pads.soft);
        let stripe = if muted { shade(color, 0.35) } else { color };
        canvas.set_draw_color(rgb(fill));
        canvas.fill_rect(rect)?;
        canvas.set_draw_color(Color::RGB(20, 20, 26));
        canvas.draw_rect(rect)?;
        // A stripe of the lane's color along the top, so an unlit pad still says which it is.
        canvas.set_draw_color(rgb(stripe));
        canvas.fill_rect(FRect::new(rect.x + 1.0, y, rect.w - 2.0, 4.0))?;
        let label = match (lit, muted) {
            (Some(_), _) => text_on(fill),
            (None, true) => (95, 95, 105),
            (None, false) => (190, 190, 200),
        };
        let name = &*strip.slot_name(slot, words);
        let w = small.width(name);
        let label_y = if let Some(scale) = sideways {
            // Turned to read upward, centered across the lane, ending above the pad's foot.
            let x = rect.x + (rect.w - small.line_height() * scale) / 2.0;
            let label_y = y + h - w * scale - 6.0;
            small.draw_sideways(canvas, name, x, label_y, rgb(label), scale)?;
            label_y
        } else {
            let scale = shrink_to_fit(w, rect.w - 4.0);
            let x = rect.x + (rect.w - w * scale) / 2.0;
            let label_y = y + h - small.line_height() * scale - 6.0;
            small.draw_scaled(canvas, name, x, label_y, rgb(label), scale)?;
            label_y
        };
        // The drum's picture between the stripe and the name: in the lane's color on an unlit
        // pad, lighter than the hit's color on a lit one.
        let (picture, ink) = match lit {
            Some(fill) => (tint(fill, 0.55), shade(fill, 0.3)),
            None => (stripe, (20, 20, 26)),
        };
        let room = FRect::new(rect.x + 4.0, y + 8.0, rect.w - 8.0, label_y - y - 12.0);
        pictures::draw(canvas, room, lane, picture, ink)?;
        if held {
            draw_held(canvas, rect, fill)?;
        }
        if pads.solo[lane as usize] {
            canvas.set_draw_color(Color::RGB(110, 190, 250));
            for inset in [1.0, 2.0, 3.0] {
                let w = rect.w - 2.0 * inset;
                let frame = FRect::new(rect.x + inset, rect.y + inset, w, rect.h - 2.0 * inset);
                canvas.draw_rect(frame)?;
            }
        }
    }
    Ok(())
}

/// The scale the pads' names are drawn turned sideways at, when `strip`'s lanes would shrink the
/// widest of them below [`SIDEWAYS_BELOW`] its size across and the font can turn; `None` draws
/// them across. Turned, every name takes one scale, so the longest fits in at most half a pad
/// `pad_h` high and a line fits across the lane.
fn sideways_labels(small: &Text, words: &Catalog, strip: DrumStrip, pad_h: f32) -> Option<f32> {
    let lane_w = strip.lane_w;
    let widest = (0..strip.slots())
        .map(|slot| small.width(&strip.slot_name(slot, words)))
        .fold(0.0, f32::max);
    let across = shrink_to_fit(widest, lane_w - 4.0);
    if across >= SIDEWAYS_BELOW || !small.turns() {
        return None;
    }
    let along = shrink_to_fit(widest, pad_h * 0.5);
    let thick = shrink_to_fit(small.line_height(), lane_w - 4.0);
    Some(along.min(thick))
}

/// How far a pad's name may shrink across its lane before it is turned sideways instead.
const SIDEWAYS_BELOW: f32 = 0.8;

/// How much lines `widest` pixels wide are shrunk to fit `room`: never grown.
fn shrink_to_fit(widest: f32, room: f32) -> f32 {
    if widest > room && widest > 0.0 {
        (room / widest).max(0.1)
    } else {
        1.0
    }
}

/// Auto-fit's next change of keys on a column, falling with the notes toward the keyboard: a line
/// across the column at the moment it comes, the keys it drops shaded from the top down to it, and
/// at each end that moves, an arrow pointing outward where keys come in, inward where they go.
fn draw_fit_change(
    canvas: &mut WindowCanvas,
    frame: &Frame,
    change: Change,
) -> Result<(), sdl3::Error> {
    let keyboard = frame.keyboard;
    let (left, right) = keyboard.edges();
    let y = frame.y_of(change.at_us);
    let (from, to) = (change.from, change.to);
    let mark = Color::RGB(120, 175, 240);

    canvas.set_blend_mode(BlendMode::Blend);
    canvas.set_draw_color(Color::RGBA(0, 0, 0, 120));
    let shade_from_top = |canvas: &mut WindowCanvas, x0: f32, x1: f32| {
        canvas.fill_rect(FRect::new(x0, frame.top, (x1 - x0).max(0.0), y - frame.top))
    };
    if to.first > from.first
        && let Some(span) = keyboard.span(to.first)
    {
        shade_from_top(canvas, left, span.x)?;
    }
    if to.last < from.last
        && let Some(span) = keyboard.span(to.last)
    {
        shade_from_top(canvas, span.x + span.w, right)?;
    }
    canvas.set_blend_mode(BlendMode::None);

    canvas.set_draw_color(mark);
    canvas.fill_rect(FRect::new(left, y - 1.0, right - left, 2.0))?;
    let arrow_y = y - ARROW - 5.0;
    for (way, inner_x, inward) in fit_arrow_ends(frame, change) {
        // Two chevrons from the end inward, their points the way the end moves.
        for n in 0..2u8 {
            let base = inner_x + inward * (f32::from(n) * (ARROW + 3.0) + ARROW / 2.0);
            draw_chevron(canvas, (base, arrow_y), way, ARROW)?;
        }
    }
    Ok(())
}

/// The size of [`draw_fit_change`]'s chevrons, from point to arms.
const ARROW: f32 = 9.0;

/// The ends of `frame`'s column that `change` moves, as [`draw_fit_change`] marks them: the way
/// each goes (-1 left, 1 right), where its arrows start, and which way is inward from it.
fn fit_arrow_ends(frame: &Frame, change: Change) -> impl Iterator<Item = (f32, f32, f32)> {
    let (left, right) = frame.keyboard.edges();
    let (from, to) = (change.from, change.to);
    // -1 points left, 1 right, 0 leaves the end as it is.
    let left_way = f32::from(i8::from(to.first > from.first) - i8::from(to.first < from.first));
    let right_way = f32::from(i8::from(to.last > from.last) - i8::from(to.last < from.last));
    [(left_way, left + 6.0, 1.0), (right_way, right - 6.0, -1.0)]
        .into_iter()
        .filter(|(way, _, _)| *way != 0.0)
}

/// A chevron centered on `center`, `size` pixels from its point to its arms, its point toward
/// `way`: -1 left, 1 right; three pixels thick.
fn draw_chevron(
    canvas: &mut WindowCanvas,
    (x, y): (f32, f32),
    way: f32,
    size: f32,
) -> Result<(), sdl3::Error> {
    let half = size / 2.0;
    for d in [-1.0, 0.0, 1.0] {
        let tip = FPoint::new(x + way * half + d, y);
        let arm = x - way * half + d;
        canvas.draw_line(FPoint::new(arm, y - size), tip)?;
        canvas.draw_line(tip, FPoint::new(arm, y + size))?;
    }
    Ok(())
}

/// The loop's A and B, as lines across the falling area at their moment, labeled at the left.
fn draw_loop_marks(
    canvas: &mut WindowCanvas,
    frame: &Frame,
    marks: [Option<u64>; 2],
    width: f32,
) -> Result<(), sdl3::Error> {
    let until = frame.now_us + frame.lookahead_us;
    for (mark, label) in marks.into_iter().zip(["A", "B"]) {
        let Some(at) = mark.filter(|at| (frame.now_us..=until).contains(at)) else {
            continue;
        };
        let y = frame.y_of(at);
        canvas.set_draw_color(Color::RGB(255, 220, 120));
        canvas.fill_rect(FRect::new(0.0, y - 1.0, width, 2.0))?;
        crate::ui::draw_debug_text_scaled(canvas, label, 8.0, y - 20.0, 2.0)?;
    }
    Ok(())
}

/// Notes falling, as [`Screen::sort_notes`] sorts them: one list per part and then one for notes
/// in no part, and of each note whether it starts a run of its key.
struct Falling {
    notes: Vec<Vec<Note>>,
    starts: Vec<Vec<bool>>,
}

impl Falling {
    /// `lists` empty lists.
    fn new(lists: usize) -> Self {
        Self {
            notes: vec![Vec::new(); lists],
            starts: vec![Vec::new(); lists],
        }
    }

    /// Adds `note`, which starts a run or not by `starts`, to the list `list`.
    fn push(&mut self, list: usize, note: Note, starts: bool) {
        self.notes[list].push(note);
        self.starts[list].push(starts);
    }
}

#[cfg(test)]
mod tests {

    /// The parts list is ordered by [`pm_song::family_order`] and each part's picture and
    /// color come from [`PartKind`]. If the two folded the programs differently a list would show
    /// one picture, then another, then the first again, which is what GM's own order does by
    /// putting the chromatic percussion between the pianos and the organs.
    #[test]
    fn the_parts_list_order_and_the_kinds_fold_the_programs_alike() {
        let programs: Vec<Option<u8>> = (0..=127u8).map(Some).chain([None]).collect();
        for &a in &programs {
            for &b in &programs {
                assert_eq!(
                    PartKind::of_program(a) == PartKind::of_program(b),
                    pm_song::family_order(a) == pm_song::family_order(b),
                    "{a:?} and {b:?} are one kind to the list but not to the colors"
                );
            }
        }
    }

    use super::*;

    impl Screen {
        /// [`Screen::drum_strip`] with the kinds of `shown`'s columns.
        fn drum_strip_of(
            &self,
            text: &Text,
            words: &Catalog,
            shown: Shown,
            width: f32,
        ) -> Option<DrumStrip> {
            let kinds = self.column_kinds(&shown);
            self.drum_strip(text, words, shown, &kinds, width)
        }

        /// [`Screen::sort_notes`] with the kinds of `shown`'s columns.
        fn sort_notes_of(&self, shown: Shown, now_us: u64) -> [Falling; 3] {
            let kinds = self.column_kinds(&shown);
            self.sort_notes(shown, &kinds, now_us, 0)
        }
    }

    #[test]
    fn with_the_hit_line_notes_sound_at_the_line_and_fall_on_to_the_keys() {
        let keyboard = Keyboard::within(
            KeyRange {
                first: 48,
                last: 72,
            },
            0.0,
            300.0,
        );
        // The line at 400, the keys at 500: a lookahead of 1 s above, 250 ms below.
        let frame = Frame {
            keyboard: &keyboard,
            top: 0.0,
            hit_y: 500.0,
            line_y: 400.0,
            now_us: 1_000_000,
            lookahead_us: 1_000_000,
            drums: None,
            muted_lanes: [false; DrumLane::ALL.len()],
            names: true,
            repeated_names: true,
            chord_labels: &[],
        };
        assert_eq!(frame.past_us(), 250_000);
        assert_eq!(frame.y_of(1_000_000), 400.0, "now is at the line");
        assert_eq!(
            frame.y_of(1_500_000),
            200.0,
            "the future above it, as before"
        );
        assert_eq!(frame.y_of(900_000), 440.0, "the past below it");
        assert_eq!(frame.y_of(0), 500.0, "and no lower than the keys");
        let note = |start_us, end_us| Note {
            start_us,
            end_us,
            key: 60,
            velocity: 100,
            channel: 0,
            track: 0,
            drums: false,
        };
        // Ended 100 ms ago: still falling between the line and the keys. Ended 300 ms ago: gone.
        let notes = [note(800_000, 900_000), note(500_000, 700_000)];
        let boxes: Vec<FRect> = pass_boxes(&frame, &notes, Keys::White).collect();
        assert_eq!(boxes.len(), 1);
        assert_eq!((boxes[0].y, boxes[0].y + boxes[0].h), (440.0, 480.0));
        // Without the line, the first has gone too.
        let plain = Frame {
            line_y: 500.0,
            ..frame
        };
        assert_eq!(plain.past_us(), 0);
        assert_eq!(pass_boxes(&plain, &notes, Keys::White).count(), 0);
    }

    #[test]
    fn the_hit_line_leaves_the_boxes_of_the_grid_alone() {
        let screen = Screen::default();
        // A 3 s lookahead and 650 of fall: the 250 ms gap is 50 of it.
        let fall = (0.0, 650.0);
        assert_eq!(screen.line_y(true, Inside::Stage, fall), 600.0);
        assert_eq!(screen.line_y(true, Inside::Row, fall), 600.0);
        assert_eq!(screen.line_y(false, Inside::Stage, fall), 650.0);
        let label = ColumnLabel {
            chip: "Keys".to_string(),
            name: "",
            typing: false,
            color: Screen::EVERY_COLOR,
            icons: &[],
            side: 10.0,
        };
        assert_eq!(
            screen.line_y(true, Inside::Box(&label), fall),
            650.0,
            "a box of the grid keeps its notes falling to its keys"
        );
    }

    #[test]
    fn a_click_on_a_note_finds_the_part_drawn_on_top() {
        let keyboard = Keyboard::within(
            KeyRange {
                first: 48,
                last: 72,
            },
            0.0,
            300.0,
        );
        let frame = Frame {
            keyboard: &keyboard,
            top: 0.0,
            hit_y: 500.0,
            line_y: 500.0,
            now_us: 0,
            lookahead_us: 1_000,
            drums: None,
            muted_lanes: [false; DrumLane::ALL.len()],
            names: true,
            repeated_names: true,
            chord_labels: &[],
        };
        let note = |key, start_us, end_us| Note {
            start_us,
            end_us,
            key,
            velocity: 100,
            channel: 0,
            track: 0,
            drums: false,
        };
        // C and C# from 200 to 600 us: from y 400 to y 0 (cut at the top). An ended note is gone.
        let notes = [note(60, 200, 600), note(61, 200, 600), note(62, 0, 0)];
        let white: Vec<FRect> = pass_boxes(&frame, &notes, Keys::White).collect();
        let black: Vec<FRect> = pass_boxes(&frame, &notes, Keys::Black).collect();
        assert_eq!((white.len(), black.len()), (1, 1));
        let (c, c_sharp) = (white[0], black[0]);
        // The spots in the order drawn: part 1's C, then part 0's C#, black over white.
        let screen = Screen::default();
        *screen.note_spots.borrow_mut() = vec![(c, 1), (c_sharp, 0)];
        *screen.icon_spots.borrow_mut() = vec![(FRect::new(5.0, 5.0, 10.0, 10.0), 2)];
        assert_eq!(
            screen.icon_hit(9.0, 9.0),
            Some(2),
            "a part's picture picks it"
        );
        assert_eq!(screen.icon_hit(30.0, 9.0), None);
        let middle = |r: FRect| (r.x + r.w / 2.0, r.y + r.h / 2.0);
        let (x, y) = middle(c);
        assert_eq!(screen.column_note_hit(x, y), Some(1), "the C");
        // Where the C# covers the C, it is on top.
        let (x, y) = (c_sharp.x + 1.0, middle(c_sharp).1);
        assert!(x >= c.x && x < c.x + c.w, "the keys overlap there");
        assert_eq!(screen.column_note_hit(x, y), Some(0), "the C#");
        assert_eq!(screen.column_note_hit(x, 450.0), None, "under the notes");
        // A finger near a note picks it; one on it still picks the note it is on.
        let near = |x, y| screen.column_note_hit_near(x, y, 12.0);
        let (x, y) = middle(c);
        assert_eq!(near(x, y), Some(1), "on the C");
        assert_eq!(near(c.x - 6.0, y), Some(1), "just left of the C");
        assert_eq!(near(x, c.y + c.h + 6.0), Some(1), "just under the C");
        assert_eq!(
            near(c_sharp.x - 2.0, middle(c_sharp).1),
            Some(1),
            "a note under the finger wins over the C# beside it",
        );
        assert_eq!(near(x, 450.0), None, "well under the notes");
        assert_eq!(
            screen.column_note_hit_near(c.x - 6.0, y, 0.0),
            None,
            "a pointer takes no slop",
        );
    }
    use pm_song::DRUM_CHANNEL;

    /// The English catalog, which the layouts in these tests are measured in.
    fn english() -> &'static Catalog {
        crate::words::messages(pm_locale::Locale::English)
    }

    #[test]
    fn black_key_notes_of_every_part_are_drawn_after_the_white_key_notes_of_their_layer() {
        let order: Vec<_> = draw_order(2, 2).collect();
        assert_eq!(
            order,
            [
                (0, Keys::White, 0),
                (0, Keys::White, 1),
                (0, Keys::Black, 0),
                (0, Keys::Black, 1),
                (1, Keys::White, 0),
                (1, Keys::White, 1),
                (1, Keys::Black, 0),
                (1, Keys::Black, 1),
            ]
        );
    }

    #[test]
    fn a_drum_part_beside_a_melody_and_the_lyrics_on_a_taken_column_miss_their_column() {
        let song = Song {
            notes: vec![note(60, 0), note(36, DRUM_CHANNEL)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let drums = usize::from(parts.note_part[1]);
        let melody = usize::from(parts.note_part[0]);
        let line = |played: bool, column: u8| PartLine {
            name: String::new(),
            key: None,
            played,
            muted: false,
            solo: false,
            column,
            off_column: false,
            color: None,
            icon_color: (200, 200, 212),
            sounding: None,
            sings: false,
            kind: PartKind::Keys,
        };
        // Both played on the first column: the drums fall in the strip, not on the column.
        let mut lines = vec![line(true, 0); 2];
        assert!(screen.off_column(&lines, drums), "the drums miss it");
        assert!(!screen.off_column(&lines, melody), "the melody has it");
        // The drums alone on the second: the column is theirs.
        lines[drums].column = 1;
        assert!(!screen.off_column(&lines, drums));
        // Not played: no column to miss.
        lines[drums] = line(false, 0);
        assert!(!screen.off_column(&lines, drums));
        // The lyrics: theirs while no part played falls there.
        let lines = vec![line(true, 0), line(false, 1)];
        assert!(Screen::lyrics_off_column(&lines, 0), "a part played has it");
        assert!(!Screen::lyrics_off_column(&lines, 1), "nobody plays there");
        let none = vec![line(false, 0), line(false, 1)];
        assert!(
            !Screen::lyrics_off_column(&none, 1),
            "with no part played every column is theirs for the taking"
        );
    }

    #[test]
    fn the_drum_strip_shows_with_drums_beside_a_melody_or_always_when_asked() {
        // A melody and the drums, each on a column of its own, or both on the first.
        let song = Song {
            notes: vec![note(60, 0), note(36, DRUM_CHANNEL)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let drums = usize::from(parts.note_part[1]);
        let melody = usize::from(parts.note_part[0]);
        let mut apart = [0u8; 2];
        apart[drums] = 1;
        let strip = |played: [bool; 2], column: &[u8], drums_always: bool| {
            let mut on = [false; 2];
            on[melody] = played[0];
            on[drums] = played[1];
            let shown = Shown {
                drums_always,
                ..kept_shown(&song, &parts, &on, column, 2, false)
            };
            screen
                .drum_strip_of(&Text::debug(), english(), shown, 1280.0)
                .is_some()
        };
        let together = [0u8; 2];
        assert!(!strip([false, false], &together, true), "nothing played");
        assert!(
            strip([true, true], &together, false),
            "drums beside the melody"
        );
        assert!(!strip([true, false], &together, false), "the melody alone");
        assert!(
            strip([true, false], &together, true),
            "the melody, drums always"
        );
        // The drums on a column of their own have lanes there: no strip beside the keys.
        assert!(
            !strip([true, true], &apart, false),
            "drums on their own column"
        );
        assert!(!strip([false, true], &together, false), "the drums alone");
    }

    #[test]
    fn the_held_mark_stands_out_on_every_key_color() {
        let luma =
            |(r, g, b): Rgb| 0.299 * f32::from(r) + 0.587 * f32::from(g) + 0.114 * f32::from(b);
        let fills = [(235, 235, 230), (20, 20, 24)]
            .into_iter()
            .chain((0..128).map(crate::color::pitch_class));
        for fill in fills {
            let mark = held_mark(fill);
            assert!(
                (luma(mark) - luma(fill)).abs() > 90.0,
                "{fill:?} against {mark:?}"
            );
        }
    }

    fn overlay(parts: usize) -> Overlay {
        Overlay {
            parts: (0..parts)
                .map(|i| PartLine {
                    name: format!("Electric Grand Piano {i}"),
                    key: None,
                    played: false,
                    muted: false,
                    solo: false,
                    column: 0,
                    off_column: false,
                    color: None,
                    icon_color: (200, 200, 212),
                    sounding: None,
                    sings: false,
                    kind: PartKind::Keys,
                })
                .collect(),
            ..Overlay::default()
        }
    }

    #[test]
    fn a_box_of_the_grid_keeps_shorter_keys_than_a_stage_so_more_of_it_is_falling_notes() {
        for height in [120.0, 200.0, 400.0, 700.0, 1200.0] {
            let keys = Screen::grid_keys_h(height);
            assert!(
                keys < Screen::keys_h(height),
                "a box {height} tall: {keys} against a stage's {}",
                Screen::keys_h(height)
            );
            assert!(
                height - keys > height - Screen::keys_h(height),
                "the room left over is the falling area's"
            );
            // However short the keys, a white key stays wide enough that the box does not call
            // itself too narrow to read on account of them.
            assert!(
                Screen::max_white(keys) >= NARROW_WHITE,
                "a box {height} tall caps a white key at {}",
                Screen::max_white(keys)
            );
        }
    }

    #[test]
    fn a_small_box_of_the_grid_gives_up_its_keys_rather_than_its_falling_notes() {
        // A roomy box keeps the comfortable keyboard: the share decides, not the floor.
        assert_eq!(Screen::grid_keys_h(600.0), 72.0);
        assert_eq!(Screen::grid_keys_h(300.0), 36.0);
        // Tighter, the keys are lifted toward a keyboard that reads, but never past
        // `GRID_KEYS_LIFT` of the box, so most of even a small box is notes coming down.
        for height in [180.0, 140.0, 100.0] {
            let keys = Screen::grid_keys_h(height);
            assert!(
                keys < Screen::GRID_KEYS_WANT,
                "a box {height} tall shrinks its keys: {keys}"
            );
            assert!(
                keys <= height * Screen::GRID_KEYS_LIFT + 0.01,
                "a box {height} tall spends {keys} on keys"
            );
            assert!(
                keys > Screen::GRID_KEYS_MIN,
                "they are still a keyboard, not the bare strip"
            );
        }
        // Whatever the box, the keys never vanish, and never grow back.
        for height in [60.0, 40.0, 10.0] {
            assert_eq!(Screen::grid_keys_h(height), Screen::GRID_KEYS_MIN);
        }
    }

    #[test]
    fn a_column_is_too_narrow_below_its_white_key_floor() {
        let whites = f32::from(KeyRange::PIANO.white_keys());
        let column = |white: f32| Keyboard::new(KeyRange::PIANO, whites * white);
        assert!(too_narrow(&column(NARROW_WHITE - 1.0)));
        assert!(!too_narrow(&column(NARROW_WHITE)));
        assert!(!too_narrow(&column(Screen::COMFORT_WHITE)));
    }

    #[test]
    fn programs_fold_into_broad_kinds() {
        use PartKind::*;
        let kind = |p| PartKind::of_program(Some(p));
        assert_eq!(
            PartKind::of_program(None),
            Drums,
            "a part with no program is drums"
        );
        let cases = [
            (0, Keys, "Acoustic Grand Piano"),
            (19, Keys, "Church Organ"),
            (11, Mallets, "Vibraphone"),
            (25, Guitar, "Acoustic Guitar (steel)"),
            (105, Guitar, "Banjo"),
            (33, Bass, "Electric Bass (finger)"),
            (48, Strings, "String Ensemble 1"),
            (110, Strings, "Fiddle"),
            (52, Voice, "Choir Aahs"),
            (85, Voice, "Lead 6 (voice)"),
            (56, Brass, "Trumpet"),
            (65, Winds, "Alto Sax"),
            (73, Winds, "Flute"),
            (81, Synth, "Lead 2 (sawtooth)"),
            (88, Synth, "Pad 1 (new age)"),
            (116, Drums, "Taiko Drum"),
            (55, Effects, "Orchestra Hit"),
            (120, Effects, "Guitar Fret Noise"),
        ];
        for (program, expected, name) in cases {
            assert_eq!(kind(program), expected, "{name}");
        }
    }

    #[test]
    fn a_click_on_a_drum_pad_finds_its_lane() {
        let song = Song {
            notes: vec![pm_song::Note {
                start_us: 0,
                end_us: 100_000,
                key: 36,
                velocity: 100,
                channel: DRUM_CHANNEL,
                track: 0,
                drums: true,
            }],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let text = Text::debug();
        let off = vec![false; parts.parts.len()];
        let played = vec![true; parts.parts.len()];
        let shown = Shown {
            song: &song,
            parts: &parts,
            played: &played,
            column: &[],
            columns: 1,
            note_names: true,
            repeated_names: true,
            muted: &off,
            solo: &off,
            loop_marks: [None; 2],
            transpose: 0,
            lyrics: None,
            roll_chords: RollChords::Off,
            beat_lines: false,
            hit_line: false,
            every_grid: false,
            grid_speed: false,
            row_columns: 0,
            last_chord: false,
            played_chord: None,
            scheme: Scheme::default(),
            soft_colors: false,
            note_strength: false,
            held: 0,
            held_drums: 0,
            drums_always: false,
            narrow_lanes: false,
            auto_fit: false,
            every: false,
            muted_lanes: [false; DrumLane::ALL.len()],
            solo_lanes: [false; DrumLane::ALL.len()],
            spotlight: None,
            lyrics_column: None,
        };
        let size = (1280.0, 720.0);
        let stage = screen.stage(&text, english(), shown, size, 0);
        assert_eq!(stage.kinds, [ColumnKind::Drums]);
        let strip = stage.drums(0).expect("drum lanes");
        let pad_y = size.1 - 10.0;
        let hit = |x, y| screen.pad_hit(&text, size, &Overlay::default(), shown, 0, (x, y));
        // The drums alone: a lane per sound across the width, and a pad finds its drum.
        assert!(strip.detailed && strip.width() == size.0, "{strip:?}");
        for slot in 0..strip.slots() {
            let x = strip.slot_x(slot) + strip.lane_w / 2.0;
            assert_eq!(hit(x, pad_y), Some(strip.slot_lane(slot)));
        }
        let x = strip.slot_x(0) + 2.0;
        assert_eq!(hit(x, 200.0), None, "above the pads, in the falling area");
        assert_eq!(hit(strip.width() + 2.0, pad_y), None, "past the strip");
    }

    #[test]
    fn only_the_parts_that_sound_light_their_notes() {
        let song = Song::default();
        let parts = Parts::automatic(&song);
        let off = [false; 3];
        let shown = |muted: &'static [bool], solo: &'static [bool]| Shown {
            song: &song,
            parts: &parts,
            played: &off,
            column: &[],
            columns: 1,
            note_names: true,
            repeated_names: true,
            muted,
            solo,
            loop_marks: [None; 2],
            transpose: 0,
            lyrics: None,
            roll_chords: RollChords::Off,
            beat_lines: false,
            hit_line: false,
            every_grid: false,
            grid_speed: false,
            row_columns: 0,
            last_chord: false,
            played_chord: None,
            scheme: Scheme::default(),
            soft_colors: false,
            note_strength: false,
            held: 0,
            held_drums: 0,
            drums_always: false,
            narrow_lanes: false,
            auto_fit: false,
            every: false,
            muted_lanes: [false; DrumLane::ALL.len()],
            solo_lanes: [false; DrumLane::ALL.len()],
            spotlight: None,
            lyrics_column: None,
        };
        let plain = shown(&[false; 3], &[false; 3]);
        assert!(!silent(Some(0), plain) && !silent(None, plain));
        let muted = shown(&[false, true, false], &[false; 3]);
        assert!(silent(Some(1), muted) && !silent(Some(0), muted));
        assert!(!silent(None, muted), "notes in no part are never muted");
        let soloed = shown(&[false; 3], &[false, false, true]);
        assert!(!silent(Some(2), soloed));
        assert!(silent(Some(0), soloed) && silent(None, soloed));
        let both = shown(&[false, false, true], &[false, false, true]);
        assert!(
            silent(Some(2), both),
            "a muted part stays silent when soloed"
        );
    }

    fn note(key: u8, channel: u8) -> pm_song::Note {
        pm_song::Note {
            start_us: 0,
            end_us: 100_000,
            key,
            velocity: 100,
            channel,
            track: 0,
            drums: channel == DRUM_CHANNEL,
        }
    }

    #[test]
    fn a_part_on_another_column_takes_only_the_keys_it_plays() {
        // A bass on channel 0 low down, and a busy part on channel 1 in one octave.
        let song = Song {
            notes: vec![note(36, 0), note(48, 0), note(64, 1), note(69, 1)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let one = Place {
            columns: &[],
            count: 1,
            every: false,
        };
        assert_eq!(
            screen.column_ranges(&[true, true], one),
            [KeyRange::around(36, 69)],
            "one column for the whole song"
        );
        let two = |columns| Place {
            columns,
            count: 2,
            every: false,
        };
        assert_eq!(
            screen.column_ranges(&[true, true], two(&[0, 1])),
            [
                KeyRange {
                    first: 36,
                    last: 60
                },
                KeyRange {
                    first: 60,
                    last: 72
                }
            ],
            "each column only the keys of its own parts"
        );
        assert_eq!(
            screen.column_ranges(&[true, true], two(&[1, 1])),
            [Screen::EMPTY_COLUMN, KeyRange::fitting(36, 69)],
            "all on the second: the first is empty, an octave"
        );
        let three = Place {
            columns: &[2, 0],
            count: 3,
            every: false,
        };
        assert_eq!(
            screen.column_ranges(&[true, true], three),
            [
                KeyRange::fitting(64, 69),
                Screen::EMPTY_COLUMN,
                KeyRange::fitting(36, 48)
            ],
            "three columns, the middle one empty"
        );
        // Transposed, a column follows the keys the notes sound on.
        let screen = Screen::for_song(&song, &parts, 5);
        assert_eq!(
            screen.column_ranges(&[true, true], two(&[0, 1]))[1],
            KeyRange {
                first: 60,
                last: 84
            }
        );
    }

    #[test]
    fn the_every_column_shows_every_part_left_of_the_parts_own_columns() {
        // A bass on channel 0 low down, and a part on channel 1 in one octave.
        let song = Song {
            notes: vec![
                note(36, 0),
                note(48, 0),
                note(64, 1),
                note(69, 1),
                note(38, DRUM_CHANNEL),
            ],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let drums = usize::from(parts.note_part[4]);
        let mut played = vec![false; parts.parts.len()];
        played[usize::from(parts.note_part[0])] = true;
        let mut column = vec![0; parts.parts.len()];
        column[usize::from(parts.note_part[0])] = 1;
        let off = vec![false; parts.parts.len()];
        let shown = Shown {
            song: &song,
            parts: &parts,
            played: &played,
            column: &column,
            columns: 2,
            every: true,
            note_names: false,
            repeated_names: true,
            muted: &off,
            solo: &off,
            loop_marks: [None; 2],
            transpose: 0,
            lyrics: None,
            roll_chords: RollChords::Off,
            beat_lines: false,
            hit_line: false,
            every_grid: false,
            grid_speed: false,
            row_columns: 0,
            last_chord: false,
            played_chord: None,
            scheme: Scheme::default(),
            soft_colors: false,
            note_strength: false,
            held: 0,
            held_drums: 0,
            drums_always: false,
            narrow_lanes: false,
            auto_fit: false,
            muted_lanes: [false; DrumLane::ALL.len()],
            solo_lanes: [false; DrumLane::ALL.len()],
            spotlight: None,
            lyrics_column: None,
        };
        // The every column first, both parts' keys; then the parts' own columns as played: the
        // first holds the part not played, so it is empty, the second the bass.
        assert_eq!(
            screen.column_ranges(&played, Place::of(&shown)),
            [
                KeyRange::fitting(36, 69),
                Screen::EMPTY_COLUMN,
                KeyRange::fitting(36, 48)
            ]
        );
        let [guide, every, by_part] = screen.sort_notes_of(shown, 0);
        let count = |f: &Falling| f.notes.iter().map(Vec::len).sum::<usize>();
        assert_eq!(
            count(&every),
            5,
            "every note on the every column, the drums' too"
        );
        assert_eq!(count(&by_part), 2, "only the bass on its own column");
        assert_eq!(count(&guide), 0);
        assert!(by_part.notes[drums].is_empty(), "the drums fall once");
        // The drums fall, though no part with drums is played.
        assert!(
            screen
                .drum_strip_of(&Text::debug(), english(), shown, 1280.0)
                .is_some()
        );
        let without = Shown {
            every: false,
            ..shown
        };
        assert!(
            screen
                .drum_strip_of(&Text::debug(), english(), without, 1280.0)
                .is_none()
        );
        let [_, every, _] = screen.sort_notes_of(without, 0);
        assert_eq!(count(&every), 0, "no every column");
    }

    #[test]
    fn the_roll_fits_the_parts_played() {
        // A bass on channel 0 two octaves down, a melody on channel 1 within one octave.
        let song = Song {
            notes: vec![note(28, 0), note(40, 0), note(64, 1), note(76, 1)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let one = Place {
            columns: &[],
            count: 1,
            every: false,
        };
        let two = Place {
            columns: &[0, 1],
            count: 2,
            every: false,
        };
        assert_eq!(
            screen.column_ranges(&[false, false], one),
            [KeyRange::around(28, 76)],
            "no part played keeps the song's keys"
        );
        assert_eq!(
            screen.column_ranges(&[false, true], one),
            [KeyRange::around(64, 76)],
            "the melody's keys only"
        );
        assert_eq!(
            screen.column_ranges(&[true, true], one),
            [KeyRange::around(28, 76)],
            "both parts' keys"
        );
        // With two columns, each fits the parts played on it; one with none played on it is empty.
        assert_eq!(
            screen.column_ranges(&[false, true], two),
            [Screen::EMPTY_COLUMN, KeyRange::fitting(64, 76)],
        );
        assert_eq!(
            screen.column_ranges(&[true, true], two),
            [KeyRange::fitting(28, 40), KeyRange::fitting(64, 76)],
        );
        assert_eq!(
            screen.column_ranges(&[false, false], two),
            [Screen::EMPTY_COLUMN, Screen::EMPTY_COLUMN],
            "no part played leaves both columns empty"
        );
        // A part played with no melodic notes leaves the column with the song's keys.
        let drums = Song {
            notes: vec![note(28, 0), note(76, 0), note(36, DRUM_CHANNEL)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&drums);
        let screen = Screen::for_song(&drums, &parts, 0);
        let mut played = vec![false; parts.parts.len()];
        assert_ne!(
            parts.note_part[2], parts.note_part[0],
            "the drums are a part of their own"
        );
        played[usize::from(parts.note_part[2])] = true;
        assert_eq!(
            screen.column_ranges(&played, one),
            [KeyRange::around(28, 76)]
        );
    }

    #[test]
    fn with_no_part_played_nothing_falls() {
        // A bass on channel 0, a melody on channel 1, strings on channel 2, drums.
        let song = Song {
            notes: vec![
                note(28, 0),
                note(40, 0),
                note(64, 1),
                note(76, 1),
                note(50, 2),
                note(36, DRUM_CHANNEL),
            ],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        assert_eq!(parts.parts.len(), 4);
        let screen = Screen::for_song(&song, &parts, 0);
        let off: &'static [bool] = &[false; 4];
        let shown = |played: &'static [bool], drums_always: bool| Shown {
            song: &song,
            parts: &parts,
            played,
            column: &[],
            columns: 1,
            note_names: true,
            repeated_names: true,
            muted: off,
            solo: off,
            loop_marks: [None; 2],
            transpose: 0,
            lyrics: None,
            roll_chords: RollChords::Off,
            beat_lines: false,
            hit_line: false,
            every_grid: false,
            grid_speed: false,
            row_columns: 0,
            last_chord: false,
            played_chord: None,
            scheme: Scheme::default(),
            soft_colors: false,
            note_strength: false,
            held: 0,
            held_drums: 0,
            drums_always,
            narrow_lanes: false,
            auto_fit: false,
            every: false,
            muted_lanes: [false; DrumLane::ALL.len()],
            solo_lanes: [false; DrumLane::ALL.len()],
            spotlight: None,
            lyrics_column: None,
        };
        let count = |f: &Falling| f.notes.iter().map(Vec::len).sum::<usize>();
        // Nothing played: no note falls, on the columns or as a drum guide, and no drum strip.
        for drums_always in [false, true] {
            let nothing = shown(off, drums_always);
            let [guide, every, by_part] = screen.sort_notes_of(nothing, 0);
            assert_eq!(
                (count(&guide), count(&every), count(&by_part)),
                (0, 0, 0),
                "nothing played, drums always {drums_always}"
            );
            assert_eq!(
                screen.drum_strip_of(&Text::debug(), english(), nothing, 1280.0),
                None
            );
        }
        // With the lanes always shown, the drums of a part not played fall as a guide beside the
        // melody.
        let drums = usize::from(parts.note_part[5]);
        let melody = usize::from(parts.note_part[2]);
        let mut played = [false; 4];
        played[melody] = true;
        let guides = |played: &'static [bool], drums_always| {
            let [guide, _, by_part] = screen.sort_notes_of(shown(played, drums_always), 0);
            assert!(by_part.notes[drums].is_empty(), "the drums are not played");
            guide.notes[drums].len()
        };
        let played: &'static [bool] = Box::leak(Box::new(played));
        assert_eq!(guides(played, true), 1, "the melody played, drums always");
        assert_eq!(guides(played, false), 0, "only with the lanes always shown");
    }

    #[test]
    fn the_drum_lanes_narrow_when_the_keys_need_the_room() {
        let lane_with = |notes: Vec<pm_song::Note>,
                         column: &[u8],
                         width: f32,
                         note_names: bool,
                         play_all: bool| {
            let song = Song {
                notes,
                duration_us: 100_000,
                ..Song::default()
            };
            let parts = Parts::automatic(&song);
            let screen = Screen::for_song(&song, &parts, 0);
            // Every part played, or only those without drums: the lanes take their names' width
            // only while a drum part falls.
            let drum_part = song
                .notes
                .iter()
                .zip(&parts.note_part)
                .find(|(note, _)| note.drums)
                .map(|(_, &part)| usize::from(part));
            let played: Vec<bool> = (0..parts.parts.len())
                .map(|part| play_all || Some(part) != drum_part)
                .collect();
            let off = vec![false; parts.parts.len()];
            let shown = Shown {
                song: &song,
                parts: &parts,
                played: &played,
                column,
                columns: if column.is_empty() { 1 } else { 2 },
                note_names,
                repeated_names: true,
                muted: &off,
                solo: &off,
                loop_marks: [None; 2],
                transpose: 0,
                lyrics: None,
                roll_chords: RollChords::Off,
                beat_lines: false,
                hit_line: false,
                every_grid: false,
                grid_speed: false,
                row_columns: 0,
                last_chord: false,
                played_chord: None,
                scheme: Scheme::default(),
                soft_colors: false,
                note_strength: false,
                held: 0,
                held_drums: 0,
                // The strip is there whether or not a drum part is played, so the two can be
                // measured against each other.
                drums_always: true,
                narrow_lanes: false,
                auto_fit: false,
                every: false,
                muted_lanes: [false; DrumLane::ALL.len()],
                solo_lanes: [false; DrumLane::ALL.len()],
                spotlight: None,
                lyrics_column: None,
            };
            let strip = screen.drum_strip_of(&Text::debug(), english(), shown, width);
            strip.expect("drum strip").lane_w
        };
        let lane_w = |notes: Vec<pm_song::Note>, column: &[u8], width: f32, note_names: bool| {
            lane_with(notes, column, width, note_names, false)
        };
        let narrow = vec![note(60, 0), note(64, 0), note(36, DRUM_CHANNEL)];
        let wide = vec![note(21, 0), note(108, 0), note(36, DRUM_CHANNEL)];
        let roomy = lane_w(narrow.clone(), &[], 1280.0, false);
        let crowded = lane_w(wide.clone(), &[], 1280.0, false);
        assert!(crowded < roomy, "{crowded} < {roomy}");
        assert!(crowded >= Screen::narrowest_lane(Text::debug().small().line_height()));
        assert_eq!(
            lane_w(wide, &[], 4000.0, false),
            roomy,
            "a wide window has room"
        );
        // Two columns show more keys than one: the lanes give way to them too.
        let split = vec![
            note(36, 0),
            note(84, 0),
            note(40, 1),
            note(80, 1),
            note(36, DRUM_CHANNEL),
        ];
        let one = lane_w(split.clone(), &[], 1280.0, false);
        let two = lane_w(split, &[0, 1], 1280.0, false);
        assert!(two < one, "{two} < {one}");
        // Note names want wider keys, for a sharp's name on one line: the lanes give way sooner.
        let five = vec![note(36, 0), note(96, 0), note(36, DRUM_CHANNEL)];
        let named = lane_w(five.clone(), &[], 1280.0, true);
        let plain = lane_w(five, &[], 1280.0, false);
        assert!(named < plain, "{named} < {plain}");
        // While a drum part is played the lanes take their names' width; otherwise less, though
        // the window has room for more.
        let melody_only = lane_w(narrow.clone(), &[], 4000.0, false);
        let drummed = lane_with(narrow, &[], 4000.0, false, true);
        assert!(melody_only < drummed, "{melody_only} < {drummed}");
        assert!((melody_only - drummed * Screen::NARROW_LANE).abs() < 0.01);
    }

    #[test]
    fn the_narrowest_drum_lane_follows_the_font() {
        // The font is opened against the display's scale, so on a dense screen, where a line is
        // twice as tall, a narrow lane is twice as wide and its turned name reads the same.
        assert_eq!(Screen::narrowest_lane(17.0), 17.0 + Screen::LANE_NAME_ROOM);
        assert_eq!(Screen::narrowest_lane(34.0), 34.0 + Screen::LANE_NAME_ROOM);
        // A tiny font does not shut the lanes: the floor holds them open.
        assert_eq!(Screen::narrowest_lane(4.0), Screen::MIN_LANE);
        // A name turned sideways is drawn whole across the lane, at no shrink.
        for line_height in [8.0, 17.0, 34.0] {
            let lane_w = Screen::narrowest_lane(line_height);
            assert_eq!(shrink_to_fit(line_height, lane_w - 4.0), 1.0);
        }
    }

    #[test]
    fn the_keys_leave_a_trench_right_of_the_drum_lanes() {
        // No strip: the keys have the whole width.
        assert_eq!(Screen::keys_x(None), 0.0);
        // The strip beside the keys: they start past the trench the divider is drawn in, so it
        // covers no key and no pad.
        let strip = DrumStrip {
            x: 0.0,
            lane_w: 30.0,
            detailed: false,
        };
        assert_eq!(
            Screen::keys_x(Some(strip)),
            strip.width() + Screen::STRIP_GAP
        );
    }

    #[test]
    fn narrow_drum_lanes_stay_at_their_narrowest_however_much_room_there_is() {
        let song = Song {
            notes: vec![note(60, 0), note(64, 0), note(36, DRUM_CHANNEL)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let played = vec![true; parts.parts.len()];
        let lane_w = |narrow_lanes, width| {
            let shown = Shown {
                narrow_lanes,
                ..kept_shown(&song, &parts, &played, &[], 1, false)
            };
            screen
                .drum_strip_of(&Text::debug(), english(), shown, width)
                .expect("drum strip")
                .lane_w
        };
        let narrowest = Screen::narrowest_lane(Text::debug().small().line_height());
        // A drum part is played, and the window is wide: the lanes would take their names' width.
        assert!(lane_w(false, 4000.0) > narrowest);
        // Asked for narrow lanes, they stay at their narrowest instead, whatever the width.
        for width in [1280.0, 4000.0] {
            assert_eq!(lane_w(true, width), narrowest, "at {width}");
        }
    }

    #[test]
    fn a_stray_note_stretches_neither_column() {
        // A bass, and a busy part on channel 1 in one octave with one far note below the rest.
        let mut notes: Vec<_> = (0..100).map(|i| note(36 + 12 * (i % 2), 0)).collect();
        notes.extend((0..200).map(|i| note(64 + i % 6, 1)));
        notes.push(note(20, 1));
        let song = Song {
            notes,
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let two = Place {
            columns: &[0, 1],
            count: 2,
            every: false,
        };
        assert_eq!(
            screen.column_ranges(&[true, true], two),
            [
                KeyRange {
                    first: 36,
                    last: 60
                },
                KeyRange {
                    first: 60,
                    last: 72
                }
            ],
            "the bass kept, the far note left out"
        );
    }

    #[test]
    fn a_column_with_no_part_on_it_is_not_drawn() {
        // Two melodic parts and the drums.
        let song = Song {
            notes: vec![note(36, 0), note(64, 1), note(38, 9)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let drums = (0..3)
            .find(|&i| screen.part_keys[i].is_none())
            .expect("a drum part");
        let melodic: Vec<usize> = (0..3).filter(|&i| i != drums).collect();
        let kept = |columns: u8, on: [u8; 2], drum_column: u8| {
            let mut column = vec![0; 3];
            column[melodic[0]] = on[0];
            column[melodic[1]] = on[1];
            column[drums] = drum_column;
            let shown = kept_shown(&song, &parts, &[], &column, columns, false);
            let (column, numbers) = screen.columns_kept(&shown);
            (
                [column[melodic[0]], column[melodic[1]], column[drums]],
                numbers,
            )
        };
        // Three columns, the middle one holding only the drums: it is left out, and the third
        // is drawn second, keeping its own number.
        assert_eq!(kept(3, [0, 2], 1), ([0, 1, 0], vec![0, 2]));
        // Nothing on the first: the second is drawn alone.
        assert_eq!(kept(3, [1, 1], 0), ([0, 0, 0], vec![1]));
        // Every column used: all drawn as they are.
        assert_eq!(kept(2, [0, 1], 1), ([0, 1, 1], vec![0, 1]));
    }

    /// A `Shown` for [`Screen::columns_kept`]: `played` the parts played, each part on its
    /// `column`, out of `columns`, with or without the every column.
    fn kept_shown<'a>(
        song: &'a Song,
        parts: &'a Parts,
        played: &'a [bool],
        column: &'a [u8],
        columns: u8,
        every: bool,
    ) -> Shown<'a> {
        Shown {
            song,
            parts,
            played,
            column,
            columns,
            every,
            note_names: true,
            repeated_names: true,
            muted: &[],
            solo: &[],
            loop_marks: [None; 2],
            transpose: 0,
            lyrics: None,
            roll_chords: RollChords::Off,
            beat_lines: false,
            hit_line: false,
            every_grid: false,
            grid_speed: false,
            row_columns: 0,
            last_chord: false,
            played_chord: None,
            scheme: Scheme::default(),
            soft_colors: false,
            note_strength: false,
            held: 0,
            held_drums: 0,
            drums_always: false,
            narrow_lanes: false,
            auto_fit: false,
            muted_lanes: [false; DrumLane::ALL.len()],
            solo_lanes: [false; DrumLane::ALL.len()],
            spotlight: None,
            lyrics_column: None,
        }
    }

    /// The stage of `shown` laid out as drawn: its columns kept first.
    fn stage_of(screen: &Screen, shown: Shown, width: f32) -> Stage {
        let (column, numbers) = screen.columns_kept(&shown);
        let kept = screen.kept_shown(shown, &column, &numbers);
        screen.stage(&Text::debug(), english(), kept, (width, 720.0), 0)
    }

    #[test]
    fn the_lyrics_alone_on_a_column_have_it_to_themselves() {
        use ColumnKind::{Keys, Lyrics};
        // Two melodic parts, and words.
        let song = Song {
            notes: vec![note(48, 0), note(72, 1)],
            duration_us: 100_000,
            lyrics: vec![pm_song::LyricLine {
                start_us: 0,
                end_us: 50_000,
                syllables: Vec::new(),
                contact_redacted: false,
            }],
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let font = Text::debug();
        let view = LyricsView {
            font: &font,
            chords: false,
        };
        let played = [true, false];
        let lay_out = |columns: u8, lyrics: Option<u8>, shown: bool| {
            let mut s = kept_shown(&song, &parts, &played, &[0, 0], columns, false);
            s.lyrics = shown.then_some(view);
            s.lyrics_column = lyrics;
            stage_of(&screen, s, 1280.0).kinds
        };
        // Beside the parts, on a column of their own: it is drawn, with them on it.
        assert_eq!(lay_out(2, Some(1), true), [Keys, Lyrics]);
        // On the third, the empty second left out: theirs, drawn second.
        assert_eq!(lay_out(3, Some(2), true), [Keys, Lyrics]);
        // Past the columns there are, they are on the last.
        assert_eq!(lay_out(2, Some(5), true), [Keys, Lyrics]);
        // On the part's column, they stay in the row above the notes.
        assert_eq!(lay_out(2, Some(0), true), [Keys]);
        // Hidden, they take no column.
        assert_eq!(lay_out(2, Some(1), false), [Keys]);
        // Show every part with no part played: its column comes first, and the lyrics keep
        // theirs beside it rather than leaving it the whole screen.
        let every = |lyrics: Option<u8>, shown: bool| {
            let none = [false, false];
            let mut s = kept_shown(&song, &parts, &none, &[0, 0], 2, true);
            s.lyrics = shown.then_some(view);
            s.lyrics_column = lyrics;
            stage_of(&screen, s, 1280.0).kinds
        };
        assert_eq!(
            every(Some(1), true),
            [Keys, Lyrics],
            "the every column, then theirs"
        );
        assert_eq!(
            every(None, true),
            [Keys],
            "no column of their own: it alone"
        );
        assert_eq!(every(Some(1), false), [Keys], "hidden: it alone");
    }

    #[test]
    fn a_column_where_only_drums_fall_shows_their_lanes() {
        use ColumnKind::{Drums, Keys};
        // A melody and the drums.
        let song = Song {
            notes: vec![note(60, 0), note(72, 0), note(36, DRUM_CHANNEL)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let drums = usize::from(parts.note_part[2]);
        let melody = usize::from(parts.note_part[0]);
        let mut only_drums = [false; 2];
        only_drums[drums] = true;
        let both = [true; 2];
        let mut apart = [0u8; 2];
        apart[drums] = 1;
        let shown = |played, column, columns, every| {
            kept_shown(&song, &parts, played, column, columns, every)
        };

        // The drums alone on one column: their lanes across the whole width, no strip.
        let stage = stage_of(&screen, shown(&only_drums, &[0, 0], 1, false), 1280.0);
        assert_eq!(stage.kinds, [Drums]);
        assert_eq!(stage.strip, None);
        let lanes = stage.drums(0).expect("lanes");
        assert!(lanes.detailed && (lanes.width() - 1280.0).abs() < 1e-3);

        // Every part shown beside them: the every column keeps its keys, the drums' strip beside
        // them, and the drums' own column shows their lanes.
        let every = shown(&only_drums, &[0, 0], 1, true);
        let stage = stage_of(&screen, every, 1280.0);
        assert_eq!(stage.kinds, [Keys, Drums]);
        let strip = stage.strip.expect("the every column's drums");
        let own = stage.drums(1).expect("the drums' own lanes");
        assert!(!strip.detailed && own.detailed);
        assert!(
            own.x > stage.boards[0].edges().1,
            "right of the every column"
        );
        assert_eq!(stage.strips().count(), 2);
        // Their notes fall on both: once on the every column, once on their own.
        let (column, numbers) = screen.columns_kept(&every);
        let kept = Shown {
            column: &column,
            columns: numbers.len() as u8,
            ..every
        };
        let [_, on_every, by_part] = screen.sort_notes_of(kept, 0);
        assert_eq!(on_every.notes[drums].len(), 1);
        assert_eq!(by_part.notes[drums].len(), 1);

        // The melody beside the drums on one column: keys, the drums in the strip beside them.
        let stage = stage_of(&screen, shown(&both, &[0, 0], 1, false), 1280.0);
        assert_eq!(stage.kinds, [Keys]);
        assert!(stage.strip.is_some_and(|s| !s.detailed));

        // Each on a column of its own: keys, then the drums' lanes; no strip.
        let stage = stage_of(&screen, shown(&both, &apart, 2, false), 1280.0);
        let mut expected = [Keys, Keys];
        expected[usize::from(apart[drums])] = Drums;
        expected[usize::from(apart[melody])] = Keys;
        assert_eq!(stage.kinds, expected);
        assert_eq!(stage.strip, None);
        // A pad of the drums' column finds its drum.
        let lanes = stage.drums(1).expect("lanes");
        let hit = screen.pad_hit(
            &Text::debug(),
            (1280.0, 720.0),
            &Overlay::default(),
            shown(&both, &apart, 2, false),
            0,
            (lanes.slot_x(6) + lanes.lane_w / 2.0, 715.0),
        );
        assert_eq!(hit, Some(lanes.slot_lane(6)));

        // The drums on their own column but not played: no lanes for them, and their column,
        // with no melodic part, is not drawn.
        let mut melody_only = [false; 2];
        melody_only[melody] = true;
        let stage = stage_of(&screen, shown(&melody_only, &apart, 2, false), 1280.0);
        assert_eq!(stage.kinds, [Keys]);
    }

    #[test]
    fn a_column_of_drums_takes_an_even_share_beside_keys() {
        use ColumnKind::{Drums, Keys};
        let keys = KeyRange {
            first: 36,
            last: 72,
        };
        let boards = lay_out_columns(&[keys, keys], &[Keys, Drums], 0.0, 1016.0, 1000.0);
        let (left, right) = boards[1].edges();
        assert!((right - left - 500.0).abs() < 1e-3, "{left} {right}");
        assert!((right - 1016.0).abs() < 1e-3);
        assert!((boards[0].edges().1 - 500.0).abs() < 1e-3);
        // Only drums: they share the whole width.
        let boards = lay_out_columns(&[keys], &[Drums], 10.0, 600.0, 20.0);
        assert_eq!(boards[0].edges(), (10.0, 610.0));
    }

    #[test]
    fn the_every_column_takes_the_width_while_no_part_is_played() {
        // Two melodic parts, one on each of two columns.
        let song = Song {
            notes: vec![note(36, 0), note(64, 1)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let column = [0, 1];
        // A part played: the every column comes first and the parts' own columns follow.
        let shown = kept_shown(&song, &parts, &[false, true], &column, 2, true);
        let (_, numbers) = screen.columns_kept(&shown);
        assert_eq!(numbers, vec![0, 1], "both columns hold a part");
        assert_eq!(Place::of(&shown).total(), 3);
        // None played: only the every column is left, over the whole width.
        let nothing = kept_shown(&song, &parts, &[false, false], &column, 2, true);
        let (places, numbers) = screen.columns_kept(&nothing);
        assert!(numbers.is_empty(), "no column of the parts' own");
        assert_eq!(places, vec![0, 0]);
        let drawn = Shown {
            columns: numbers.len() as u8,
            ..nothing
        };
        assert_eq!(Place::of(&drawn).total(), 1, "the every column alone");
        // Without the every column, the columns stay: they are drawn empty.
        let without = Shown {
            every: false,
            ..nothing
        };
        let (_, numbers) = screen.columns_kept(&without);
        assert_eq!(numbers, vec![0, 1]);
    }

    #[test]
    fn the_grid_lays_its_boxes_in_full_rows_near_the_shape() {
        let area = FRect::new(0.0, 40.0, 1600.0, 800.0);
        // As the grid lays itself out: the shape picks how many stand across, and no box is
        // capped at a width here.
        let laid = |count: usize| {
            let across = grid_across(count, area, 6.0, 1.6);
            grid_rects_across(count, across, area, 6.0, f32::INFINITY)
        };
        let rects = laid(4);
        assert_eq!(rects.len(), 4);
        // Two by two, rather than three and one.
        assert_eq!(rects[0].y, rects[1].y);
        assert_eq!(rects[2].y, rects[3].y);
        assert!(rects[2].y > rects[0].y + rects[0].h);
        for r in &rects {
            assert!(r.x >= area.x && r.x + r.w <= area.x + area.w + 0.5);
            assert!(r.y >= area.y && r.y + r.h <= area.y + area.h + 0.5);
            assert_eq!(r.x, r.x.round(), "whole pixels, as a viewport is");
        }
        // Five: a short last row shares the whole width.
        let rects = laid(5);
        let last = &rects[rects.len() - 1];
        assert!(
            (last.x + last.w - 1600.0).abs() <= 1.0,
            "reaches the right edge"
        );
        assert!(last.w > rects[0].w, "wider than a box of a full row");
        // Capped, a short last row keeps a full row's box width instead of stretching.
        let capped = grid_rects_across(5, grid_across(5, area, 6.0, 1.6), area, 6.0, rects[0].w);
        assert_eq!(capped[capped.len() - 1].w, capped[0].w);
        assert_eq!(laid(1)[0], FRect::new(0.0, 40.0, 1600.0, 800.0));
        assert!(laid(0).is_empty());
    }

    #[test]
    fn the_columns_wrap_onto_rows_of_their_own() {
        // Three pianos, one on each of three columns, all played.
        let song = Song {
            notes: vec![note(48, 0), note(60, 1), note(72, 2)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let played = [true; 3];
        let column = [0, 1, 2];
        let one_row = kept_shown(&song, &parts, &played, &column, 3, false);
        assert!(
            screen.column_rows(&one_row).is_none(),
            "all on one row without the setting"
        );
        let wrapped = Shown {
            row_columns: 2,
            ..one_row
        };
        let rows = screen.column_rows(&wrapped).expect("rows");
        assert_eq!(rows, vec![vec![Some(0), Some(1)], vec![Some(2)]]);
        assert!(
            screen
                .column_rows(&Shown {
                    row_columns: 3,
                    ..one_row
                })
                .is_none(),
            "as many a row as there are columns: one row"
        );
        // The rows share the height under the lyrics row, one under the other.
        let size = (1200.0, 700.0);
        let rects = screen.row_rects(rows.len(), size);
        assert_eq!(rects.len(), 2);
        assert!(rects[1].y >= rects[0].y + rects[0].h, "one under the other");
        assert!((rects[0].h - rects[1].h).abs() < 0.5, "an even share");
        assert!(
            (rects[1].y + rects[1].h - size.1).abs() < 1.0,
            "down to the keys"
        );
        for rect in &rects {
            assert_eq!(rect.w, size.0, "the whole width");
        }
        // The last row plays only its own part, and its column keeps its own number, so its chip
        // and color are the ones it has on one row.
        let (played_row, column_row) = Screen::row_parts(&wrapped, &rows[1]);
        assert_eq!(played_row, vec![false, false, true]);
        assert_eq!(column_row, vec![2, 2, 2], "the others out of the way");
        let row = screen.row_shown(&wrapped, &rows[1], (&played_row, &column_row));
        assert!(!row.every);
        assert_eq!(row.row_columns, 0, "a row is drawn as one stage");
        let (_, numbers) = screen.columns_kept(&row);
        assert_eq!(numbers, vec![2], "column 3 alone, numbered as it was");
        let (first_played, first_column) = Screen::row_parts(&wrapped, &rows[0]);
        let first = screen.row_shown(&wrapped, &rows[0], (&first_played, &first_column));
        let (_, numbers) = screen.columns_kept(&first);
        assert_eq!(numbers, vec![0, 1], "the first row keeps the other two");
        // At full speed a row shows as much less of the song ahead as it is shorter.
        assert_eq!(
            screen.box_lookahead(&wrapped, size, rects[0], Screen::keys_h(rects[0].h)),
            None,
            "off"
        );
        let fast = Shown {
            grid_speed: true,
            ..wrapped
        };
        let ahead = screen
            .box_lookahead(&fast, size, rects[0], Screen::keys_h(rects[0].h))
            .expect("on");
        assert!(ahead < screen.lookahead_us);
        // The every column, where it shows beside the columns played, is the first of them.
        let every = Shown {
            every: true,
            row_columns: 1,
            ..wrapped
        };
        let rows = screen.column_rows(&every).expect("rows");
        assert_eq!(
            rows,
            vec![vec![None], vec![Some(0)], vec![Some(1)], vec![Some(2)]]
        );
        let (played_row, column_row) = Screen::row_parts(&every, &rows[0]);
        let row = screen.row_shown(&every, &rows[0], (&played_row, &column_row));
        assert!(row.every, "the every column has the first row to itself");
        assert!(!played_row.contains(&true), "no part played on it");
    }

    #[test]
    fn the_rows_share_one_strip_of_drum_lanes_down_their_left() {
        // Two pianos, each on a column of its own, and the drums on a third.
        let song = Song {
            notes: vec![note(60, 0), note(72, 1), note(38, DRUM_CHANNEL)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let played = [true; 3];
        let column = [0, 1, 2];
        let wrapped = Shown {
            row_columns: 1,
            ..kept_shown(&song, &parts, &played, &column, 3, false)
        };
        let rows = screen.column_rows(&wrapped).expect("rows");
        assert_eq!(
            rows,
            vec![vec![Some(0)], vec![Some(1)]],
            "the column of drums takes no row: its lanes are the strip the rows share"
        );
        // The strip is as wide as its lanes need, and only where a drum note falls.
        let text = Text::debug();
        let words = crate::words::messages(pm_locale::Locale::English);
        let strip = screen
            .rows_strip(&text, words, wrapped, 1200.0)
            .expect("drums fall");
        assert!(strip > 0.0 && strip <= 1200.0 * Screen::DRUM_SHARE);
        let no_drums = Shown {
            played: &[true, true, false],
            ..wrapped
        };
        assert_eq!(
            screen.rows_strip(&text, words, no_drums, 1200.0),
            None,
            "no drum note falls, so the rows take the whole width"
        );
        // A row draws no lanes of its own: the drums are apart from it.
        let (played_row, column_row) = Screen::row_parts(&wrapped, &rows[0]);
        let row = screen.row_shown(&wrapped, &rows[0], (&played_row, &column_row));
        let was = screen.drums_place.replace(DrumsPlace::Apart);
        let none = screen.drum_strip(&text, words, row, &[ColumnKind::Keys], 800.0);
        screen.drums_place.set(was);
        assert_eq!(none, None);
    }

    #[test]
    fn the_rows_strip_falls_as_fast_as_a_row_and_shows_more_of_the_song() {
        let song = Song {
            notes: vec![note(60, 0), note(38, DRUM_CHANNEL)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let played = [true; 2];
        let column = [0, 1];
        let shown = Shown {
            row_columns: 1,
            grid_speed: true,
            ..kept_shown(&song, &parts, &played, &column, 2, false)
        };
        let area = FRect::new(0.0, 0.0, 1200.0, 700.0);
        let rows = screen.row_rects(2, (1000.0, area.h));
        let height = area.h - screen.top();
        let ahead = screen
            .strip_lookahead(&shown, area, rows.first().copied(), height)
            .expect("a lookahead of its own");
        let row = rows[0];
        let row_ahead = screen
            .box_lookahead(&shown, (area.w, area.h), row, Screen::keys_h(row.h))
            .expect("at full speed");
        assert!(
            ahead > row_ahead,
            "taller than a row, so it shows more of what is coming"
        );
        // The same pixels a microsecond: the strip does not run faster than the columns beside it.
        let keys_h = Screen::keys_h(row.h);
        let speed = |fall: f32, ahead: u64| f64::from(fall) / ahead as f64;
        assert!(
            (speed(height - keys_h, ahead) - speed(row.h - keys_h, row_ahead)).abs() < 1e-6,
            "the same speed"
        );
        // With every row showing the whole lookahead, the strip shows more still, to match.
        let slow = Shown {
            grid_speed: false,
            ..shown
        };
        let slow_ahead = screen
            .strip_lookahead(&slow, area, rows.first().copied(), height)
            .expect("a lookahead of its own");
        assert!(slow_ahead > screen.lookahead_us, "more than the screen's");
    }

    #[test]
    fn a_box_of_the_grid_is_no_wider_than_its_keys_need() {
        // A piano low down and a bass, each on a handful of keys: boxes given the whole stage
        // would be mostly dark on either side of their keyboards.
        let song = Song {
            notes: vec![note(36, 0), note(64, 1)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let mut screen = Screen::for_song(&song, &parts, 0);
        screen.part_kinds[1] = PartKind::Bass;
        let text = Text::debug();
        let column = [0; 2];
        let alone = kept_shown(&song, &parts, &[false; 2], &column, 1, true);
        let grid = Shown {
            every_grid: true,
            ..alone
        };
        let size = (2400.0, 900.0);
        let room = screen.grid_room(&grid, size.0);
        assert_eq!(room, size.0, "alone, the grid is given the whole stage");
        let width = screen.grid_width(&text, &grid, size);
        assert!(width < room, "it draws in less: {width} of {room}");
        let cells = screen.grid_cells(&text, &grid, size).expect("a grid");
        // Every box holds its keys and the frame around them, and no more.
        let layout = screen.grid_layout(&text, &grid, size).expect("a grid");
        for cell in &cells {
            assert!(
                cell.rect.x + cell.rect.w <= width + 0.5,
                "{:?} is inside the grid",
                cell.rect
            );
            assert!(
                (cell.rect.w - layout.box_w).abs() <= 1.0,
                "{:?} against the width its keys need, {}",
                cell.rect,
                layout.box_w
            );
        }
        // The boxes and the gaps between them fill the width the grid keeps.
        let across = layout.across.min(cells.len());
        let used: f32 = cells.iter().take(across).map(|c| c.rect.w).sum::<f32>()
            + Screen::GRID_GAP * (across - 1) as f32;
        assert!((used - width).abs() <= 2.0, "{used} against {width}");
    }

    #[test]
    fn the_grid_puts_each_kind_in_a_box_while_every_part_is_alone() {
        // A piano, a bass and the drums.
        let song = Song {
            notes: vec![note(36, 0), note(64, 1), note(38, 9)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let mut screen = Screen::for_song(&song, &parts, 0);
        screen.part_kinds[1] = PartKind::Bass;
        let text = Text::debug();
        let column = [0; 3];
        let alone = kept_shown(&song, &parts, &[false; 3], &column, 1, true);
        let grid = Shown {
            every_grid: true,
            drums_always: true,
            ..alone
        };
        let cells = screen
            .grid_cells(&text, &grid, (1200.0, 700.0))
            .expect("a grid");
        let kinds: Vec<PartKind> = cells.iter().map(|c| c.kind).collect();
        assert_eq!(
            kinds,
            vec![PartKind::Keys, PartKind::Bass],
            "a box per melodic kind"
        );
        assert!(cells[0].parts[0] && cells[1].parts[1]);
        let drums = (0..3).find(|&i| screen.drum_parts[i]).expect("a drum part");
        assert!(
            cells.iter().all(|cell| !cell.parts[drums]),
            "the drums are in no box: they are the row of pads under them"
        );
        // That row runs across the foot of the grid, under every box, and the boxes take the
        // whole width above it.
        let (pads, row) = screen
            .grid_pads_row(&text, (1200.0, 700.0))
            .expect("a row of pads");
        assert_eq!((row.x, row.w), (0.0, 1200.0), "across the whole grid");
        assert!(
            row.h <= text.small().line_height() + Screen::GRID_PADS_ROOM,
            "a band one line of text tall"
        );
        assert!(pads.detailed, "a pad per drum sound where there is room");
        assert_eq!(pads.slots(), view::DrumSound::ALL.len());
        assert_eq!(cells[0].rect.x, 0.0, "no strip at the left");
        for cell in &cells {
            assert!(
                cell.rect.y + cell.rect.h <= row.y,
                "{:?} is above the pads",
                cell.rect
            );
        }
        // Narrow, the row falls back to the six lanes of the strip beside the keys.
        let (few, _) = screen
            .grid_pads_row(&text, (400.0, 700.0))
            .expect("a row of pads");
        assert!(!few.detailed);
        assert_eq!(few.slots(), DrumLane::ALL.len());
        // The row is there whatever the drum lanes switch says: it costs the boxes a band.
        let no_drums = Shown {
            drums_always: false,
            ..grid
        };
        let wide = screen
            .grid_cells(&text, &no_drums, (1200.0, 700.0))
            .expect("a grid");
        let area = |cells: &[GridCell]| -> f32 { cells.iter().map(|c| c.rect.w * c.rect.h).sum() };
        assert_eq!(area(&wide), area(&cells), "the same room either way");
        // A box shows a single column of its own parts, of keys for a melodic kind.
        let zeros = [0; 3];
        let shown = Screen::cell_shown(&grid, &cells[1], &zeros);
        assert_eq!(screen.column_kinds(&shown), vec![ColumnKind::Keys]);
        // At full speed, a box shows as much less ahead as its falling area is shorter: on a tall
        // stage the two boxes are stacked.
        let size = (600.0, 1200.0);
        let tall = screen.grid_cells(&text, &grid, size).expect("a grid");
        assert!(tall[1].rect.y > tall[0].rect.y, "stacked");
        let rect = tall[0].rect;
        assert_eq!(
            screen.box_lookahead(&grid, size, rect, Screen::grid_keys_h(rect.h)),
            None,
            "off"
        );
        let fast = Shown {
            grid_speed: true,
            row_columns: 0,
            ..grid
        };
        let ahead = screen
            .box_lookahead(&fast, size, rect, Screen::grid_keys_h(rect.h))
            .expect("on");
        let whole = size.1 - Screen::keys_h(size.1);
        let fall = rect.h - Screen::grid_keys_h(rect.h);
        let expected = screen.lookahead_us as f32 * fall / whole;
        assert!(
            (ahead as f32 - expected).abs() < 1_000.0,
            "{ahead} against {expected}"
        );
        assert!(ahead < screen.lookahead_us);
        // Off, there is no grid.
        assert!(screen.grid_cells(&text, &alone, (1200.0, 700.0)).is_none());
        // With a part played, the grid takes the every column's place, left of the columns played:
        // half the width beside one column.
        let mut played = [false; 3];
        played[drums] = true;
        let beside = Shown {
            played: &played,
            ..grid
        };
        assert_eq!(screen.grid_room(&beside, 1200.0), 600.0);
        assert_eq!(screen.grid_room(&grid, 1200.0), 1200.0, "alone: all of it");
        // The grid draws in no more of its room than its boxes need.
        for shown in [&beside, &grid] {
            let room = screen.grid_room(shown, 1200.0);
            assert!(screen.grid_width(&text, shown, (1200.0, 700.0)) <= room);
        }
        let left = screen
            .grid_cells(&text, &beside, (1200.0, 700.0))
            .expect("a grid");
        assert_eq!(left.len(), 2);
        for cell in &left {
            assert!(cell.rect.x + cell.rect.w <= 600.0 + 0.5, "{:?}", cell.rect);
        }
        // Beside the columns played the row of pads narrows with the grid, and the boxes still
        // start at its left edge.
        let (narrow, row) = screen
            .grid_pads_row(&text, (600.0, 700.0))
            .expect("a row of pads");
        assert_eq!(
            (row.x, row.w),
            (0.0, 600.0),
            "across the grid, not the stage"
        );
        assert!(!narrow.detailed, "the six lanes in half the width");
        assert_eq!(
            left[0].rect.x, 0.0,
            "the boxes start at the grid's left edge"
        );
        let others = screen.beside_shown(&beside);
        assert!(
            !others.every,
            "the columns beside are drawn without the every column"
        );
        // A song of a single melodic kind keeps the one column, drums or no drums: it shows the
        // same, the keys with the drum strip beside them.
        let pianos = Song {
            notes: vec![note(36, 0), note(64, 1), note(38, 9)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&pianos);
        let screen = Screen::for_song(&pianos, &parts, 0);
        let one = kept_shown(&pianos, &parts, &[false; 3], &column, 1, true);
        let one = Shown {
            every_grid: true,
            ..one
        };
        assert!(screen.grid_cells(&text, &one, (1200.0, 700.0)).is_none());
    }

    #[test]
    fn the_cursor_parts_column_is_framed_only_when_played_beside_others() {
        // Two melodic parts and the drums.
        let song = Song {
            notes: vec![note(36, 0), note(64, 1), note(38, 9)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let drums = (0..3)
            .find(|&i| screen.part_keys[i].is_none())
            .expect("a drum part");
        let melodic: Vec<usize> = (0..3).filter(|&i| i != drums).collect();
        let mut column = vec![0; 3];
        column[melodic[1]] = 1;
        let all = [true; 3];
        // Each melodic part's own column, with two drawn.
        assert_eq!(
            screen.cursor_column(Some(melodic[0]), &all, &column, &[ColumnKind::Keys; 2]),
            Some(0)
        );
        assert_eq!(
            screen.cursor_column(Some(melodic[1]), &all, &column, &[ColumnKind::Keys; 2]),
            Some(1)
        );
        // A part not played frames nothing.
        let mut played = all;
        played[melodic[1]] = false;
        assert_eq!(
            screen.cursor_column(Some(melodic[1]), &played, &column, &[ColumnKind::Keys; 2]),
            None
        );
        assert_eq!(
            screen.cursor_column(Some(melodic[0]), &played, &column, &[ColumnKind::Keys; 2]),
            Some(0)
        );
        // The drums fall on no column; no cursor, no frame.
        assert_eq!(
            screen.cursor_column(Some(drums), &all, &column, &[ColumnKind::Keys; 2]),
            None
        );
        assert_eq!(
            screen.cursor_column(None, &all, &column, &[ColumnKind::Keys; 2]),
            None
        );
        // One column drawn needs no telling.
        assert_eq!(
            screen.cursor_column(Some(melodic[1]), &all, &[0; 3], &[ColumnKind::Keys]),
            None
        );
    }

    #[test]
    fn each_column_shows_the_pictures_of_its_played_parts() {
        // Two melodic parts and the drums.
        let song = Song {
            notes: vec![note(36, 0), note(64, 1), note(38, 9)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let count = parts.parts.len();
        assert_eq!(count, 3, "{parts:?}");
        let drums = (0..count)
            .find(|&i| screen.part_keys[i].is_none())
            .expect("a drum part");
        let mut lines = overlay(count).parts;
        let kinds = [PartKind::Bass, PartKind::Strings, PartKind::Drums];
        for (i, line) in lines.iter_mut().enumerate() {
            line.kind = kinds[i];
            line.played = i != 1;
            line.icon_color = (200, 100, 50);
            // Every part on column 2, the last of two, or past it.
            line.column = if i == 0 { 1 } else { 5 };
        }
        let icons = screen.column_icons(&lines, 2);
        assert!(icons[0].is_empty(), "{icons:?}");
        let expected: Vec<Icon> = (0..count)
            .filter(|&i| i != drums && i != 1)
            .map(|i| (i, kinds[i], (200, 100, 50)))
            .collect();
        assert_eq!(
            icons[1], expected,
            "the drums fall on no column; an unplayed part shows none"
        );
        // Nothing played: nothing falls, so no column shows a picture.
        for line in &mut lines {
            line.played = false;
        }
        let icons = screen.column_icons(&lines, 2);
        assert!(
            icons.iter().all(Vec::is_empty),
            "nothing played, no pictures: {icons:?}"
        );
    }

    #[test]
    fn a_click_anywhere_in_a_column_finds_its_parts() {
        let screen = Screen::default();
        *screen.column_spots.borrow_mut() = vec![
            (FRect::new(0.0, 10.0, 100.0, 300.0), vec![0, 2]),
            (FRect::new(100.0, 10.0, 100.0, 300.0), vec![1]),
        ];
        assert_eq!(screen.column_box_hit(50.0, 150.0), Some(vec![0, 2]));
        assert_eq!(screen.column_box_hit(150.0, 150.0), Some(vec![1]));
        assert_eq!(screen.column_box_hit(50.0, 5.0), None, "above the notes");
        assert_eq!(screen.column_box_hit(50.0, 320.0), None, "over the keys");
        assert_eq!(
            screen.column_box_hit(250.0, 150.0),
            None,
            "past the columns"
        );
    }

    #[test]
    fn each_column_has_its_own_color() {
        // One column: the first column's own color, whatever a part's column says.
        assert_eq!(Screen::column_color(0, 1), Screen::COLUMN_COLORS[0]);
        assert_eq!(Screen::column_color(2, 1), Screen::COLUMN_COLORS[0]);
        // A column's color is fixed by its number, not by how many columns there are.
        assert_eq!(Screen::column_color(1, 2), Screen::COLUMN_COLORS[1]);
        assert_eq!(Screen::column_color(1, 5), Screen::COLUMN_COLORS[1]);
        // A part on a column past the last falls on the last, and takes its color.
        assert_eq!(Screen::column_color(7, 3), Screen::COLUMN_COLORS[2]);
        let colors = Screen::COLUMN_COLORS;
        for (i, a) in colors.iter().enumerate() {
            assert!(
                !colors[i + 1..].contains(a),
                "column {} shares its color",
                i + 1
            );
        }
    }

    #[test]
    fn the_columns_share_a_key_width_and_split_the_room_by_their_keys() {
        let main = KeyRange {
            first: 36,
            last: 72,
        };
        let second = KeyRange {
            first: 60,
            last: 72,
        };
        let boards = lay_out_columns(&[main, second], &[], 100.0, 1016.0, 1000.0);
        let [a, b] = &boards[..] else {
            panic!("two columns: {boards:?}");
        };
        assert_eq!(a.white_width(), b.white_width());
        // 22 white keys and 8: 1000 pixels after the gap.
        assert!((a.white_width() - 1000.0 / 30.0).abs() < 1e-3);
        let end = a.span(72).map(|s| s.x + s.w).expect("C5");
        let start = b.span(60).expect("C4").x;
        assert!((start - end - Screen::COLUMN_GAP).abs() < 1e-3);
        assert!((b.span(72).map(|s| s.x + s.w).expect("C5") - 1116.0).abs() < 1e-3);
        // Capped keys: the columns are centered together.
        let boards = lay_out_columns(&[main, second], &[], 0.0, 1016.0, 20.0);
        let left = boards[0].span(36).expect("C2").x;
        let right = boards[1].span(72).map(|s| s.x + s.w).expect("C5");
        assert!((left - (1016.0 - right)).abs() < 1e-3, "{left} {right}");
        // Three: two gaps, every key as wide, left to right.
        let boards = lay_out_columns(&[main, second, second], &[], 0.0, 1032.0, 1000.0);
        assert_eq!(boards.len(), 3);
        assert!((boards[0].white_width() - 1000.0 / 38.0).abs() < 1e-3);
        assert!(
            boards
                .iter()
                .all(|b| b.white_width() == boards[0].white_width())
        );
        let third = boards[2].span(60).expect("C4").x;
        let second_end = boards[1].span(72).map(|s| s.x + s.w).expect("C5");
        assert!((third - second_end - Screen::COLUMN_GAP).abs() < 1e-3);
    }

    #[test]
    fn text_shrinks_to_fit_and_never_grows() {
        assert_eq!(shrink_to_fit(500.0, 1000.0), 1.0);
        assert_eq!(shrink_to_fit(1000.0, 500.0), 0.5);
        assert_eq!(shrink_to_fit(0.0, 500.0), 1.0);
    }

    #[test]
    fn a_note_marks_the_stretches_of_the_timeline_it_sounds_in() {
        let bins = TIMELINE_BINS;
        assert_eq!(timeline_bins(0, 1, 96_000), (0, 0));
        assert_eq!(timeline_bins(0, 2_000, 96_000), (0, 1));
        assert_eq!(timeline_bins(95_500, 96_000, 96_000), (bins - 1, bins - 1));
        assert_eq!(
            timeline_bins(90_000, 200_000, 96_000),
            (90 * bins / 96, bins - 1),
            "past the end"
        );
        assert_eq!(timeline_bins(5, 5, 0), (bins - 1, bins - 1), "no length");
        let song = Song {
            notes: vec![pm_song::Note {
                start_us: 0,
                end_us: 10_000,
                ..note(60, 0)
            }],
            duration_us: 96_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let marked = screen.activity[0].iter().filter(|h| **h > 0.0).count();
        assert_eq!(marked, 10, "the first tenth of the song");
    }

    #[test]
    fn a_timeline_bar_stands_as_high_as_the_notes_that_start_in_it() {
        let mut sounding = [[false; TIMELINE_BINS]; 2];
        let mut onsets = [[0u32; TIMELINE_BINS]; 2];
        sounding[0][..3].fill(true);
        onsets[0][0] = 4;
        onsets[0][1] = 1;
        sounding[1][0] = true;
        onsets[1][0] = 16;
        let heights = timeline_heights(&sounding, &onsets);
        assert_eq!(heights[1][0], 1.0, "the busiest stretch of any part");
        assert!((heights[0][0] - (TIMELINE_HELD + (1.0 - TIMELINE_HELD) * 0.5)).abs() < 1e-6);
        assert!(heights[0][1] > TIMELINE_HELD && heights[0][1] < heights[0][0]);
        assert_eq!(heights[0][2], TIMELINE_HELD, "a held note, none starting");
        assert_eq!(heights[0][3], 0.0, "silent");
    }
}
