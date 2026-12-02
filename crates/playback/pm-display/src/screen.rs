//! Draws a frame: falling notes, the keyboard they fall onto, the parts, and text over them.
//! Keys and falling notes carry their note's name (C, D, E...) wherever it fits; a sharp's name
//! is left off a black key too narrow for it.
//!
//! **Only the parts the player plays are drawn.** Their notes fall in full color; the rest of the
//! song is not drawn. With no part chosen, every note is drawn dimmed (watch mode). Whether a part
//! sounds is a separate switch: a part being played can stay audible as a guide, and a part not
//! being played can be muted.
//!
//! **Drum notes fall in a strip of lanes left of the keyboard**, one lane per kind of drum, onto
//! pads labeled with its name: drum keys are sounds, not pitches, so they do not fall on piano
//! keys. The strip is there while a part with drums is played, or in watch mode when the song has
//! drums; the keyboard takes the rest of the width. With [`Shown::drums_always`] it is there
//! whenever the song has drums: the drums of parts not played fall in it dimmed, as a guide.
//!
//! **There can be several piano rolls side by side** ([`Shown::rolls`]), and each part falls on
//! one of them ([`Shown::roll`]), so a part with many notes does not bury the rest. With more than
//! one, each roll's keys run only over the notes of its own parts played, C to C, and a roll with
//! no melodic part played on it shows an octave, dimmed, and no notes: a part's roll only says
//! where it falls once played. They share a white key's width, so each takes the share of the
//! width its keys need.
//!
//! **One part is on the screen at a time ([`Shown::focus`])**: with no part played, only the part
//! in focus falls, and the parts on the rolls after the first beside it; the rest is not drawn. Every part
//! played falls, so playing them all shows the whole song. The parts list has a timeline column
//! ([`Overlay::timeline`]): where in the song each part plays, so the arrangement is still seen
//! without its notes on the keys.

use std::cell::RefCell;

use pm_locale::Catalog;
use pm_song::{NO_PART, Note, Parts, Song};
use sdl3::pixels::Color;
use sdl3::render::{BlendMode, FPoint, FRect, WindowCanvas};

use crate::choices::{ChoiceHit, ChoiceLayout, ChoiceList};
use crate::color::{Coloring, Scheme};
use crate::color::{Rgb, shade, text_on, tint};
use crate::controls::{self, ControlHit, Controls, Strip};
use crate::help::{HelpLayout, HelpSheet};
use crate::keyboard::{KeyRange, Keyboard, note_name};
use crate::lyrics::{self, LyricsView, draw_lyrics};
use crate::pictures;
use crate::roll_chords::{self, Layer, RollChords};
use crate::sections::{Change, Glide, Sections, widest_together};
use crate::text::Text;
use crate::view::{
    self, DrumLane, DrumLanes, DrumStrip, Frame, Keys, Lit, Look, Paint, PartView, PianoRoll,
    draw_label, draw_octave, note_boxes, pass_boxes, rgb, run_starts,
};

/// Room between the keys hint and the status, and the title.
const KEYS_HINT_GAP: f32 = 24.0;

/// The text drawn over the screen.
#[derive(Debug, Clone, Default)]
pub struct Overlay {
    /// Top line, left: what is playing.
    pub title: String,
    /// Top line, right: position and state.
    pub status: String,
    /// Parts of the status a click picks out, as byte ranges of it: [`Screen::status_hit`] says
    /// which was clicked.
    pub status_spots: Vec<std::ops::Range<usize>>,
    /// A message in the middle of the screen, such as an error or how to start.
    pub message: Vec<String>,
    /// The keys sheet, over the whole screen below the title, if it is open.
    pub help: Option<HelpSheet>,
    /// The parts list, in a column at the right; empty to hide it.
    pub parts: Vec<PartLine>,
    /// The first part in view, when the list is longer than the room for it: it scrolls.
    pub parts_first: usize,
    /// The part the cursor is on, highlighted, if the cursor has been moved.
    pub parts_cursor: Option<usize>,
    /// The control strip under the title; `None` hides it, leaving its row empty.
    pub controls: Option<Controls>,
    /// A list to pick from, over the middle of the screen, if one is open.
    pub choices: Option<ChoiceList>,
    /// The moment the parts list's timeline column marks, in microseconds; `None` leaves the column
    /// out.
    pub timeline: Option<u64>,
    /// Whether the parts list shows only each part's key, light and name, without the switches.
    pub parts_names_only: bool,
    /// Whether the Play all mode is on: every part was played when it began, and the parts played
    /// before come back when it ends. Its button is lit, and the Play boxes take its color.
    pub play_all: bool,
    /// Whether Reset waits for a second click to confirm it: its button is lit and asks.
    pub reset_armed: bool,
    /// The song view last put back, as the parts list names it left of Play all: its name, with
    /// ` *` once the parts have changed since; `None` when no view was put back.
    pub view: Option<String>,
    /// The language the screen's own words are drawn in. What the app words for itself (the
    /// title, the status, the message, the parts' names) arrives already in it.
    pub locale: pm_locale::Locale,
    /// Each piano roll's name, by roll number from 0, drawn at its top after its number; empty,
    /// or past the list, for a roll with none. A roll is labeled whenever one is named, even
    /// alone.
    pub roll_names: Vec<String>,
    /// The roll whose name is being typed: its name in [`Overlay::roll_names`] is the text so far,
    /// drawn with a caret.
    pub roll_naming: Option<u8>,
    /// Where the mouse is, in pixels: over a column of the parts list's boxes, the column's word
    /// is shown under it. `None` with no mouse in the window.
    pub pointer: Option<(f32, f32)>,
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
    /// The piano roll its notes fall on, from 0 for the first.
    pub roll: u8,
    /// Its color, when notes are colored by part: its name is drawn in it.
    pub color: Option<Rgb>,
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

/// What a click on the parts list hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelHit {
    /// A part's Play box, which also shows the roll it falls on: toggle whether the player plays
    /// it; with Shift, or the wheel, move it to another roll.
    Play(usize),
    /// A part's name, or its row of the timeline: selects the part's line.
    Name(usize),
    /// A part's Mute box: toggle whether it sounds.
    Mute(usize),
    /// A part's Solo box: toggle whether it is soloed.
    Solo(usize),
    /// The Play all button, left of Reset: start the Play all mode, or end it.
    PlayAll,
    /// The Reset button on the list's last line: every part back as the song opened.
    Reset,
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
    /// The piano roll each part's notes fall on, from 0 for the first, by part number; a part
    /// past the list, or on a roll past [`Shown::rolls`], falls on the first or the last.
    pub roll: &'a [u8],
    /// How many piano rolls there are, side by side: at least one.
    pub rolls: u8,
    /// Whether falling notes carry their note's name. While they do, the drum lanes narrow sooner,
    /// so the keys are wide enough for a sharp's name on one line.
    pub note_names: bool,
    /// Whether, with [`Shown::note_names`], every note of a run of one key in a part is named; off,
    /// only the first is.
    pub repeated_names: bool,
    /// Whether each part is muted, by part number.
    pub muted: &'a [bool],
    /// Whether each part is hidden, by part number: while not played, its notes are drawn
    /// nowhere, not even dimmed. The app hides none (an empty slice); focus mode hides the parts
    /// out of focus with it.
    pub hidden: &'a [bool],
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
    /// How notes are colored.
    pub scheme: Scheme,
    /// Which chords the piano rolls show (experimental): none, the song's chart, or those
    /// detected from each part's notes.
    pub roll_chords: RollChords,
    /// Whether a faint line falls across the piano rolls at every beat, the bar's first in a
    /// color of its own (experimental).
    pub beat_lines: bool,
    /// Whether, with [`Shown::roll_chords`], the chord that last reached the keyboard is named in
    /// each roll's top-right corner (experimental).
    pub last_chord: bool,
    /// Keys held down on a MIDI instrument, outside its drum channel, one bit per key: drawn with
    /// an outline and a mark, over whatever color the key has. 0 with no MIDI input.
    pub held: u128,
    /// Keys held on the instrument's drum channel (10), one bit per key: their drum lanes' pads are
    /// marked as held keys are, when the drum strip is shown; otherwise they mark nothing.
    pub held_drums: u128,
    /// Whether the drum strip is shown whenever the song has drums, even when the parts played
    /// have none: the drum notes of parts not played, or out of focus, fall in it dimmed.
    pub drums_always: bool,
    /// Whether each piano roll's keys fit the section of the song it is in, of at least
    /// fifteen seconds, rather than the whole song. The drum lanes keep the width the whole
    /// song's keys give them, so only the keys change.
    pub auto_fit: bool,
    /// The drum lanes silent, muted or left out of a solo, in [`DrumLane::ALL`]'s order: their
    /// pads are drawn switched off.
    pub muted_lanes: [bool; DrumLane::ALL.len()],
    /// The drum lanes soloed, in [`DrumLane::ALL`]'s order: their pads are framed.
    pub solo_lanes: [bool; DrumLane::ALL.len()],
    /// The part in focus: every other part not played and on the first roll is drawn as if
    /// hidden, and so are the notes in no part.
    pub focus: usize,
}

/// The falling-notes screen for one song.
#[derive(Debug)]
pub struct Screen {
    range: KeyRange,
    /// How far ahead the screen shows, in microseconds: the time a note takes to fall.
    lookahead_us: u64,
    /// How each part is drawn, by part number.
    views: Vec<Box<dyn PartView>>,
    /// Whether each part, by part number, has drum notes.
    drum_parts: Vec<bool>,
    /// Each part's color when notes are colored by part, by part number: see
    /// [`crate::color::part_colors`].
    part_colors: Vec<Rgb>,
    /// Whether the song has drum notes, in a part or in none.
    has_drums: bool,
    /// The lowest and highest melodic key each part plays, transposed, by part number, then the
    /// notes in no part's; `None` for a part with no melodic note. Empty for a screen not made
    /// for a song, which then has only the first roll.
    part_keys: Vec<Option<(u8, u8)>>,
    /// Each part's melodic notes as `part_keys` counts them, `(start_us, end_us, key)`, for the
    /// sections of auto-fit.
    part_notes: Vec<Vec<(u64, u64, u8)>>,
    /// How long the song is, in microseconds.
    duration_us: u64,
    /// Whether each of the song's notes starts a run of its key in its part, by note index; see
    /// [`run_starts`]. Empty for a screen not made for a song.
    run_starts: Vec<bool>,
    /// Where in the song each part plays and how busily, by part number: [`TIMELINE_BINS`] equal
    /// stretches of it, each the height of its bar in the timeline column, from 0 (silent) to 1
    /// (the busiest stretch of any part); see [`timeline_heights`].
    activity: Vec<[f32; TIMELINE_BINS]>,
    /// The sections of auto-fit for the last choice of parts it was asked for.
    fitted: RefCell<Option<Fitted>>,
    /// Where the last frame drew each roll's label, with the roll's number from 0, for
    /// [`Screen::roll_label_hit`]: a roll's place depends on auto-fit's glide at that moment.
    roll_labels: RefCell<Vec<(FRect, u8)>>,
    /// Where the last frame drew each part's notes on the rolls, with the part's number, in the
    /// order they were drawn, for [`Screen::note_hit`]: the notes move with every frame.
    note_spots: RefCell<Vec<(FRect, usize)>>,
    /// How notes in no part are drawn, in watch mode.
    unassigned: DrumLanes,
    /// Height of a line of [`Text`], which sets the height of the title line.
    line_h: f32,
    /// Height of a line of [`Text::small`], which sets the height of the control strip.
    small_line_h: f32,
    /// Whether the song has lyrics, so the screen keeps a row for them.
    has_lyrics: bool,
    /// Whether the song marks chords, so the lyrics row can keep a line for them.
    has_chords: bool,
    /// Height of the lyrics row over the falling notes; 0 with no row.
    lyrics_h: f32,
    /// The chords detected from each part's notes, transposed, as the rolls label them: each
    /// change's start and the chord's name, by part number. Empty for a screen not made for a
    /// song.
    part_chords: roll_chords::PartMarks,
    /// As [`Screen::part_chords`], each change where it is struck.
    part_chords_struck: roll_chords::PartMarks,
    /// How long each part names a chord, in microseconds, by part number: a roll shows the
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
    /// The parts played and hidden, and each part's roll and how many rolls, they were made for.
    key: (Vec<bool>, Vec<bool>, Vec<u8>, u8),
    /// Each roll's sections.
    rolls: Vec<Sections>,
}

/// What auto-fit shows at a moment.
#[derive(Debug, Clone)]
struct FitNow {
    /// Each roll's keys.
    rolls: Vec<Glide>,
    /// The change of keys coming into view on each roll.
    coming: Vec<Option<Change>>,
}

/// Where the parts list lies, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Panel {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    /// Height of a line; line 0 is the heading, line `n + 1` is part `first + n`, and line
    /// `rows + 1` holds the Play all and Reset buttons.
    line_h: f32,
    /// The first part in view.
    first: usize,
    /// How many parts are in view.
    rows: usize,
    /// Left edges of the Play box's column, the Mute box's, the Solo box's, the light's, and the
    /// name's; the key's column is left of the Play box. The light's column is empty with the
    /// lights off, and the boxes' with only the names shown.
    play_x: f32,
    mute_x: f32,
    solo_x: f32,
    light_x: f32,
    /// Left edge of the timeline column, between the light's and the name's, and its width:
    /// [`Screen::timeline_w`] with the timeline shown, none otherwise.
    timeline_x: f32,
    timeline_w: f32,
    /// Left edge of the part's kind picture, between the timeline and the name.
    kind_x: f32,
    name_x: f32,
    /// The Reset button, at the right end of the line under the parts.
    reset: FRect,
    /// The Play all button, left of Reset.
    play_all: FRect,
}

impl Panel {
    /// Room left around the list's text, in pixels.
    const PAD: f32 = 8.0;

    /// Top of line `line`.
    fn line_y(&self, line: usize) -> f32 {
        self.y + Self::PAD / 2.0 + line as f32 * self.line_h
    }
}

impl Screen {
    /// Height of the debug font, in pixels at scale 1.
    const GLYPH: f32 = 8.0;
    /// Text scale.
    const TEXT_SCALE: f32 = 2.0;
    /// The parts list's widest share of the window; longer names are cut.
    const PANEL_SHARE: f32 = 0.45;
    /// The color of Reset while it waits for a second click.
    const RESET_ARMED_INK: Rgb = (240, 140, 90);
    /// The color of the name of the view put back, under the parts.
    const VIEW_INK: Rgb = (255, 220, 120);
    /// The color of the Play all mode: its button, lit, and the Play boxes while it is on.
    const PLAY_ALL_INK: Rgb = (110, 220, 170);
    /// The drum strip's widest share of the window.
    const DRUM_SHARE: f32 = 0.35;
    /// A white key's width the drum lanes leave the keys before taking their own, in pixels, with
    /// note names hidden; shown, [`view::WHITE_FOR_NAMES`].
    const COMFORT_WHITE: f32 = 22.0;
    /// The narrowest a drum lane gets to leave the keys room, in pixels.
    const MIN_LANE: f32 = 20.0;
    /// The room between two piano rolls, in pixels.
    const ROLL_GAP: f32 = 16.0;
    /// The parts list's timeline column's share of the window's width.
    const TIMELINE_SHARE: f32 = 0.06;
    /// The narrowest and the widest the timeline column gets, in pixels.
    const TIMELINE_W: (f32, f32) = (60.0, 120.0);
    /// The words for the parts list's columns of boxes, left to right, as message ids: their
    /// headings are pictures, and these are shown while the mouse is over a column.
    const BOXES: [&str; 3] = ["screen-box-play", "screen-box-mute", "screen-box-solo"];
    /// The room between a part's name, or its chip, and the note marking the sung line.
    const NOTE_GAP: f32 = 6.0;
    /// The color of the note marking the part that plays the sung line.
    const NOTE_INK: Rgb = (240, 150, 200);
    /// The most piano rolls there can be: a roll's number is one digit.
    pub const MAX_ROLLS: u8 = 9;
    /// Each roll's own color, by its number from 0, the same whichever song is shown: its number
    /// chip over the roll and the Play box of every part played on it are filled with it, so a
    /// part's roll is told at a glance. One for each of the [`Self::MAX_ROLLS`].
    const ROLL_COLORS: [Rgb; Self::MAX_ROLLS as usize] = [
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

    /// The color of roll `roll`, from 0, out of `rolls`: none with a single roll, which needs
    /// telling from no other. A roll past the last is the last, as its parts fall there.
    fn roll_color(roll: u8, rolls: u8) -> Option<Rgb> {
        let rolls = rolls.min(Self::MAX_ROLLS);
        (rolls > 1).then(|| Self::ROLL_COLORS[usize::from(roll.min(rolls - 1))])
    }
    /// How bright a Play box's fill is for a part not played whose notes are on the screen all
    /// the same: the part in focus, while no part is played.
    const WATCHED_PLAY: f32 = 0.35;

    /// Whether `part`'s notes fall on the screen for `shown`: played, or not hidden while the
    /// screen [watches](watches).
    fn drawn(part: usize, shown: Shown) -> bool {
        if watches(shown.played) {
            !hidden(part, shown)
        } else {
            shown.played.get(part).copied().unwrap_or(false)
        }
    }
    /// The keys of a roll with no melodic part on it, beside others: the octave from middle C.
    const EMPTY_ROLL: KeyRange = KeyRange {
        first: 60,
        last: 72,
    };
    /// A white key's widest, against the keyboard's height, so a few octaves on a wide window
    /// do not make fat notes; the keyboard is centered in the room left over.
    const MAX_WHITE_SHARE: f32 = 0.35;
    /// Top of the title line.
    const TITLE_Y: f32 = 4.0;

    /// A screen showing `range`.
    pub fn new(range: KeyRange) -> Self {
        Self {
            range,
            lookahead_us: 3_000_000,
            views: Vec::new(),
            drum_parts: Vec::new(),
            part_colors: Vec::new(),
            has_drums: false,
            part_keys: Vec::new(),
            part_notes: Vec::new(),
            duration_us: 0,
            activity: Vec::new(),
            fitted: RefCell::new(None),
            roll_labels: RefCell::new(Vec::new()),
            note_spots: RefCell::new(Vec::new()),
            unassigned: DrumLanes,
            run_starts: Vec::new(),
            line_h: Self::GLYPH * Self::TEXT_SCALE,
            small_line_h: Self::GLYPH + 4.0,
            has_lyrics: false,
            has_chords: false,
            lyrics_h: 0.0,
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

    /// Lays the title and the control strip out for `text`: the title in its size, the strip in
    /// [`Text::small`].
    pub fn with_text(mut self, text: &Text) -> Self {
        self.line_h = text.line_height();
        self.small_line_h = text.small().line_height();
        self
    }

    /// A screen fitted to the keys `song` plays transposed by `transpose` (leaving out stray
    /// keys, which are not drawn: see [`Song::shown_key_range`]), with a piano roll for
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
        screen.part_colors =
            crate::color::part_colors(parts.parts.iter().map(|part| part.program.is_none()));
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
                // A stray key stretches neither roll, as it does not stretch the one.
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

    /// The control strip's two rows, under the title line, in a frame `width` wide.
    fn controls_row(&self, width: f32) -> FRect {
        let y = Self::TITLE_Y + self.line_h + 6.0;
        FRect::new(
            8.0,
            y,
            (width - 16.0).max(1.0),
            controls::strip_height(self.small_line_h + 8.0),
        )
    }

    /// The lyrics row, under the control strip's row, in a frame `width` wide; `None` when no row
    /// is kept.
    fn lyrics_row(&self, width: f32) -> Option<FRect> {
        let row = self.controls_row(0.0);
        (self.lyrics_h > 0.0).then(|| FRect::new(0.0, row.y + row.h + 6.0, width, self.lyrics_h))
    }

    /// Top of the falling area, under the title, the control strip's row, which
    /// is kept while the strip is hidden so the notes do not move, and the lyrics row, if any.
    fn top(&self) -> f32 {
        let row = self.controls_row(0.0);
        row.y + row.h + 6.0 + self.lyrics_h
    }

    /// The control strip as laid out in a frame `width` wide, when the overlay shows it.
    fn strip(&self, text: &Text, width: f32, overlay: &Overlay) -> Option<Strip> {
        let controls = overlay.controls.as_ref()?;
        Some(controls::layout(
            text,
            overlay.words(),
            self.controls_row(width),
            controls,
        ))
    }

    /// What is at `(x, y)` in the control strip, in pixels of a frame `size` (width, height)
    /// whose text is drawn with `text`.
    pub fn control_hit(
        &self,
        text: &Text,
        size: (f32, f32),
        overlay: &Overlay,
        x: f32,
        y: f32,
    ) -> Option<ControlHit> {
        let controls = overlay.controls.as_ref()?;
        self.strip(text, size.0, overlay)?.hit(controls, x, y)
    }

    /// The roll whose label the last frame drew at `(x, y)`, numbered from 0: a click there names
    /// it.
    pub fn roll_label_hit(&self, x: f32, y: f32) -> Option<u8> {
        self.roll_labels
            .borrow()
            .iter()
            .find(|(spot, _)| {
                x >= spot.x && x < spot.x + spot.w && y >= spot.y && y < spot.y + spot.h
            })
            .map(|&(_, roll)| roll)
    }

    /// The part whose note the last frame drew at `(x, y)` on a roll, in pixels of a frame `size`
    /// whose text is drawn with `text`: the one drawn on top where notes overlap, and none under
    /// the parts list, which covers them. A click there picks the part in the parts list.
    pub fn roll_note_hit(
        &self,
        text: &Text,
        size: (f32, f32),
        overlay: &Overlay,
        x: f32,
        y: f32,
    ) -> Option<usize> {
        if let Some(panel) = self.panel(text, size, overlay)
            && (panel.x..=panel.x + panel.w).contains(&x)
            && (panel.y..=panel.y + panel.h).contains(&y)
        {
            return None;
        }
        self.note_hit(x, y)
    }

    /// As [`Screen::roll_note_hit`], wherever the parts list is.
    fn note_hit(&self, x: f32, y: f32) -> Option<usize> {
        self.note_spots
            .borrow()
            .iter()
            .rev()
            .find(|(spot, _)| {
                x >= spot.x && x < spot.x + spot.w && y >= spot.y && y < spot.y + spot.h
            })
            .map(|&(_, part)| part)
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

    /// The area the keys sheet is laid out over in a frame `size`: all of it under the title.
    fn help_area(&self, size: (f32, f32)) -> FRect {
        let top = Self::TITLE_Y + self.line_h + 4.0;
        FRect::new(0.0, top, size.0, (size.1 - top).max(1.0))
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

    /// Which of [`Overlay::status_spots`] is at `(x, y)`, by its index, in pixels of a frame
    /// `size` whose text is drawn with `text`.
    pub fn status_hit(
        &self,
        text: &Text,
        size: (f32, f32),
        overlay: &Overlay,
        x: f32,
        y: f32,
    ) -> Option<usize> {
        let (top, bottom) = (Self::TITLE_Y, Self::TITLE_Y + text.line_height());
        if !(top..=bottom).contains(&y) {
            return None;
        }
        let status = &overlay.status;
        let left = Self::status_x(text, size.0, status);
        overlay.status_spots.iter().position(|spot| {
            let (Some(before), Some(through)) = (status.get(..spot.start), status.get(..spot.end))
            else {
                return false;
            };
            (left + text.width(before)..=left + text.width(through)).contains(&x)
        })
    }

    /// The title line's left part as drawn in a frame `width` wide: a back arrow, then the title,
    /// cut short with an ellipsis rather than drawn under the status. On a narrow screen, an
    /// iPad's, a port's long name fills most of the line.
    fn title_shown(text: &Text, width: f32, overlay: &Overlay) -> String {
        // The debug font draws ASCII only.
        let back = if text.turns() { "\u{2039} " } else { "< " };
        let room = Self::status_x(text, width, &overlay.status) - 8.0 - KEYS_HINT_GAP;
        let title = fit_name(text, &overlay.title, room - text.width(back));
        format!("{back}{title}")
    }

    /// Whether `(x, y)` is on the title, in pixels of a frame `size` whose text is drawn with
    /// `text`: a tap there goes back to the song list, as Esc does, which a touch screen has not.
    pub fn title_hit(
        &self,
        text: &Text,
        size: (f32, f32),
        overlay: &Overlay,
        x: f32,
        y: f32,
    ) -> bool {
        let shown = Self::title_shown(text, size.0, overlay);
        let bottom = Self::TITLE_Y + text.line_height();
        (0.0..=8.0 + text.width(&shown) + 8.0).contains(&x) && (0.0..=bottom).contains(&y)
    }

    /// Where the status starts, right-aligned in a frame `width` wide.
    fn status_x(text: &Text, width: f32, status: &str) -> f32 {
        width - text.width(status) - 8.0
    }

    /// Where the keys hint is on the title line of a frame `width` wide: left of the status, in a
    /// small button; `None` when the title leaves no room for it, or the sheet is open.
    fn keys_hint_rect(&self, text: &Text, width: f32, overlay: &Overlay) -> Option<FRect> {
        if overlay.help.is_some() {
            return None;
        }
        let small = text.small();
        let w = small.width(&overlay.words().msg("screen-keys-hint")) + 14.0;
        let h = small.line_height() + 6.0;
        let x = Self::status_x(text, width, &overlay.status) - KEYS_HINT_GAP - w;
        let title_end = 8.0 + text.width(&Self::title_shown(text, width, overlay)) + KEYS_HINT_GAP;
        let y = Self::TITLE_Y + (text.line_height() - h) / 2.0;
        (x >= title_end).then(|| FRect::new(x, y, w, h))
    }

    /// Whether `(x, y)` is on the keys hint, in pixels of a frame `size` whose text is drawn with
    /// `text`.
    pub fn keys_hint_hit(
        &self,
        text: &Text,
        size: (f32, f32),
        overlay: &Overlay,
        x: f32,
        y: f32,
    ) -> bool {
        self.keys_hint_rect(text, size.0, overlay)
            .is_some_and(|r| (r.x..=r.x + r.w).contains(&x) && (r.y..=r.y + r.h).contains(&y))
    }

    /// The position the seek bar gives at `x`, wherever the pointer is up or down and clamped to
    /// the bar's ends: for dragging along it. `None` with no seek bar.
    pub fn seek_at(&self, text: &Text, size: (f32, f32), overlay: &Overlay, x: f32) -> Option<u64> {
        let controls = overlay.controls.as_ref()?;
        let seek = self.strip(text, size.0, overlay)?.seek?;
        Some(controls::seek_position(seek, controls, x))
    }

    fn keys_h(height: f32) -> f32 {
        (height * 0.18).clamp(60.0, 200.0)
    }

    /// How many parts the list shows at once in a frame `height` high, its text in `text`'s small
    /// size, out of `parts`: the list scrolls when there are more.
    pub fn part_rows(&self, text: &Text, height: f32, parts: usize) -> usize {
        let line_h = Self::panel_line_h(text);
        let room = height - Self::keys_h(height) - 8.0 - self.panel_y() - Panel::PAD;
        // Less one line for the heading and one for the buttons.
        let rows = ((room / line_h).floor() as usize).saturating_sub(2).max(1);
        rows.min(parts)
    }

    fn panel_line_h(text: &Text) -> f32 {
        text.small().line_height() + 6.0
    }

    fn panel_y(&self) -> f32 {
        self.top() + 6.0
    }

    /// Where the parts list lies in a frame `size` (width, height), its text in `text`'s small
    /// size.
    fn panel(&self, text: &Text, size: (f32, f32), overlay: &Overlay) -> Option<Panel> {
        if overlay.parts.is_empty() {
            return None;
        }
        let (width, height) = size;
        let small = text.small();
        let pad = Panel::PAD;
        let words = overlay.words();
        let key_w = overlay
            .parts
            .iter()
            .filter_map(|p| p.key)
            .map(|k| small.width(k.encode_utf8(&mut [0; 4])))
            .fold(0.0, f32::max)
            + pad;
        let names_only = overlay.parts_names_only;
        // A column is as wide as its box or its heading's picture, whatever the language.
        let box_w = if names_only {
            0.0
        } else {
            Self::box_side(text).max(Self::heading_side(text)) + pad
        };
        let lights = overlay.parts.iter().any(|p| p.sounding.is_some());
        let light_w = if lights {
            Self::light_side(text) + pad
        } else {
            0.0
        };
        let timeline_w = if overlay.timeline.is_some() {
            Self::timeline_w(width) + pad
        } else {
            0.0
        };
        let name_w = overlay
            .parts
            .iter()
            .map(|p| small.width(&p.name) + if p.sings { Self::note_w(text) } else { 0.0 })
            .fold(small.width(&words.msg("screen-part")), f32::max);
        let line_h = Self::panel_line_h(text);
        let count = overlay.parts.len();
        let rows = self.part_rows(text, height, count);
        let first = overlay.parts_first.min(count - rows);
        let heading_w = small.width(&Self::parts_heading(words, first, rows, count));
        let name_w = name_w.max(heading_w);
        let kind_w = Self::kind_w(text);
        let boxes = Self::BOXES.len() as f32;
        let reset_w = small
            .width(&words.msg("screen-reset"))
            .max(small.width(&words.msg("screen-reset-armed")))
            + 2.0 * pad;
        let play_all_w = small.width(&words.msg("screen-play-all")) + 2.0 * pad;
        let w = (key_w + boxes * box_w + light_w + timeline_w + kind_w + name_w + 2.0 * pad)
            .max(play_all_w + reset_w + 3.0 * pad)
            .min(width * Self::PANEL_SHARE);
        let h = (rows + 2) as f32 * line_h + pad;
        let x = (width - w - 8.0).max(0.0);
        let y = self.panel_y();
        let reset_y = y + pad / 2.0 + (rows + 1) as f32 * line_h;
        let play_x = x + pad + key_w;
        let light_x = play_x + boxes * box_w;
        Some(Panel {
            x,
            y,
            w,
            h,
            line_h,
            first,
            rows,
            play_x,
            mute_x: play_x + box_w,
            solo_x: play_x + 2.0 * box_w,
            light_x,
            timeline_x: light_x + light_w,
            timeline_w: overlay.timeline.map_or(0.0, |_| Self::timeline_w(width)),
            kind_x: light_x + light_w + timeline_w,
            name_x: light_x + light_w + timeline_w + kind_w,
            reset: FRect::new(x + w - pad - reset_w, reset_y + 2.0, reset_w, line_h - 4.0),
            play_all: FRect::new(
                x + w - 2.0 * pad - reset_w - play_all_w,
                reset_y + 2.0,
                play_all_w,
                line_h - 4.0,
            ),
        })
    }

    /// The width the piano rolls and the drum strip take from the left of a frame `size`: all of
    /// it with the parts list hidden, otherwise what the list's column leaves.
    fn roll_room(&self, text: &Text, size: (f32, f32), overlay: &Overlay) -> f32 {
        self.panel(text, size, overlay)
            .map_or(size.0, |panel| (panel.x - Panel::PAD).max(1.0))
    }

    /// The width of the parts list's timeline column in a window `width` wide: a share of it,
    /// within [`Screen::TIMELINE_W`], so a small window gives up some of it to the notes.
    fn timeline_w(width: f32) -> f32 {
        let (narrowest, widest) = Self::TIMELINE_W;
        (width * Self::TIMELINE_SHARE).clamp(narrowest, widest)
    }

    /// The side of a check box in the parts list.
    fn box_side(text: &Text) -> f32 {
        (text.small().line_height() * 0.85).max(8.0)
    }

    /// The side of the picture heading a column of boxes.
    fn heading_side(text: &Text) -> f32 {
        (text.small().line_height() * 0.9).max(8.0)
    }

    /// The words for the column of boxes the mouse is over, from its heading down to the last
    /// part in view, as a message id, with the column's left edge and width; `None` elsewhere,
    /// with only the names shown, or with no mouse.
    fn column_hint(
        &self,
        text: &Text,
        size: (f32, f32),
        overlay: &Overlay,
    ) -> Option<(&'static str, f32, f32)> {
        let (x, y) = overlay.pointer?;
        if overlay.parts_names_only {
            return None;
        }
        let panel = self.panel(text, size, overlay)?;
        if y < panel.line_y(0) || y >= panel.line_y(panel.rows + 1) {
            return None;
        }
        let box_w = panel.mute_x - panel.play_x;
        let columns = [panel.play_x, panel.mute_x, panel.solo_x];
        Self::BOXES
            .into_iter()
            .zip(columns)
            .find(|(_, left)| (*left..left + box_w).contains(&x))
            .map(|(id, left)| (id, left, box_w))
    }

    /// The room the sung line's note takes after a part's name: a gap, and the note's side.
    fn note_w(text: &Text) -> f32 {
        Self::NOTE_GAP + Self::note_side(text)
    }

    /// The room a part's kind picture takes before its name: the picture's side, and a gap.
    fn kind_w(text: &Text) -> f32 {
        Self::note_side(text) + Self::NOTE_GAP
    }

    /// The side of the note marking the part that plays the sung line, and of a part's kind
    /// picture.
    fn note_side(text: &Text) -> f32 {
        (text.small().line_height() * 0.8).max(8.0)
    }

    /// The side and width of a light in the parts list.
    fn light_side(text: &Text) -> f32 {
        (text.small().line_height() * 0.6).max(6.0)
    }

    /// The list's heading over the names: "Part", or which parts are in view when it scrolls.
    fn parts_heading(words: &Catalog, first: usize, rows: usize, count: usize) -> String {
        if rows < count {
            words
                .msg_with(
                    "screen-part-range",
                    &[
                        ("first", (first + 1).into()),
                        ("last", (first + rows).into()),
                        ("count", count.into()),
                    ],
                )
                .into_owned()
        } else {
            words.msg("screen-part").into_owned()
        }
    }

    /// What is at `(x, y)` in the parts list, in pixels of a frame `size` (width, height) whose
    /// text is drawn with `text`.
    pub fn panel_hit(
        &self,
        text: &Text,
        size: (f32, f32),
        overlay: &Overlay,
        x: f32,
        y: f32,
    ) -> Option<PanelHit> {
        let panel = self.panel(text, size, overlay)?;
        if x < panel.x || x > panel.x + panel.w || y < panel.line_y(0) {
            return None;
        }
        let inside = |r: FRect| (r.x..=r.x + r.w).contains(&x) && (r.y..=r.y + r.h).contains(&y);
        if inside(panel.reset) {
            return Some(PanelHit::Reset);
        }
        if inside(panel.play_all) {
            return Some(PanelHit::PlayAll);
        }
        let line = ((y - panel.line_y(0)) / panel.line_h) as usize;
        let part = line.checked_sub(1).filter(|p| *p < panel.rows)? + panel.first;
        Some(if (panel.mute_x..panel.solo_x).contains(&x) {
            PanelHit::Mute(part)
        } else if (panel.solo_x..panel.light_x).contains(&x) {
            PanelHit::Solo(part)
        } else if x >= panel.light_x {
            PanelHit::Name(part)
        } else {
            PanelHit::Play(part)
        })
    }

    /// Draws one frame at `now_us` into `canvas`, which is cleared first. The title, status and
    /// messages are drawn with `text`.
    pub fn draw(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        shown: Option<Shown>,
        now_us: u64,
        overlay: &Overlay,
    ) -> Result<(), sdl3::Error> {
        let (width, height) = canvas.output_size()?;
        let (width, height) = (width as f32, height as f32);
        let focus_hidden = shown.map(|s| self.focus_hidden(&s));
        // Only the rolls with a part on them are drawn, numbered from 0 in their order; `numbers`
        // keeps each one's own number, from 0, for its label and color.
        let rolls_set = shown.map_or(1, |s| s.rolls);
        let kept = shown.map(|s| self.rolls_kept(&s));
        let shown = shown.map(|s| Shown {
            hidden: focus_hidden.as_deref().unwrap_or(s.hidden),
            roll: kept.as_ref().map_or(s.roll, |(roll, _)| roll),
            rolls: kept
                .as_ref()
                .map_or(s.rolls, |(_, numbers)| numbers.len() as u8),
            ..s
        });
        let numbers: Vec<u8> = kept.as_ref().map_or_else(|| vec![0], |(_, n)| n.clone());
        let top = self.top();
        let keys_h = Self::keys_h(height);
        let hit_y = height - keys_h;

        canvas.set_draw_color(Color::RGB(18, 18, 24));
        canvas.clear();

        // The notes and keys take the width left of the parts list.
        let room = self.roll_room(text, (width, height), overlay);
        let drums = shown.and_then(|shown| self.drum_strip(text, overlay.words(), shown, room));
        let strip_w = drums.map_or(0.0, |d| d.width());
        // The drums alone on the screen: their lanes take the width, and there is no keyboard.
        let drums_only = drums.is_some_and(|d| d.detailed);
        let fit = shown
            .filter(|s| s.auto_fit && !drums_only)
            .map(|s| self.fitted_at(&s, now_us));
        let lay_out = |ranges: &[KeyRange]| {
            lay_out_rolls(
                ranges,
                strip_w,
                room - strip_w,
                keys_h * Self::MAX_WHITE_SHARE,
            )
        };
        let boards: Vec<Keyboard> = match &fit {
            _ if drums_only => vec![Keyboard::within(self.range, room, 0.0)],
            // Each roll glides between its sections' keys; laid out at either end, as a roll's
            // place depends on the keys of the rolls left of it.
            Some(fit) => {
                let from: Vec<KeyRange> = fit.rolls.iter().map(|g| g.from).collect();
                let to: Vec<KeyRange> = fit.rolls.iter().map(|g| g.to).collect();
                lay_out(&from)
                    .iter()
                    .zip(&lay_out(&to))
                    .zip(&fit.rolls)
                    .map(|((a, b), glide)| Keyboard::blend(a, b, glide.progress))
                    .collect()
            }
            None => lay_out(&shown.map_or_else(
                || vec![self.range],
                |s| self.roll_ranges(s.played, s.hidden, Place::of(&s)),
            )),
        };
        // The keyboards drawn: none when the drums are alone.
        let drawn: &[Keyboard] = if drums_only { &[] } else { &boards };
        // Which rolls have no melodic part on them, drawn dimmed.
        let empty: Vec<bool> = match shown {
            Some(s) if drawn.len() > 1 => self
                .roll_parts(s.played, s.hidden, Place::of(&s))
                .iter()
                .map(Vec::is_empty)
                .collect(),
            _ => vec![false; drawn.len()],
        };
        let mut lits = vec![Lit::default(); boards.len()];
        let held = shown.map_or(0, |s| s.held);
        let held_drums = shown.map_or(0, |s| s.held_drums);
        let muted_lanes = shown.map_or([false; DrumLane::ALL.len()], |s| s.muted_lanes);
        let solo_lanes = shown.map_or([false; DrumLane::ALL.len()], |s| s.solo_lanes);
        self.note_spots.borrow_mut().clear();

        if let Some(shown) = shown {
            if let Some(strip) = drums {
                draw_lane_guides(canvas, strip, top, hit_y)?;
            }
            for pair in drawn.windows(2) {
                draw_roll_gap(canvas, &pair[0], &pair[1], top, height)?;
            }
            // Octave guides: a faint line at each C.
            canvas.set_draw_color(Color::RGB(34, 34, 44));
            for board in drawn {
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
                now_us,
                lookahead_us: self.lookahead_us,
                drums,
                muted_lanes,
                names: shown.note_names,
                repeated_names: shown.repeated_names,
            };
            let frames: Vec<Frame> = boards
                .iter()
                .map(|keyboard| Frame { keyboard, ..frame })
                .collect();
            if shown.beat_lines {
                if !drums_only {
                    for frame in &frames {
                        roll_chords::draw_beats(canvas, frame, &shown.song.tempo_map)?;
                    }
                }
                // The drum lanes too, so a hit reads against the beat.
                if let Some(strip) = drums {
                    let span = (strip.x, strip.x + strip.width());
                    roll_chords::draw_beats_across(canvas, &frame, &shown.song.tempo_map, span)?;
                }
            }
            // The chords' lines under the notes, their names over them.
            if !drums_only {
                let none = vec![Vec::new(); frames.len()];
                self.draw_roll_chords(canvas, (text, Layer::Lines), &frames, &none, shown)?;
            }
            let mut boxes = self.draw_notes(canvas, &frames, shown, &mut lits)?;
            if drums_only {
                // No keys, so no notes on them to click.
                self.note_spots.borrow_mut().clear();
            }
            // Auto-fit's arrows too: a chord's name keeps clear of them as of the notes.
            if let Some(fit) = &fit {
                for ((frame, change), boxes) in frames.iter().zip(&fit.coming).zip(&mut boxes) {
                    if let Some(change) = change {
                        boxes.extend(fit_arrows(frame, *change));
                    }
                }
            }
            if !drums_only {
                self.draw_roll_chords(canvas, (text, Layer::Names), &frames, &boxes, shown)?;
            }
            if let Some(fit) = &fit {
                for (frame, change) in frames.iter().zip(&fit.coming) {
                    if let Some(change) = change {
                        draw_fit_change(canvas, frame, *change)?;
                    }
                }
            }
            // A drum hit lights its pad whichever roll its part is on.
            let (first, rest) = lits.split_at_mut(1);
            for other in rest {
                for (lane, hit) in first[0].lanes.iter_mut().zip(other.lanes) {
                    *lane = lane.or(hit);
                }
            }
            draw_loop_marks(canvas, &frame, shown.loop_marks, room)?;
            if let (Some(view), Some(row)) = (shown.lyrics, self.lyrics_row(width)) {
                draw_lyrics(canvas, view, shown.song, now_us, row)?;
            }
        }

        // The line notes reach.
        canvas.set_draw_color(Color::RGB(200, 200, 210));
        canvas.fill_rect(FRect::new(0.0, hit_y - 2.0, room, 2.0))?;

        for (board, lit) in drawn.iter().zip(&lits) {
            self.draw_keyboard(canvas, board, hit_y, keys_h, lit, held)?;
        }
        // Labeled whenever there are several rolls, as the Play boxes are colored then, even
        // with one drawn; and whenever a roll is named, or being named.
        let named = overlay.roll_names.iter().any(|n| !n.is_empty());
        let mut labels = self.roll_labels.borrow_mut();
        labels.clear();
        if rolls_set > 1 || named || overlay.roll_naming.is_some() {
            let icons = self.roll_icons(&overlay.parts, usize::from(rolls_set));
            let side = Self::note_side(text);
            for ((board, empty), &number) in drawn.iter().zip(&empty).zip(&numbers) {
                let color = Self::ROLL_COLORS[usize::from(number) % Self::ROLL_COLORS.len()];
                let icons = icons
                    .get(usize::from(number))
                    .map_or(&[][..], Vec::as_slice);
                let label = RollLabel {
                    number: u32::from(number) + 1,
                    name: overlay
                        .roll_names
                        .get(usize::from(number))
                        .map_or("", String::as_str),
                    typing: overlay.roll_naming == Some(number),
                    color,
                    icons,
                    side,
                };
                let spot = draw_roll_number(canvas, text, board, &label, *empty, (top, height))?;
                labels.push((spot, number));
            }
        }
        drop(labels);
        // The roll of the part under the parts list's cursor, framed where its notes fall, down
        // to the line they reach: the keys stay unframed.
        let cursor_roll = shown
            .and_then(|s| self.cursor_roll(overlay.parts_cursor, s.played, s.roll, drawn.len()));
        if let Some(board) = cursor_roll.and_then(|r| drawn.get(r)) {
            draw_roll_frame(canvas, board, top, hit_y - 2.0)?;
        }
        // A roll whose keys the window squeezes too narrow to read says so, rather than a roll
        // being refused: the player widens the window or takes a roll away.
        for board in drawn.iter().filter(|b| too_narrow(b)) {
            draw_too_narrow(canvas, text, overlay.words(), board, top)?;
        }
        if let Some(strip) = drums {
            let pads = Pads {
                lit: &lits[0],
                held: held_drums,
                muted: muted_lanes,
                solo: solo_lanes,
            };
            draw_pads(canvas, text, overlay.words(), strip, hit_y, keys_h, pads)?;
        }
        let drawn: Vec<bool> = shown.map_or_else(Vec::new, |s| {
            (0..overlay.parts.len())
                .map(|part| Self::drawn(part, s))
                .collect()
        });
        self.draw_parts(canvas, text, overlay, (width, height), rolls_set, &drawn)?;
        if let (Some(strip), Some(controls)) = (self.strip(text, width, overlay), &overlay.controls)
        {
            controls::draw(canvas, text, &strip, controls)?;
        }
        if shown.is_some()
            && let Some(hint) = self.keys_hint_rect(text, width, overlay)
        {
            draw_keys_hint(canvas, text, overlay.words(), hint)?;
        }
        self.draw_text(canvas, text, overlay, width, height, keys_h)?;
        if let Some(list) = &overlay.choices {
            ChoiceLayout::new(
                text,
                self.falling_area((width, height)),
                list,
                overlay.scale,
            )
            .draw(canvas, text, list)?;
        }
        if let Some(sheet) = &overlay.help {
            HelpLayout::new(text, self.help_area((width, height)), sheet)
                .draw(canvas, text, sheet)?;
        }
        Ok(())
    }

    /// The drum lane whose pad is at `(x, y)` in a frame `size` with `overlay` over it, when
    /// `shown` has the drum strip.
    pub fn pad_hit(
        &self,
        text: &Text,
        size: (f32, f32),
        overlay: &Overlay,
        shown: Shown,
        x: f32,
        y: f32,
    ) -> Option<DrumLane> {
        let focus_hidden = self.focus_hidden(&shown);
        let shown = Shown {
            hidden: &focus_hidden,
            ..shown
        };
        let strip = self.drum_strip(
            text,
            overlay.words(),
            shown,
            self.roll_room(text, size, overlay),
        )?;
        let hit_y = size.1 - Self::keys_h(size.1);
        if y < hit_y || y >= size.1 || x < strip.x || x >= strip.x + strip.width() {
            return None;
        }
        let slot = ((x - strip.x) / strip.lane_w) as usize;
        (slot < strip.slots()).then(|| strip.slot_lane(slot))
    }

    /// The drum strip, when the frame shows drums: a part with drums is played, or the song has
    /// drums and no part is played or [`Shown::drums_always`] is on. Its lanes are as wide as the
    /// widest label in `text`'s small size needs, narrower when the keys shown, on one roll or
    /// two, would otherwise get less than [`Screen::COMFORT_WHITE`] a white key, or with note names
    /// shown [`view::WHITE_FOR_NAMES`]; the pads' pictures shrink to fit, and their labels too,
    /// or turn sideways where shrinking would cramp them.
    fn drum_strip(
        &self,
        text: &Text,
        words: &Catalog,
        shown: Shown,
        width: f32,
    ) -> Option<DrumStrip> {
        if !self.shows_drums(shown.played, shown.hidden, shown.drums_always) {
            return None;
        }
        if !self.draws_melody(shown) {
            // The drums alone: a lane per sound, across the whole width.
            let slots = view::DrumSound::ALL.len() as f32;
            return Some(DrumStrip {
                x: 0.0,
                lane_w: width / slots,
                detailed: true,
            });
        }
        let small = text.small();
        let label_w = DrumLane::ALL
            .iter()
            .map(|lane| small.width(&words.msg(lane.name_id())))
            .fold(0.0, f32::max);
        let lanes = DrumLane::ALL.len() as f32;
        // The keys shown, on every roll, want a comfortable white key each; the lanes give up
        // their width to them, down to a narrow lane.
        let (whites, gaps) = self.keys_shown(shown);
        let keys_need = whites * Self::comfort(shown) + gaps;
        let room = ((width - keys_need) / lanes).max(Self::MIN_LANE);
        let lane_w = (label_w + 12.0)
            .max(36.0)
            .min(width * Self::DRUM_SHARE / lanes)
            .min(room);
        Some(DrumStrip {
            x: 0.0,
            lane_w,
            detailed: false,
        })
    }

    /// Whether the drum strip is shown with `played` the parts played: a part with drums is
    /// played, or `drums_always` is on and the song has drums, or the screen
    /// [watches](watches) and a part with drums is not `hidden`. With `hidden` the parts
    /// [drawn as hidden](Screen::focus_hidden), watching shows it only when a part with drums is
    /// drawn: the part in focus.
    fn shows_drums(&self, played: &[bool], hidden: &[bool], drums_always: bool) -> bool {
        let drums_played = played
            .iter()
            .zip(&self.drum_parts)
            .any(|(played, drums)| *played && *drums);
        let watched_drums = watches(played)
            && self
                .drum_parts
                .iter()
                .enumerate()
                .any(|(part, drums)| *drums && !hidden.get(part).copied().unwrap_or(false));
        drums_played || watched_drums || drums_always && self.has_drums
    }

    /// Whether a melodic note falls on any roll for `shown`: a part with melodic notes is drawn,
    /// played, or any while the screen [watches](watches), and not hidden. Without one the drums
    /// are alone on the screen.
    fn draws_melody(&self, shown: Shown) -> bool {
        let on = |of: &[bool], part: usize| of.get(part).copied().unwrap_or(false);
        let watching = watches(shown.played);
        (0..self.part_keys.len())
            .filter(|&part| self.part_keys[part].is_some() && !hidden(part, shown))
            .any(|part| watching || on(shown.played, part))
    }

    /// The parts drawn as hidden, by slot of `part_keys` (the parts, then the notes in no part):
    /// those hidden, every part on the first roll but the one in focus, and the notes in no part.
    fn focus_hidden(&self, shown: &Shown) -> Vec<bool> {
        let on = |of: &[bool], part: usize| of.get(part).copied().unwrap_or(false);
        let place = Place::of(shown);
        let parts = self.views.len();
        (0..=parts)
            .map(|part| {
                part == parts
                    || on(shown.hidden, part)
                    || part != shown.focus && place.roll(part) == 0
            })
            .collect()
    }

    /// The rolls of `shown` drawn: those with a melodic part on them, played or not, and the
    /// first when none has. As each part's roll among them, from 0 in their order, by part
    /// number; and each one's own roll, from 0. A roll with no part is left out of the screen
    /// rather than drawn empty, though it is still counted as a roll.
    fn rolls_kept(&self, shown: &Shown) -> (Vec<u8>, Vec<u8>) {
        let place = Place::of(shown);
        let mut used = vec![false; place.count];
        for part in (0..self.views.len()).filter(|&p| self.part_keys[p].is_some()) {
            used[place.roll(part)] = true;
        }
        if !used.contains(&true) {
            used[0] = true;
        }
        let numbers: Vec<u8> = (0..place.count)
            .filter(|&r| used[r])
            .map(|r| r as u8)
            .collect();
        let roll = (0..shown.roll.len())
            .map(|part| {
                // Past every kept roll, or on a dropped one: then the part has no melodic notes,
                // so any roll does; the first kept one at or before it.
                let own = place.roll(part) as u8;
                numbers.iter().rposition(|&n| n <= own).unwrap_or(0) as u8
            })
            .collect();
        (roll, numbers)
    }

    /// The roll drawn, among `drawn` rolls, that the part under the parts list's `cursor` falls
    /// on, with `roll` each part's roll among those drawn: framed, so the player sees which roll
    /// is the part's. None with one roll drawn, which needs no telling, none for a part not
    /// `played`, whose notes do not light its roll, and none for a part with no melodic notes,
    /// such as the drums, which falls on no roll.
    fn cursor_roll(
        &self,
        cursor: Option<usize>,
        played: &[bool],
        roll: &[u8],
        drawn: usize,
    ) -> Option<usize> {
        let part = cursor?;
        let melodic = self.part_keys.get(part).is_some_and(Option::is_some);
        (drawn > 1 && melodic && played.get(part).copied().unwrap_or(false))
            .then(|| usize::from(roll.get(part).copied().unwrap_or(0)))
            .filter(|&r| r < drawn)
    }

    /// The kind pictures over each of `rolls` piano rolls, beside its number: every melodic part
    /// of `parts` played on it, in the list's order, in the part's color when notes are colored by
    /// part. While no part is played at all, the screen [watches](watches) and every melodic part
    /// shows, dimmed. A drum part falls in the drum strip, on no roll, and a part on a roll past
    /// the last is on the last, where its notes fall.
    fn roll_icons(&self, parts: &[PartLine], rolls: usize) -> Vec<Vec<(PartKind, Rgb)>> {
        let mut icons = vec![Vec::new(); rolls];
        let Some(last) = rolls.checked_sub(1) else {
            return icons;
        };
        let melodic = |i: usize| self.part_keys.get(i).is_some_and(Option::is_some);
        let watching = !parts.iter().any(|part| part.played);
        let shown = |part: &PartLine| watching || part.played;
        for (_, part) in parts
            .iter()
            .enumerate()
            .filter(|&(i, part)| melodic(i) && shown(part))
        {
            let ink = part.color.unwrap_or((200, 200, 212));
            let ink = if part.played { ink } else { shade(ink, 0.4) };
            icons[usize::from(part.roll).min(last)].push((part.kind, ink));
        }
        icons
    }

    /// The parts whose keys each piano roll covers with `played` the parts played, `hidden` the
    /// parts hidden and `place` their rolls, as slots of `part_keys`, one list per roll: on each,
    /// its melodic parts played; while the screen [watches](watches), its parts not hidden,
    /// failing that all of its melodic parts. A roll with no melodic part played on it has none.
    fn roll_parts(&self, played: &[bool], hidden: &[bool], place: Place) -> Vec<Vec<usize>> {
        let on = |part: usize, flags: &[bool]| flags.get(part).copied().unwrap_or(false);
        let melodic = |part: &usize| self.part_keys[*part].is_some();
        let slots = 0..self.part_keys.len();
        let watching = watches(played);
        (0..place.count)
            .map(|roll| {
                let mine: Vec<usize> = slots
                    .clone()
                    .filter(melodic)
                    .filter(|&part| place.roll(part) == roll)
                    .collect();
                if !watching {
                    return mine.into_iter().filter(|&part| on(part, played)).collect();
                }
                let drawn: Vec<usize> = mine
                    .iter()
                    .copied()
                    .filter(|&part| !on(part, hidden))
                    .collect();
                if drawn.is_empty() { mine } else { drawn }
            })
            .collect()
    }

    /// The most white keys every roll shows together for `shown` at any moment of the song,
    /// over the whole song or, with auto-fit, section by section; and the room the gaps between
    /// the rolls take, in pixels.
    fn keys_shown(&self, shown: Shown) -> (f32, f32) {
        let ranges = self.roll_ranges(shown.played, shown.hidden, Place::of(&shown));
        let whites: u16 = if shown.auto_fit {
            self.with_fitted(&shown, widest_together)
        } else {
            ranges.iter().map(KeyRange::white_keys).sum()
        };
        let gaps = ranges.len().saturating_sub(1) as f32 * Self::ROLL_GAP;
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

    /// The keys of each piano roll over the whole song, each covering the keys of its
    /// [parts](Screen::roll_parts): with one roll, in whole octaves of at least three (the
    /// screen's range with no melodic note); with more, each C to C over only its own keys, and
    /// [`Screen::EMPTY_ROLL`] for a roll with no melodic part.
    fn roll_ranges(&self, played: &[bool], hidden: &[bool], place: Place) -> Vec<KeyRange> {
        let parts = self.roll_parts(played, hidden, place);
        if parts.len() <= 1 {
            let keys = parts.first().and_then(|parts| self.keys_of(parts));
            return vec![keys.map_or(self.range, |(lo, hi)| KeyRange::around(lo, hi))];
        }
        parts
            .iter()
            .map(|parts| {
                self.keys_of(parts)
                    .map_or(Self::EMPTY_ROLL, |(lo, hi)| KeyRange::fitting(lo, hi))
            })
            .collect()
    }

    /// As [`Screen::roll_ranges`], at `now_us` with auto-fit on: each roll's keys are those of
    /// the [section](Sections) of the song it is in, made once for each choice of parts, gliding
    /// between sections; with the change of keys each roll has coming into view, if any.
    fn fitted_at(&self, shown: &Shown, now_us: u64) -> FitNow {
        let until = now_us + self.lookahead_us;
        self.with_fitted(shown, |rolls| FitNow {
            rolls: rolls.iter().map(|s| s.glide_at(now_us)).collect(),
            coming: rolls
                .iter()
                .map(|s| s.change_within(now_us, until))
                .collect(),
        })
    }

    /// Calls `f` with each roll's [sections](Sections) for `shown`, made once for each choice of
    /// parts.
    fn with_fitted<R>(&self, shown: &Shown, f: impl FnOnce(&[Sections]) -> R) -> R {
        let place = Place::of(shown);
        let key = (
            shown.played.to_vec(),
            shown.hidden.to_vec(),
            shown.roll.to_vec(),
            shown.rolls,
        );
        let mut fitted = self.fitted.borrow_mut();
        if fitted.as_ref().is_none_or(|f| f.key != key) {
            let ranges = self.roll_ranges(shown.played, shown.hidden, place);
            let parts = self.roll_parts(shown.played, shown.hidden, place);
            let several = ranges.len() > 1;
            let sections = |parts: &[usize], whole: KeyRange| {
                let notes = parts
                    .iter()
                    .flat_map(|&part| self.part_notes[part].iter().copied());
                // Beside other rolls, one with no note in view for a while (a long rest, or past
                // its last note) shrinks to the empty roll's octave, leaving the others its room;
                // alone, it keeps its keys.
                let (fit, idle): (fn(u8, u8) -> KeyRange, _) = if several {
                    (KeyRange::fitting, Self::EMPTY_ROLL)
                } else {
                    (KeyRange::around, whole)
                };
                Sections::new(
                    notes,
                    self.duration_us,
                    self.lookahead_us,
                    fit,
                    (whole, idle),
                )
            };
            *fitted = Some(Fitted {
                rolls: parts
                    .iter()
                    .zip(ranges)
                    .map(|(parts, whole)| sections(parts, whole))
                    .collect(),
                key,
            });
        }
        f(&fitted.as_ref().expect("made above").rolls)
    }

    /// Draws the notes of the parts the player plays, or the part in focus when they play none
    /// ([watching](watches)), each part on its roll, lighting the keys of that roll: a roll with
    /// no part played on it shows no notes. With [`Shown::drums_always`], the drum notes of the
    /// parts not drawn so, hidden or out of focus included, are drawn dimmed too, under the rest,
    /// as a guide. Otherwise a part hidden and not played is drawn in none of these ways.
    ///
    /// Returns the boxes drawn on each roll, by frame, for the chords' names to keep clear of.
    fn draw_notes(
        &self,
        canvas: &mut WindowCanvas,
        frames: &[Frame],
        shown: Shown,
        lits: &mut [Lit],
    ) -> Result<Vec<Vec<FRect>>, sdl3::Error> {
        let mut boxes = vec![Vec::new(); frames.len()];
        // One roll per frame: a part on a roll past them falls on the last.
        let place = Place {
            count: frames.len(),
            ..Place::of(&shown)
        };
        // A part's notes fall in one color, played or not, as its name's chip is drawn: a color
        // that changed at every click read as another part.
        let look = Look::Dim;
        let [guide, by_part] = self.sort_notes(shown, frames[0].now_us);
        // Each list with its look, and whether it holds guides.
        let layers = [(&guide, Look::Dim, true), (&by_part, look, false)];
        for (layer, keys, part) in draw_order(layers.len(), self.views.len() + 1) {
            let (lists, look, is_guide) = layers[layer];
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
                    part_color: (part < self.views.len())
                        .then(|| self.part_colors.get(part).copied())
                        .flatten(),
                },
                keys,
            };
            // Guides fall in the drum strip, which every frame shares: the first draws them.
            let roll = if is_guide { 0 } else { place.roll(part) };
            view.draw(canvas, &frames[roll], notes, starts, paint, &mut lits[roll])?;
            // Once a part, in its first pass, which finds both passes' boxes.
            if !is_guide && keys == Keys::White {
                boxes[roll].extend(note_boxes(&frames[roll], notes));
            }
            // In the order drawn, so the last spot holding a point is the note on top there.
            if !is_guide && part < self.views.len() {
                self.note_spots
                    .borrow_mut()
                    .extend(pass_boxes(&frames[roll], notes, keys).map(|spot| (spot, part)));
            }
        }
        Ok(boxes)
    }

    /// The `layer` of the chords [`Shown::roll_chords`] asks for, across each roll of `frames`:
    /// the song's chart on every roll, or on each the chords of the part drawn on it that names
    /// chords longest. Each name keeps clear of its roll's `boxes`, by frame.
    fn draw_roll_chords(
        &self,
        canvas: &mut WindowCanvas,
        (text, layer): (&Text, Layer),
        frames: &[Frame],
        boxes: &[Vec<FRect>],
        shown: Shown,
    ) -> Result<(), sdl3::Error> {
        match shown.roll_chords {
            RollChords::Off => {}
            RollChords::Chart => {
                let Some(frame) = frames.first() else {
                    return Ok(());
                };
                let marks = &shown.song.chord_marks;
                // The chord before the view too: its name may be repeated in it.
                let first = marks
                    .partition_point(|m| m.time_us < frame.now_us)
                    .saturating_sub(1);
                let until = frame.now_us + frame.lookahead_us;
                let in_view: Vec<(u64, u64, &str)> = marks[first..]
                    .iter()
                    .enumerate()
                    .take_while(|(_, m)| m.time_us <= until)
                    .map(|(i, m)| {
                        // A chart's chord lasts until the next, the last until the song ends.
                        let end = marks
                            .get(first + i + 1)
                            .map_or(shown.song.duration_us, |n| n.time_us);
                        (m.time_us, end, m.symbol.as_str())
                    })
                    .collect();
                let map = &shown.song.tempo_map;
                for (frame, boxes) in frames.iter().zip(boxes) {
                    roll_chords::draw(
                        canvas,
                        (text, layer),
                        frame,
                        boxes,
                        &in_view,
                        (map, shown.last_chord),
                    )?;
                }
            }
            RollChords::Detected | RollChords::Struck => {
                let marks = if shown.roll_chords == RollChords::Struck {
                    &self.part_chords_struck
                } else {
                    &self.part_chords
                };
                let place = Place::of(&shown);
                let on_rolls = self.roll_parts(shown.played, shown.hidden, place);
                for ((frame, parts), boxes) in frames.iter().zip(&on_rolls).zip(boxes) {
                    let named = |p: &&usize| self.part_chords_us.get(**p).copied().unwrap_or(0);
                    let Some(&part) = parts.iter().filter(|p| named(p) > 0).max_by_key(named)
                    else {
                        continue;
                    };
                    roll_chords::draw(
                        canvas,
                        (text, layer),
                        frame,
                        boxes,
                        &marks[part],
                        (&shown.song.tempo_map, shown.last_chord),
                    )?;
                }
            }
        }
        Ok(())
    }

    /// The notes falling at `now_us`, sorted for [`Screen::draw_notes`] into the guide drums and
    /// the notes drawn, each as one list per part and then one for notes in no part.
    fn sort_notes(&self, shown: Shown, now_us: u64) -> [Falling; 2] {
        let watching = watches(shown.played);
        let [mut guide, mut by_part] = std::array::from_fn(|_| Falling::new(self.views.len() + 1));
        let until = now_us + self.lookahead_us;
        // From a moment back, so a drum hit shorter than a frame still lights its pad.
        let from = now_us.saturating_sub(DrumLanes::FLASH_US);
        for (i, note) in shown.song.notes_between(from, until) {
            let part = shown.parts.note_part.get(i).copied().unwrap_or(NO_PART);
            let played = shown
                .played
                .get(usize::from(part))
                .copied()
                .unwrap_or(false);
            let list = usize::from(part).min(self.views.len());
            let starts = self.run_starts.get(i).copied().unwrap_or(true);
            // A part out of focus counts as hidden: its drums still fall as a guide.
            if hidden(list, shown) || !(watching || played) {
                if shown.drums_always && note.drums {
                    guide.push(list, *note, starts);
                }
                continue;
            }
            let mut note = *note;
            if !note.drums {
                note.key = (i16::from(note.key) + i16::from(shown.transpose)).clamp(0, 127) as u8;
            }
            by_part.push(list, note, starts);
        }
        [guide, by_part]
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

    fn draw_parts(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        overlay: &Overlay,
        size: (f32, f32),
        rolls: u8,
        drawn: &[bool],
    ) -> Result<(), sdl3::Error> {
        let Some(panel) = self.panel(text, size, overlay) else {
            return Ok(());
        };
        let small = text.small();
        // Its own column beside the rolls, a shade off the background.
        canvas.set_draw_color(Color::RGB(24, 24, 32));
        canvas.fill_rect(FRect::new(panel.x, panel.y, panel.w, panel.h))?;

        let box_w = panel.mute_x - panel.play_x;
        let text_y = |line: usize| panel.line_y(line) + 3.0;
        let heading = Color::RGB(140, 140, 150);
        let columns = [panel.play_x, panel.mute_x, panel.solo_x];
        let switches = !overlay.parts_names_only;
        if switches && overlay.play_all {
            // The Play column, tinted from its heading to the last part in view: every Play box
            // belongs to the Play all mode while it is on.
            canvas.set_draw_color(rgb(shade(Self::PLAY_ALL_INK, 0.22)));
            let top = panel.line_y(0);
            let bottom = panel.line_y(panel.rows + 1);
            canvas.fill_rect(FRect::new(panel.play_x, top, box_w, bottom - top))?;
        }
        let words = overlay.words();
        let hint = self.column_hint(text, size, overlay);
        let picture = Self::heading_side(text);
        let picture_y = panel.line_y(0) + (panel.line_h - picture) / 2.0;
        for (kind, column) in pictures::Heading::ALL
            .into_iter()
            .zip(columns)
            .filter(|_| switches)
        {
            let ink = if overlay.play_all && column == panel.play_x {
                Self::PLAY_ALL_INK
            } else if hint.is_some_and(|(_, left, _)| left == column) {
                (220, 220, 230)
            } else {
                (140, 140, 150)
            };
            let rect = FRect::new(
                column + (box_w - picture) / 2.0,
                picture_y,
                picture,
                picture,
            );
            pictures::heading(canvas, rect, kind, ink)?;
        }
        let count = overlay.parts.len();
        let names = Self::parts_heading(words, panel.first, panel.rows, count);
        small.draw(canvas, &names, panel.name_x, text_y(0), heading)?;
        // Play all and Reset, under the parts: buttons as the control strip's are, Play all lit
        // while its mode is on, Reset lit and asking while it waits for a second click.
        let plain: (Rgb, Rgb, Rgb) = ((40, 40, 52), (72, 72, 88), (190, 190, 200));
        let lit = |color: Rgb| (color, color, (24, 22, 28));
        let play_all = if overlay.play_all {
            lit(Self::PLAY_ALL_INK)
        } else {
            plain
        };
        let reset = if overlay.reset_armed {
            (words.msg("screen-reset-armed"), lit(Self::RESET_ARMED_INK))
        } else {
            (words.msg("screen-reset"), plain)
        };
        // The view put back, left of Play all, cut where the button starts.
        if let Some(view) = &overlay.view {
            let previous = canvas.clip_rect();
            let room = (panel.play_all.x - panel.x - Panel::PAD).max(1.0);
            canvas.set_clip_rect(sdl3::rect::Rect::new(
                panel.x as i32,
                panel.play_all.y as i32,
                room as u32,
                panel.play_all.h.max(1.0) as u32,
            ));
            let y = panel.play_all.y + (panel.play_all.h - small.line_height()) / 2.0;
            small.draw(
                canvas,
                &words.msg_with("screen-view", &[("name", view.as_str().into())]),
                panel.x + Panel::PAD,
                y,
                rgb(Self::VIEW_INK),
            )?;
            canvas.set_clip_rect(previous);
        }
        for (rect, label, (fill, edge, ink)) in [
            (panel.play_all, words.msg("screen-play-all"), play_all),
            (panel.reset, reset.0, reset.1),
        ] {
            let label = &*label;
            canvas.set_draw_color(rgb(fill));
            canvas.fill_rect(rect)?;
            canvas.set_draw_color(rgb(edge));
            canvas.draw_rect(rect)?;
            let x = rect.x + (rect.w - small.width(label)) / 2.0;
            let y = rect.y + (rect.h - small.line_height()) / 2.0;
            small.draw(canvas, label, x, y, rgb(ink))?;
        }
        // Names longer than the list is wide are cut at its edge.
        let previous = canvas.clip_rect();
        canvas.set_clip_rect(sdl3::rect::Rect::new(
            panel.x as i32,
            panel.y as i32,
            (panel.w - Panel::PAD / 2.0).max(1.0) as u32,
            panel.h as u32,
        ));
        let side = Self::light_side(text);
        let soloing = overlay.parts.iter().any(|p| p.solo);
        let in_view = overlay.parts.iter().enumerate().skip(panel.first);
        for (line, (i, part)) in (1..).zip(in_view.take(panel.rows)) {
            if overlay.parts_cursor == Some(i) {
                canvas.set_draw_color(Color::RGB(52, 52, 70));
                let y = panel.line_y(line);
                canvas.fill_rect(FRect::new(panel.x, y, panel.w, panel.line_h))?;
            }
            // Silent when muted, or while another part is soloed.
            let silent = part.muted || soloing && !part.solo;
            let state: Rgb = match (part.played, silent) {
                (true, _) => (255, 220, 120),
                (false, false) => (170, 170, 180),
                (false, true) => (100, 100, 110),
            };
            if let Some(key) = part.key {
                let key = key.encode_utf8(&mut [0; 4]).to_owned();
                small.draw(canvas, &key, panel.x + Panel::PAD, text_y(line), rgb(state))?;
            }
            let box_y = panel.line_y(line) + (panel.line_h - side) / 2.0;
            let check = Self::box_side(text);
            let check_y = panel.line_y(line) + (panel.line_h - check) / 2.0;
            for (on, column, fill) in [
                (part.muted, panel.mute_x, (230, 110, 110)),
                (part.solo, panel.solo_x, (110, 190, 250)),
            ]
            .into_iter()
            .filter(|_| switches)
            {
                let rect = FRect::new(column + (box_w - check) / 2.0, check_y, check, check);
                let (colors, mark) = if on {
                    ((fill, fill, (24, 22, 28)), pictures::Mark::Check)
                } else {
                    (((38, 38, 50), (88, 88, 104), fill), pictures::Mark::None)
                };
                pictures::check_box(canvas, rect, colors, mark)?;
            }
            if switches {
                let rect = FRect::new(panel.play_x + (box_w - check) / 2.0, check_y, check, check);
                let on_screen = drawn.get(i).copied().unwrap_or(part.played);
                Self::draw_play_box(canvas, text, rect, part, rolls, overlay.play_all, on_screen)?;
            }
            // With notes in the part's own color, the name sits on a chip in the color of its
            // notes, the same whether it is played or not, so the two are matched at a glance; a
            // part played is told by its writing, brighter, and a silent part's is dimmed.
            let name = match part.color {
                Some(color) => {
                    let (fill, edge) = view::note_box(color, Look::Dim, false);
                    let chip = FRect::new(
                        panel.name_x - 3.0,
                        panel.line_y(line) + 1.0,
                        small.width(&part.name) + 6.0,
                        panel.line_h - 2.0,
                    );
                    canvas.set_draw_color(rgb(fill));
                    canvas.fill_rect(chip)?;
                    canvas.set_draw_color(rgb(edge));
                    canvas.draw_rect(chip)?;
                    let ink = chip_ink(text_on(fill), part.played);
                    if silent { shade(ink, 0.6) } else { ink }
                }
                None => state,
            };
            if let Some(sounding) = part.sounding {
                let lit = part.color.unwrap_or((120, 230, 120));
                let fill = match (sounding, silent) {
                    (false, _) => (40, 40, 50),
                    (true, false) => lit,
                    (true, true) => shade(lit, 0.5),
                };
                let center = (panel.light_x + side / 2.0, box_y + side / 2.0);
                pictures::disc(canvas, center, side / 2.0, fill, (110, 110, 120))?;
            }
            if let Some(now_us) = overlay.timeline {
                let row = FRect::new(
                    panel.timeline_x,
                    panel.line_y(line) + 3.0,
                    panel.timeline_w,
                    panel.line_h - 6.0,
                );
                let color = part.color.unwrap_or((150, 150, 170));
                // One color whether the part is played or not, as its name's chip.
                let ink = shade(color, if silent { 0.35 } else { 0.6 });
                let bins = self
                    .activity
                    .get(i)
                    .copied()
                    .unwrap_or([0.0; TIMELINE_BINS]);
                self.draw_timeline(canvas, row, &bins, ink, now_us)?;
            }
            let kind_side = Self::note_side(text);
            let kind_y = panel.line_y(line) + (panel.line_h - kind_side) / 2.0;
            // In the part's own color when notes are colored by part, as its chip; else as its
            // name is written.
            let kind_ink = match part.color {
                Some(color) => shade(color, if silent { 0.5 } else { 1.0 }),
                None => state,
            };
            let kind_rect = FRect::new(panel.kind_x, kind_y, kind_side, kind_side);
            pictures::kind(canvas, kind_rect, part.kind, kind_ink)?;
            small.draw(canvas, &part.name, panel.name_x, text_y(line), rgb(name))?;
            if part.sings {
                let side = Self::note_side(text);
                let x = panel.name_x + small.width(&part.name) + Self::NOTE_GAP;
                let y = panel.line_y(line) + (panel.line_h - side) / 2.0;
                let ink = shade(Self::NOTE_INK, if silent { 0.5 } else { 1.0 });
                pictures::note(canvas, FRect::new(x, y, side, side), ink)?;
            }
        }
        canvas.set_clip_rect(previous);
        // The column's word under the mouse, as a tooltip: the headings are pictures.
        if let (Some((id, left, column_w)), Some((_, y))) = (hint, overlay.pointer) {
            let label = words.msg(id);
            let w = small.width(&label) + Panel::PAD;
            let h = small.line_height() + 4.0;
            let x = (left + (column_w - w) / 2.0).clamp(0.0, (size.0 - w).max(0.0));
            let y = (y + panel.line_h).min(size.1 - h);
            let rect = FRect::new(x, y, w, h);
            canvas.set_draw_color(Color::RGB(52, 52, 70));
            canvas.fill_rect(rect)?;
            canvas.set_draw_color(Color::RGB(110, 110, 130));
            canvas.draw_rect(rect)?;
            let ink = Color::RGB(220, 220, 230);
            small.draw(canvas, &label, x + Panel::PAD / 2.0, y + 2.0, ink)?;
        }
        Ok(())
    }

    /// Draws `part`'s Play box in `rect`, which also says which of the `rolls` it falls on. Played,
    /// it is filled: with its roll's color and number when there are several rolls, otherwise
    /// checked, in the Play all mode's color while that is on. Not played, it is empty, its roll's
    /// number still written in the roll's color with several rolls; and darkly filled when its
    /// notes fall all the same (`on_screen`), the part in focus while none is played.
    fn draw_play_box(
        canvas: &mut WindowCanvas,
        text: &Text,
        rect: FRect,
        part: &PartLine,
        rolls: u8,
        play_all: bool,
        on_screen: bool,
    ) -> Result<(), sdl3::Error> {
        let dark: Rgb = (24, 22, 28);
        let roll = Self::roll_color(part.roll, rolls);
        let fill = roll.unwrap_or(if play_all {
            Self::PLAY_ALL_INK
        } else {
            (255, 220, 120)
        });
        let (colors, ink) = if part.played {
            ((fill, fill, dark), dark)
        } else if on_screen {
            let dim = shade(fill, Self::WATCHED_PLAY);
            ((dim, dim, dark), shade(fill, 0.9))
        } else {
            let edge = roll.map_or((88, 88, 104), |c| shade(c, 0.6));
            (((38, 38, 50), edge, dark), shade(fill, 0.9))
        };
        if roll.is_none() {
            let mark = if part.played {
                pictures::Mark::Check
            } else {
                pictures::Mark::None
            };
            return pictures::check_box(canvas, rect, colors, mark);
        }
        pictures::check_box(canvas, rect, colors, pictures::Mark::None)?;
        let small = text.small();
        let number = (u32::from(part.roll) + 1).to_string();
        let x = rect.x + (rect.w - small.width(&number)) / 2.0;
        let y = rect.y + (rect.h - small.line_height()) / 2.0;
        small.draw(canvas, &number, x, y, rgb(ink))
    }

    /// Draws one part's row of the timeline in `row`: a bar over each stretch of the song where
    /// it plays, standing from the row's foot as high as `bins` says, in `ink`, and a line at
    /// `now_us`.
    fn draw_timeline(
        &self,
        canvas: &mut WindowCanvas,
        row: FRect,
        bins: &[f32; TIMELINE_BINS],
        ink: Rgb,
        now_us: u64,
    ) -> Result<(), sdl3::Error> {
        canvas.set_draw_color(Color::RGB(32, 32, 42));
        canvas.fill_rect(row)?;
        let bin_w = row.w / TIMELINE_BINS as f32;
        canvas.set_draw_color(rgb(ink));
        // Each stretch from where the last one ended, so no seams show between them.
        for (at, height) in bins.iter().copied().enumerate() {
            if height <= 0.0 {
                continue;
            }
            let x = (row.x + at as f32 * bin_w).round();
            let w = (row.x + (at + 1) as f32 * bin_w).round() - x;
            let h = (row.h * height).round().max(1.0);
            canvas.fill_rect(FRect::new(x, row.y + row.h - h, w, h))?;
        }
        let progress = now_us as f32 / self.duration_us.max(1) as f32;
        let x = row.x + progress.clamp(0.0, 1.0) * (row.w - 1.0);
        canvas.set_draw_color(Color::RGB(240, 240, 250));
        canvas.fill_rect(FRect::new(x, row.y - 2.0, 1.5, row.h + 4.0))?;
        Ok(())
    }

    fn draw_text(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        overlay: &Overlay,
        width: f32,
        height: f32,
        keys_h: f32,
    ) -> Result<(), sdl3::Error> {
        let line_h = text.line_height();
        let y = Self::TITLE_Y;
        let white = Color::RGB(230, 230, 235);
        let title = Self::title_shown(text, width, overlay);
        text.draw(canvas, &title, 8.0, y, white)?;
        let status_x = Self::status_x(text, width, &overlay.status);
        text.draw(canvas, &overlay.status, status_x, y, white)?;

        let lines = overlay.message.len() as f32;
        let mut y = (height - keys_h) / 2.0 - lines * (line_h + 8.0) / 2.0;
        for line in &overlay.message {
            let x = (width - text.width(line)) / 2.0;
            text.draw(canvas, line, x, y, Color::RGB(255, 220, 120))?;
            y += line_h + 8.0;
        }
        Ok(())
    }
}

/// The order the note lists are drawn in, as (layer, keys, part), for `layers` layers of
/// `parts` lists each: layer by layer, so a brighter layer covers a dimmer one; in each, the
/// white-key notes of every part before the black-key notes of any, so a black-key note,
/// narrower, is never hidden under another part's white-key note; and part by part in a pass.
/// The writing on a part's name chip, from `ink`, the color that reads on the chip: white while
/// the part is `played`, a step grayer otherwise, so a part played stands out by its name alone.
fn chip_ink(ink: Rgb, played: bool) -> Rgb {
    if played {
        (255, 255, 255)
    } else {
        shade(ink, 0.78)
    }
}

/// Draws the keys hint in `rect`, a dim button, so it reads as something to press or click.
fn draw_keys_hint(
    canvas: &mut WindowCanvas,
    text: &Text,
    words: &Catalog,
    rect: FRect,
) -> Result<(), sdl3::Error> {
    let hint = words.msg("screen-keys-hint");
    canvas.set_draw_color(Color::RGB(36, 36, 46));
    canvas.fill_rect(rect)?;
    canvas.set_draw_color(Color::RGB(72, 72, 88));
    canvas.draw_rect(rect)?;
    let small = text.small();
    let x = rect.x + (rect.w - small.width(&hint)) / 2.0;
    let y = rect.y + (rect.h - small.line_height()) / 2.0;
    small.draw(canvas, &hint, x, y, Color::RGB(190, 190, 200))
}

/// How many stretches of the song the parts list's timeline marks.
const TIMELINE_BINS: usize = 96;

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

fn draw_order(layers: usize, parts: usize) -> impl Iterator<Item = (usize, Keys, usize)> {
    (0..layers).flat_map(move |layer| {
        Keys::PASSES
            .into_iter()
            .flat_map(move |keys| (0..parts).map(move |part| (layer, keys, part)))
    })
}

/// Whether the screen watches, with `played` the parts played: no part is played at all, so the
/// part in focus is drawn rather than nothing. Otherwise only the parts played fall, on any roll.
fn watches(played: &[bool]) -> bool {
    !played.iter().any(|p| *p)
}

/// Which piano roll each part falls on, and how many there are.
#[derive(Debug, Clone, Copy)]
struct Place<'a> {
    /// Each part's roll, by part number, from 0.
    rolls: &'a [u8],
    /// How many rolls there are: at least one.
    count: usize,
}

impl<'a> Place<'a> {
    /// The rolls `shown` puts its parts on.
    fn of(shown: &Shown<'a>) -> Self {
        Self {
            rolls: shown.roll,
            count: usize::from(shown.rolls.max(1)),
        }
    }

    /// The roll `part` falls on: the first for a part past the list, such as the notes in no
    /// part, and the last for one past the rolls.
    fn roll(&self, part: usize) -> usize {
        self.rolls
            .get(part)
            .map_or(0, |&roll| usize::from(roll).min(self.count - 1))
    }
}

/// Lays the rolls' keys out in the `width` pixels from `left`, left to right in the order of
/// `ranges`, [`Screen::ROLL_GAP`] apart, every white key as wide, no wider than `max_white`, and
/// all centered together when that leaves room. One roll is centered on its own.
fn lay_out_rolls(ranges: &[KeyRange], left: f32, width: f32, max_white: f32) -> Vec<Keyboard> {
    if let [range] = ranges {
        return vec![Keyboard::centered(*range, left, width, max_white)];
    }
    let gaps = ranges.len().saturating_sub(1) as f32 * Screen::ROLL_GAP;
    let whites: f32 = ranges.iter().map(|r| f32::from(r.white_keys())).sum();
    let white = ((width - gaps).max(1.0) / whites.max(1.0)).min(max_white);
    let used = white * whites + gaps;
    let mut x = left + ((width - used) / 2.0).max(0.0);
    ranges
        .iter()
        .map(|&range| {
            let w = white * f32::from(range.white_keys());
            let board = Keyboard::within(range, x, w);
            x += w + Screen::ROLL_GAP;
            board
        })
        .collect()
}

/// What labels a roll at its top left: its number, from 1, on a chip in its color, its name, and
/// the kind pictures of the parts on it, `side` pixels square, after the chip.
struct RollLabel<'a> {
    number: u32,
    /// The name the player gave it; empty for none.
    name: &'a str,
    /// Whether its name is being typed: drawn with a caret, even empty.
    typing: bool,
    color: Rgb,
    icons: &'a [(PartKind, Rgb)],
    side: f32,
}

/// Draws `label` at the top left of a roll's falling area (`top` down to `bottom`) over `board`;
/// a roll with no melodic part played on it, `empty`, is shaded too. A name too long for the
/// roll's width is cut short with an ellipsis, and the pictures that do not fit after it are left
/// out. Returns where the label is, chip and band.
fn draw_roll_number(
    canvas: &mut WindowCanvas,
    text: &Text,
    board: &Keyboard,
    label: &RollLabel,
    empty: bool,
    (top, bottom): (f32, f32),
) -> Result<FRect, sdl3::Error> {
    let (left, right) = board.edges();
    if empty {
        canvas.set_blend_mode(BlendMode::Blend);
        canvas.set_draw_color(Color::RGBA(12, 12, 16, 150));
        canvas.fill_rect(FRect::new(left, top, right - left, bottom - top))?;
        canvas.set_blend_mode(BlendMode::None);
    }
    let small = text.small();
    let number = label.number.to_string();
    let pad = 4.0;
    let chip = FRect::new(
        left + pad,
        top + pad,
        small.width(&number) + 2.0 * pad,
        small.line_height() + pad,
    );
    canvas.set_draw_color(rgb(label.color));
    canvas.fill_rect(chip)?;
    small.draw(
        canvas,
        &number,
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
        return Ok(chip);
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
    for (n, &(kind, ink)) in label.icons[..shown].iter().enumerate() {
        let x = band.x + name_w + pad + n as f32 * step;
        pictures::kind(canvas, FRect::new(x, y, label.side, label.side), kind, ink)?;
    }
    Ok(FRect::new(chip.x, chip.y, chip.w + band.w, chip.h))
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

/// The room between two rolls: darker than the falling area, from its top to the bottom of
/// the keys, so the rolls read apart.
/// The narrowest a white key gets before its roll says it is too narrow, in pixels: below it the
/// keys' names and the notes over them no longer read.
const NARROW_WHITE: f32 = 12.0;

/// What a roll too narrow says, longest first, as message ids: the first that fits its width is
/// drawn, and a `!` when none does.
const TOO_NARROW: [&str; 2] = ["screen-too-narrow-long", "screen-too-narrow-short"];

/// Whether `board`'s white keys are narrower than [`NARROW_WHITE`].
fn too_narrow(board: &Keyboard) -> bool {
    board.white_width() < NARROW_WHITE
}

/// Warns across the top of a roll too narrow, under its number: an amber band with the longest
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
    // Below the roll's number chip, which is a line and two pads tall from `top + pad`.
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

/// How thick the frame around the cursor part's roll is, in pixels: it sits in the gap beside
/// the roll, [`Screen::ROLL_GAP`] wide, so it covers no key.
const ROLL_FRAME: f32 = 3.0;

/// Frames `board`'s roll, from `top` down to `bottom`, the line its notes reach, just outside its
/// edges, as the roll of the part under the parts list's cursor.
fn draw_roll_frame(
    canvas: &mut WindowCanvas,
    board: &Keyboard,
    top: f32,
    bottom: f32,
) -> Result<(), sdl3::Error> {
    let (left, right) = board.edges();
    canvas.set_draw_color(Color::RGB(150, 150, 235));
    for i in 0..ROLL_FRAME as i32 {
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

fn draw_roll_gap(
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
/// it above its name, in [`held_mark`]'s color. The key keeps its fill, so a key lit by a note and held
/// shows both: the player's key matches the note's.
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
    let right = strip.x + strip.width();
    canvas.set_draw_color(Color::RGB(70, 70, 84));
    canvas.draw_line(FPoint::new(right, top), FPoint::new(right, hit_y))?;
    Ok(())
}

/// Whether `part` is silent as switched: muted, or not soloed while another part is. `None`, the
/// notes in no part, is never muted and is silent during any solo, as the player has it.
fn silent(part: Option<usize>, shown: Shown) -> bool {
    let on = |of: &[bool]| part.and_then(|p| of.get(p).copied()).unwrap_or(false);
    on(shown.muted) || shown.solo.contains(&true) && !on(shown.solo)
}

/// Whether `part`'s notes are drawn nowhere: it is hidden and not played, so neither watched nor
/// drawn as a guide. A part played is drawn whether hidden or not.
fn hidden(part: usize, shown: Shown) -> bool {
    let on = |of: &[bool]| of.get(part).copied().unwrap_or(false);
    on(shown.hidden) && !on(shown.played)
}

/// What the drum pads show: the lanes lit by a hit, the drum keys held on a MIDI instrument, the
/// lanes silent and the lanes soloed.
struct Pads<'a> {
    lit: &'a Lit,
    held: u128,
    muted: [bool; DrumLane::ALL.len()],
    solo: [bool; DrumLane::ALL.len()],
}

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
        let stripe = if muted {
            shade(lane.color(), 0.35)
        } else {
            lane.color()
        };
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

/// Auto-fit's next change of keys on a roll, falling with the notes toward the keyboard: a line
/// across the roll at the moment it comes, the keys it drops shaded from the top down to it, and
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

/// The ends of `frame`'s roll that `change` moves, as [`draw_fit_change`] marks them: the way each
/// goes (-1 left, 1 right), where its arrows start, and which way is inward from it.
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

/// The box around each pair of arrows [`draw_fit_change`] draws for `change` on `frame`'s roll.
fn fit_arrows(frame: &Frame, change: Change) -> impl Iterator<Item = FRect> {
    let y = frame.y_of(change.at_us);
    // From a pixel outside the first chevron's arm to one past the second's, each three wide.
    let w = 2.0 * ARROW + 5.0;
    fit_arrow_ends(frame, change).map(move |(_, inner_x, inward)| {
        let x = if inward > 0.0 {
            inner_x - 1.0
        } else {
            inner_x + 1.0 - w
        };
        FRect::new(x, y - 2.0 * ARROW - 5.0, w, 2.0 * ARROW)
    })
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
        canvas.set_scale(2.0, 2.0)?;
        canvas.draw_debug_text(label, FPoint::new(4.0, (y - 20.0) / 2.0))?;
        canvas.set_scale(1.0, 1.0)?;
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
    use super::*;

    #[test]
    fn the_fit_arrows_are_boxed_at_the_ends_that_move() {
        let keyboard = Keyboard::within(
            KeyRange {
                first: 48,
                last: 72,
            },
            0.0,
            300.0,
        );
        let (left, right) = keyboard.edges();
        let frame = Frame {
            keyboard: &keyboard,
            top: 0.0,
            hit_y: 500.0,
            now_us: 0,
            lookahead_us: 1_000,
            drums: None,
            muted_lanes: [false; DrumLane::ALL.len()],
            names: true,
            repeated_names: true,
        };
        // Keys come in at the left only, at 500 us: halfway down, y 250.
        let change = Change {
            at_us: 500,
            from: KeyRange {
                first: 52,
                last: 72,
            },
            to: KeyRange {
                first: 48,
                last: 72,
            },
        };
        let boxes: Vec<FRect> = fit_arrows(&frame, change).collect();
        assert_eq!(boxes.len(), 1, "the right end stays");
        let b = boxes[0];
        // The chevrons: centers left + 6 + 4.5 and + 16.5, arms and points 4.5 and a pixel out.
        assert_eq!((b.x, b.x + b.w), (left + 5.0, left + 28.0));
        // Each chevron's arms reach `ARROW` above and below its middle, 5 + `ARROW` over the line.
        assert_eq!((b.y, b.y + b.h), (250.0 - 23.0, 250.0 - 5.0));
        // Both ends moving: a box at each, the right one mirrored.
        let both = Change {
            to: KeyRange {
                first: 48,
                last: 70,
            },
            ..change
        };
        let boxes: Vec<FRect> = fit_arrows(&frame, both).collect();
        assert_eq!(boxes.len(), 2);
        assert_eq!(
            (boxes[1].x, boxes[1].x + boxes[1].w),
            (right - 28.0, right - 5.0)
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
            now_us: 0,
            lookahead_us: 1_000,
            drums: None,
            muted_lanes: [false; DrumLane::ALL.len()],
            names: true,
            repeated_names: true,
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
        let middle = |r: FRect| (r.x + r.w / 2.0, r.y + r.h / 2.0);
        let (x, y) = middle(c);
        assert_eq!(screen.note_hit(x, y), Some(1), "the C");
        // Where the C# covers the C, it is on top.
        let (x, y) = (c_sharp.x + 1.0, middle(c_sharp).1);
        assert!(x >= c.x && x < c.x + c.w, "the keys overlap there");
        assert_eq!(screen.note_hit(x, y), Some(0), "the C#");
        assert_eq!(screen.note_hit(x, 450.0), None, "under the notes");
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
    fn the_drum_strip_shows_with_a_drum_part_played_or_always_when_asked() {
        let mut screen = Screen {
            drum_parts: vec![false, true],
            has_drums: true,
            ..Screen::default()
        };
        assert!(screen.shows_drums(&[false, false], &[], false), "watching");
        assert!(
            !screen.shows_drums(&[false, false], &[false, true], false),
            "watching, the drums hidden"
        );
        assert!(
            screen.shows_drums(&[false, true], &[], false),
            "the drums played"
        );
        assert!(
            !screen.shows_drums(&[true, false], &[], false),
            "the melody alone, wherever the drums' roll"
        );
        assert!(
            screen.shows_drums(&[true, false], &[], true),
            "the melody, drums always"
        );
        screen.drum_parts = vec![false, false];
        screen.has_drums = false;
        assert!(
            !screen.shows_drums(&[true, false], &[], true),
            "a song without drums"
        );
    }

    #[test]
    fn the_screen_watches_only_with_no_part_played() {
        assert!(watches(&[false, false]), "nothing played");
        assert!(watches(&[]), "no parts");
        assert!(!watches(&[false, true]), "one played");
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
                    roll: 0,
                    color: None,
                    sounding: None,
                    sings: false,
                    kind: PartKind::Keys,
                })
                .collect(),
            ..Overlay::default()
        }
    }

    #[test]
    fn names_only_leaves_out_the_switches_and_narrows_the_list() {
        let screen = Screen::default();
        let text = Text::debug();
        let size = (1280.0, 720.0);
        let full = overlay(3);
        let names = Overlay {
            parts_names_only: true,
            ..overlay(3)
        };
        let wide = screen.panel(&text, size, &full).expect("panel");
        let panel = screen.panel(&text, size, &names).expect("panel");
        assert!(panel.w < wide.w, "{} < {}", panel.w, wide.w);
        assert_eq!(panel.play_x, panel.light_x, "no box columns");
        // The rolls take what the narrower list leaves.
        assert!(screen.roll_room(&text, size, &names) > screen.roll_room(&text, size, &full));
        assert_eq!(screen.roll_room(&text, size, &Overlay::default()), size.0);
        let line = |l: usize| panel.line_y(l) + 2.0;
        let hit = |x, y| screen.panel_hit(&text, size, &names, x, y);
        assert_eq!(hit(panel.name_x + 2.0, line(1)), Some(PanelHit::Name(0)));
        assert_eq!(hit(panel.play_x + 2.0, line(0)), None, "no Play heading");
        let play_all = panel.play_all;
        assert_eq!(
            hit(play_all.x + play_all.w / 2.0, play_all.y + 2.0),
            Some(PanelHit::PlayAll),
            "Play all stays without the switches"
        );
    }

    #[test]
    fn a_roll_is_too_narrow_below_its_white_key_floor() {
        let whites = f32::from(KeyRange::PIANO.white_keys());
        let roll = |white: f32| Keyboard::new(KeyRange::PIANO, whites * white);
        assert!(too_narrow(&roll(NARROW_WHITE - 1.0)));
        assert!(!too_narrow(&roll(NARROW_WHITE)));
        assert!(!too_narrow(&roll(Screen::COMFORT_WHITE)));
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
    fn the_list_leaves_room_for_the_sung_lines_note() {
        let screen = Screen::default();
        let text = Text::debug();
        let size = (1280.0, 720.0);
        let mut list = overlay(3);
        let plain = screen.panel(&text, size, &list).expect("panel");
        list.parts[2].sings = true;
        let marked = screen.panel(&text, size, &list).expect("panel");
        assert_eq!(
            marked.w,
            plain.w + Screen::note_w(&text),
            "the longest name sings"
        );
        list.parts[2].sings = false;
        list.parts[0].name = "A much, much longer part name".to_owned();
        list.parts[1].sings = true;
        let longer = screen.panel(&text, size, &list).expect("panel");
        list.parts[1].sings = false;
        let without = screen.panel(&text, size, &list).expect("panel");
        assert_eq!(
            longer.w, without.w,
            "a short name's note fits beside the longest"
        );
    }

    #[test]
    fn the_list_is_only_as_wide_as_its_longest_name_needs() {
        let screen = Screen::default();
        let text = Text::debug();
        let size = (1280.0, 720.0);
        let list = overlay(3);
        let panel = screen.panel(&text, size, &list).expect("panel");
        let longest = text.small().width("Electric Grand Piano 2");
        assert_eq!(panel.x + panel.w, panel.name_x + longest + Panel::PAD);
        let y = panel.line_y(0) + panel.line_h / 2.0;
        let end = panel.x + panel.w - 2.0;
        assert_eq!(
            screen.panel_hit(&text, size, &list, end, y),
            None,
            "no button there"
        );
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
        let played = vec![false; parts.parts.len()];
        let shown = Shown {
            song: &song,
            parts: &parts,
            played: &played,
            roll: &[],
            rolls: 1,
            note_names: true,
            repeated_names: true,
            muted: &played,
            hidden: &played,
            solo: &played,
            loop_marks: [None; 2],
            transpose: 0,
            lyrics: None,
            roll_chords: RollChords::Off,
            beat_lines: false,
            last_chord: false,
            scheme: Scheme::default(),
            held: 0,
            held_drums: 0,
            drums_always: false,
            auto_fit: false,
            muted_lanes: [false; DrumLane::ALL.len()],
            solo_lanes: [false; DrumLane::ALL.len()],
            focus: 0,
        };
        let size = (1280.0, 720.0);
        let strip = screen
            .drum_strip(&text, english(), shown, size.0)
            .expect("drum strip");
        let pad_y = size.1 - 10.0;
        let hit = |x, y| screen.pad_hit(&text, size, &Overlay::default(), shown, x, y);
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
            roll: &[],
            rolls: 1,
            note_names: true,
            repeated_names: true,
            muted,
            hidden: muted,
            solo,
            loop_marks: [None; 2],
            transpose: 0,
            lyrics: None,
            roll_chords: RollChords::Off,
            beat_lines: false,
            last_chord: false,
            scheme: Scheme::default(),
            held: 0,
            held_drums: 0,
            drums_always: false,
            auto_fit: false,
            muted_lanes: [false; DrumLane::ALL.len()],
            solo_lanes: [false; DrumLane::ALL.len()],
            focus: 0,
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

    #[test]
    fn a_part_hidden_and_not_played_is_not_drawn() {
        let song = Song::default();
        let parts = Parts::automatic(&song);
        let off = [false; 3];
        let shown = |played: &'static [bool], hidden: &'static [bool]| Shown {
            song: &song,
            parts: &parts,
            played,
            roll: &[],
            rolls: 1,
            note_names: true,
            repeated_names: true,
            muted: hidden,
            hidden,
            solo: &off,
            loop_marks: [None; 2],
            transpose: 0,
            lyrics: None,
            roll_chords: RollChords::Off,
            beat_lines: false,
            last_chord: false,
            scheme: Scheme::default(),
            held: 0,
            held_drums: 0,
            drums_always: false,
            auto_fit: false,
            muted_lanes: [false; DrumLane::ALL.len()],
            solo_lanes: [false; DrumLane::ALL.len()],
            focus: 0,
        };
        let some = shown(&[false, true, false], &[true, true, false]);
        assert!(hidden(0, some), "hidden, not played");
        assert!(!hidden(1, some), "hidden but played");
        assert!(!hidden(2, some), "not hidden");
        assert!(!hidden(NO_PART.into(), some), "notes in no part");
        let muted_only = Shown {
            hidden: &off,
            ..some
        };
        assert!(!hidden(0, muted_only), "muted only: still drawn");
    }

    #[test]
    fn a_click_on_the_parts_list_finds_the_part_and_the_column() {
        let screen = Screen::default();
        let text = Text::debug();
        let overlay = overlay(3);
        let size = (1280.0, 720.0);
        let panel = screen.panel(&text, size, &overlay).expect("panel");
        let line = |l: usize| panel.line_y(l) + panel.line_h / 2.0;
        let hit = |x, y| screen.panel_hit(&text, size, &overlay, x, y);
        assert_eq!(hit(panel.play_x + 2.0, line(1)), Some(PanelHit::Play(0)));
        assert_eq!(hit(panel.mute_x + 2.0, line(1)), Some(PanelHit::Mute(0)));
        assert_eq!(hit(panel.solo_x + 2.0, line(2)), Some(PanelHit::Solo(1)));
        assert_eq!(
            panel.light_x, panel.kind_x,
            "no light column with the lights off"
        );
        assert_eq!(
            hit(panel.name_x + 20.0, line(3)),
            Some(PanelHit::Name(2)),
            "the name"
        );
        assert_eq!(hit(panel.play_x + 2.0, line(0)), None, "the Play heading");
        assert_eq!(hit(panel.mute_x + 2.0, line(0)), None, "the Mute heading");
        let end = panel.x + panel.w - Panel::PAD;
        assert_eq!(hit(end, line(0)), None, "the heading's end");
        assert_eq!(hit(end, line(1)), Some(PanelHit::Name(0)), "a part's line");
        let reset = panel.reset;
        assert_eq!(
            hit(reset.x + reset.w / 2.0, line(4)),
            Some(PanelHit::Reset),
            "Reset, on the line under the parts"
        );
        assert!(reset.x + reset.w <= panel.x + panel.w, "{panel:?}");
        let play_all = panel.play_all;
        assert_eq!(
            hit(play_all.x + play_all.w / 2.0, line(4)),
            Some(PanelHit::PlayAll),
            "Play all, left of Reset"
        );
        assert!(play_all.x + play_all.w < reset.x, "{panel:?}");
        assert!(play_all.x >= panel.x, "{panel:?}");
        assert_eq!(
            hit(panel.play_x + 2.0, line(4)),
            None,
            "left of the buttons"
        );
        assert_eq!(hit(panel.play_x + 2.0, line(5)), None, "below");
        assert_eq!(hit(5.0, line(1)), None, "left of the list");
        assert_eq!(
            screen.panel_hit(&text, size, &Overlay::default(), panel.play_x, line(1)),
            None
        );
    }

    #[test]
    fn the_mouse_over_a_column_of_boxes_names_it() {
        let screen = Screen::default();
        let text = Text::debug();
        let mut overlay = overlay(3);
        let size = (1280.0, 720.0);
        let panel = screen.panel(&text, size, &overlay).expect("panel");
        let line = |l: usize| panel.line_y(l) + panel.line_h / 2.0;
        let mut hint = |at: (f32, f32)| {
            overlay.pointer = Some(at);
            screen.column_hint(&text, size, &overlay).map(|(id, ..)| id)
        };
        assert_eq!(hint((panel.play_x + 2.0, line(0))), Some("screen-box-play"));
        assert_eq!(hint((panel.mute_x + 2.0, line(2))), Some("screen-box-mute"));
        assert_eq!(hint((panel.solo_x + 2.0, line(3))), Some("screen-box-solo"));
        assert_eq!(hint((panel.name_x + 2.0, line(1))), None, "the names");
        assert_eq!(
            hint((panel.play_x + 2.0, line(4))),
            None,
            "the buttons' line"
        );
        overlay.pointer = None;
        assert_eq!(screen.column_hint(&text, size, &overlay), None, "no mouse");
    }

    #[test]
    fn the_columns_of_boxes_are_as_narrow_in_every_language() {
        let screen = Screen::default();
        let text = Text::debug();
        let mut overlay = overlay(2);
        let size = (1280.0, 720.0);
        let width = |o: &Overlay| {
            let panel = screen.panel(&text, size, o).expect("panel");
            panel.mute_x - panel.play_x
        };
        let english = width(&overlay);
        overlay.locale = pm_locale::Locale::BrazilianPortuguese;
        assert_eq!(width(&overlay), english);
        let widest = Screen::box_side(&text).max(Screen::heading_side(&text));
        assert_eq!(
            english,
            widest + Panel::PAD,
            "a box or a picture, and a gap"
        );
    }

    #[test]
    fn the_lights_take_a_column_before_the_names() {
        let screen = Screen::default();
        let text = Text::debug();
        let mut overlay = overlay(2);
        for part in &mut overlay.parts {
            part.sounding = Some(false);
        }
        let size = (1280.0, 720.0);
        let panel = screen.panel(&text, size, &overlay).expect("panel");
        assert!(panel.name_x > panel.light_x, "{panel:?}");
        let y = panel.line_y(1) + panel.line_h / 2.0;
        assert_eq!(
            screen.panel_hit(&text, size, &overlay, panel.light_x + 1.0, y),
            Some(PanelHit::Name(0)),
            "the light acts as the name does"
        );
    }

    #[test]
    fn a_long_parts_list_scrolls_and_clicks_find_the_part_in_view() {
        let screen = Screen::default();
        let text = Text::debug();
        let size = (1280.0, 400.0);
        let mut overlay = overlay(40);
        let rows = screen.part_rows(&text, size.1, 40);
        assert!((1..40).contains(&rows), "{rows}");
        assert_eq!(
            screen.part_rows(&text, size.1, 2),
            2,
            "a short list all shows"
        );
        overlay.parts_first = 10;
        let panel = screen.panel(&text, size, &overlay).expect("panel");
        assert_eq!((panel.first, panel.rows), (10, rows));
        assert!(
            panel.y + panel.h <= size.1 - Screen::keys_h(size.1),
            "{panel:?}"
        );
        let line = |l: usize| panel.line_y(l) + panel.line_h / 2.0;
        let hit = screen.panel_hit(&text, size, &overlay, panel.play_x + 2.0, line(1));
        assert_eq!(hit, Some(PanelHit::Play(10)));
        overlay.parts_first = 1000;
        let panel = screen.panel(&text, size, &overlay).expect("panel");
        assert_eq!(panel.first, 40 - rows, "scrolled no further than the end");
    }

    #[test]
    fn a_click_on_the_status_finds_its_spot() {
        let screen = Screen::default();
        let text = Text::debug();
        let size = (1280.0, 720.0);
        let overlay = Overlay {
            status: "Out: built-in    In: Keys    0:10 / 3:00".into(),
            status_spots: vec![0..13, 17..25],
            ..Overlay::default()
        };
        let left = Screen::status_x(&text, size.0, &overlay.status);
        let at = |byte: usize| left + text.width(&overlay.status[..byte]) + 1.0;
        let hit = |x, y| screen.status_hit(&text, size, &overlay, x, y);
        assert_eq!(hit(at(0), 10.0), Some(0));
        assert_eq!(hit(at(12), 10.0), Some(0));
        assert_eq!(hit(at(18), 10.0), Some(1));
        assert_eq!(hit(at(30), 10.0), None, "the position");
        assert_eq!(hit(at(0), 200.0), None, "below the line");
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
    fn a_part_on_another_roll_takes_only_the_keys_it_plays() {
        // A bass on channel 0 low down, and a busy part on channel 1 in one octave.
        let song = Song {
            notes: vec![note(36, 0), note(48, 0), note(64, 1), note(69, 1)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let one = Place {
            rolls: &[],
            count: 1,
        };
        assert_eq!(
            screen.roll_ranges(&[], &[], one),
            [KeyRange::around(36, 69)],
            "one roll for the whole song"
        );
        let two = |rolls| Place { rolls, count: 2 };
        assert_eq!(
            screen.roll_ranges(&[], &[], two(&[0, 1])),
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
            "each roll only the keys of its own parts"
        );
        assert_eq!(
            screen.roll_ranges(&[], &[], two(&[1, 1])),
            [Screen::EMPTY_ROLL, KeyRange::fitting(36, 69)],
            "all on the second: the first is empty, an octave"
        );
        let three = Place {
            rolls: &[2, 0],
            count: 3,
        };
        assert_eq!(
            screen.roll_ranges(&[], &[], three),
            [
                KeyRange::fitting(64, 69),
                Screen::EMPTY_ROLL,
                KeyRange::fitting(36, 48)
            ],
            "three rolls, the middle one empty"
        );
        // Transposed, a roll follows the keys the notes sound on.
        let screen = Screen::for_song(&song, &parts, 5);
        assert_eq!(
            screen.roll_ranges(&[], &[], two(&[0, 1]))[1],
            KeyRange {
                first: 60,
                last: 84
            }
        );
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
            rolls: &[],
            count: 1,
        };
        let two = Place {
            rolls: &[0, 1],
            count: 2,
        };
        assert_eq!(
            screen.roll_ranges(&[false, false], &[], one),
            [KeyRange::around(28, 76)],
            "watching shows every key"
        );
        assert_eq!(
            screen.roll_ranges(&[false, true], &[], one),
            [KeyRange::around(64, 76)],
            "the melody's keys only"
        );
        assert_eq!(
            screen.roll_ranges(&[true, true], &[], one),
            [KeyRange::around(28, 76)],
            "both parts' keys"
        );
        // With two rolls, each fits the parts played on it; one with none played on it is empty.
        assert_eq!(
            screen.roll_ranges(&[false, true], &[], two),
            [Screen::EMPTY_ROLL, KeyRange::fitting(64, 76)],
        );
        assert_eq!(
            screen.roll_ranges(&[true, true], &[], two),
            [KeyRange::fitting(28, 40), KeyRange::fitting(64, 76)],
        );
        // A hidden part is drawn nowhere while not played, so it widens no roll.
        assert_eq!(
            screen.roll_ranges(&[false, false], &[true, false], one),
            [KeyRange::around(64, 76)],
            "watching, the bass hidden"
        );
        assert_eq!(
            screen.roll_ranges(&[true, false], &[true, false], one),
            [KeyRange::around(28, 40)],
            "hidden but played"
        );
        assert_eq!(
            screen.roll_ranges(&[true, false], &[false, true], two),
            [KeyRange::fitting(28, 40), Screen::EMPTY_ROLL],
            "the part on the second neither played nor shown"
        );
        // A part played with no melodic notes leaves the roll as in watch mode.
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
            screen.roll_ranges(&played, &[], one),
            [KeyRange::around(28, 76)]
        );
    }

    #[test]
    fn focus_mode_draws_the_part_in_focus_and_those_on_the_other_rolls() {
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
        let off = [false; 4];
        let shown = |focus: usize, roll: &'static [u8]| Shown {
            song: &song,
            parts: &parts,
            played: &off,
            roll,
            rolls: 3,
            note_names: true,
            repeated_names: true,
            muted: &off,
            hidden: &off,
            solo: &off,
            loop_marks: [None; 2],
            transpose: 0,
            lyrics: None,
            roll_chords: RollChords::Off,
            beat_lines: false,
            last_chord: false,
            scheme: Scheme::default(),
            held: 0,
            held_drums: 0,
            drums_always: false,
            auto_fit: false,
            muted_lanes: [false; DrumLane::ALL.len()],
            solo_lanes: [false; DrumLane::ALL.len()],
            focus,
        };
        let melody = screen.focus_hidden(&shown(1, &[]));
        assert_eq!(melody, [true, false, true, true, true], "the melody alone");
        let one = Place {
            rolls: &[],
            count: 1,
        };
        assert_eq!(
            screen.roll_ranges(&off, &melody, one),
            [KeyRange::around(64, 76)],
            "the keys fit the part in focus"
        );
        assert!(
            !screen.shows_drums(&off, &melody, false),
            "no drum strip for a melody"
        );
        let drums = screen.focus_hidden(&shown(3, &[]));
        assert!(screen.shows_drums(&off, &drums, false));
        // The drums in focus alone take the width, a lane per sound; beside a melody they do not.
        let text = Text::debug();
        let strip = |focus, roll| {
            let shown = shown(focus, roll);
            let hidden = screen.focus_hidden(&shown);
            let shown = Shown {
                hidden: &hidden,
                ..shown
            };
            screen.drum_strip(&text, english(), shown, 1280.0)
        };
        let alone = strip(3, &[]).expect("drum strip");
        assert!(alone.detailed && alone.width() == 1280.0, "{alone:?}");
        let beside = strip(3, &[0, 1, 0, 0]).expect("drum strip");
        assert!(
            !beside.detailed,
            "the melody on the second roll: {beside:?}"
        );
        assert_eq!(strip(1, &[]), None, "the melody alone");
        // The strings on another roll stay in view beside the melody, on any roll but the first.
        let second = screen.focus_hidden(&shown(1, &[0, 0, 1, 0]));
        assert_eq!(second, [true, false, false, true, true]);
        let third = screen.focus_hidden(&shown(1, &[2, 0, 1, 0]));
        assert_eq!(third, [false, false, false, true, true]);

        // With the drum lanes always shown, the drums out of focus still fall in them, as a guide,
        // whether a part is played or none is.
        let drums = usize::from(parts.note_part[5]);
        let guides = |played: &[bool], drums_always| {
            let shown = Shown {
                played,
                drums_always,
                ..shown(1, &[])
            };
            let hidden = screen.focus_hidden(&shown);
            let shown = Shown {
                hidden: &hidden,
                ..shown
            };
            let [guide, by_part] = screen.sort_notes(shown, 0);
            assert!(
                by_part.notes[drums].is_empty(),
                "the drums are not in focus"
            );
            guide.notes[drums].len()
        };
        assert_eq!(guides(&off, true), 1, "none played");
        assert_eq!(
            guides(&[false, true, false, false], true),
            1,
            "the melody played"
        );
        assert_eq!(guides(&off, false), 0, "only with the lanes always shown");
    }

    #[test]
    fn a_played_part_is_told_by_its_brighter_name() {
        let ink = text_on(view::note_box((80, 160, 245), Look::Dim, false).0);
        let brightness = |(r, g, b): Rgb| u32::from(r) + u32::from(g) + u32::from(b);
        assert!(brightness(chip_ink(ink, true)) > brightness(chip_ink(ink, false)) + 100);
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

    #[test]
    fn the_timeline_takes_a_column_before_the_names_in_focus_mode() {
        let screen = Screen::default();
        let text = Text::debug();
        let size = (1280.0, 720.0);
        let mut overlay = overlay(2);
        let without = screen.panel(&text, size, &overlay).expect("panel");
        assert_eq!(without.timeline_x, without.kind_x);
        assert_eq!(without.name_x, without.kind_x + Screen::kind_w(&text));
        overlay.timeline = Some(0);
        let panel = screen.panel(&text, size, &overlay).expect("panel");
        assert!(panel.name_x >= panel.timeline_x + Screen::timeline_w(size.0));
        let y = panel.line_y(2) + panel.line_h / 2.0;
        assert_eq!(
            screen.panel_hit(&text, size, &overlay, panel.timeline_x + 5.0, y),
            Some(PanelHit::Name(1)),
            "a row of the timeline acts as its name does"
        );
    }

    #[test]
    fn the_drum_lanes_narrow_when_the_keys_need_the_room() {
        let lane_w = |notes: Vec<pm_song::Note>, roll: &[u8], width: f32, note_names: bool| {
            let song = Song {
                notes,
                duration_us: 100_000,
                ..Song::default()
            };
            let parts = Parts::automatic(&song);
            let screen = Screen::for_song(&song, &parts, 0);
            let played = vec![false; parts.parts.len()];
            let shown = Shown {
                song: &song,
                parts: &parts,
                played: &played,
                roll,
                rolls: if roll.is_empty() { 1 } else { 2 },
                note_names,
                repeated_names: true,
                muted: &played,
                hidden: &played,
                solo: &played,
                loop_marks: [None; 2],
                transpose: 0,
                lyrics: None,
                roll_chords: RollChords::Off,
                beat_lines: false,
                last_chord: false,
                scheme: Scheme::default(),
                held: 0,
                held_drums: 0,
                drums_always: false,
                auto_fit: false,
                muted_lanes: [false; DrumLane::ALL.len()],
                solo_lanes: [false; DrumLane::ALL.len()],
                focus: 0,
            };
            let strip = screen.drum_strip(&Text::debug(), english(), shown, width);
            strip.expect("drum strip").lane_w
        };
        let narrow = vec![note(60, 0), note(64, 0), note(36, DRUM_CHANNEL)];
        let wide = vec![note(21, 0), note(108, 0), note(36, DRUM_CHANNEL)];
        let roomy = lane_w(narrow.clone(), &[], 1280.0, false);
        let crowded = lane_w(wide.clone(), &[], 1280.0, false);
        assert!(crowded < roomy, "{crowded} < {roomy}");
        assert!(crowded >= Screen::MIN_LANE);
        assert_eq!(
            lane_w(wide, &[], 4000.0, false),
            roomy,
            "a wide window has room"
        );
        // Two rolls show more keys than one: the lanes give way to them too.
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
    }

    #[test]
    fn a_stray_note_stretches_neither_roll() {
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
            rolls: &[0, 1],
            count: 2,
        };
        assert_eq!(
            screen.roll_ranges(&[], &[], two),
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
    fn a_roll_with_no_part_on_it_is_not_drawn() {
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
        let kept = |rolls: u8, on: [u8; 2], drum_roll: u8| {
            let mut roll = vec![0; 3];
            roll[melodic[0]] = on[0];
            roll[melodic[1]] = on[1];
            roll[drums] = drum_roll;
            let shown = Shown {
                song: &song,
                parts: &parts,
                played: &[],
                roll: &roll,
                rolls,
                note_names: true,
                repeated_names: true,
                muted: &[],
                hidden: &[],
                solo: &[],
                loop_marks: [None; 2],
                transpose: 0,
                lyrics: None,
                roll_chords: RollChords::Off,
                beat_lines: false,
                last_chord: false,
                scheme: Scheme::default(),
                held: 0,
                held_drums: 0,
                drums_always: false,
                auto_fit: false,
                muted_lanes: [false; DrumLane::ALL.len()],
                solo_lanes: [false; DrumLane::ALL.len()],
                focus: 0,
            };
            let (roll, numbers) = screen.rolls_kept(&shown);
            ([roll[melodic[0]], roll[melodic[1]], roll[drums]], numbers)
        };
        // Three rolls, the middle one holding only the drums: it is left out, and the third
        // is drawn second, keeping its own number.
        assert_eq!(kept(3, [0, 2], 1), ([0, 1, 0], vec![0, 2]));
        // Nothing on the first: the second is drawn alone.
        assert_eq!(kept(3, [1, 1], 0), ([0, 0, 0], vec![1]));
        // Every roll used: all drawn as they are.
        assert_eq!(kept(2, [0, 1], 1), ([0, 1, 1], vec![0, 1]));
    }

    #[test]
    fn the_cursor_parts_roll_is_framed_only_when_played_beside_others() {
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
        let mut roll = vec![0; 3];
        roll[melodic[1]] = 1;
        let all = [true; 3];
        // Each melodic part's own roll, with two drawn.
        assert_eq!(
            screen.cursor_roll(Some(melodic[0]), &all, &roll, 2),
            Some(0)
        );
        assert_eq!(
            screen.cursor_roll(Some(melodic[1]), &all, &roll, 2),
            Some(1)
        );
        // A part not played frames nothing.
        let mut played = all;
        played[melodic[1]] = false;
        assert_eq!(
            screen.cursor_roll(Some(melodic[1]), &played, &roll, 2),
            None
        );
        assert_eq!(
            screen.cursor_roll(Some(melodic[0]), &played, &roll, 2),
            Some(0)
        );
        // The drums fall on no roll; no cursor, no frame.
        assert_eq!(screen.cursor_roll(Some(drums), &all, &roll, 2), None);
        assert_eq!(screen.cursor_roll(None, &all, &roll, 2), None);
        // One roll drawn needs no telling.
        assert_eq!(screen.cursor_roll(Some(melodic[1]), &all, &[0; 3], 1), None);
    }

    #[test]
    fn each_roll_shows_the_pictures_of_its_played_parts() {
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
            line.color = Some((200, 100, 50));
            // Every part on roll 2, the last of two, or past it.
            line.roll = if i == 0 { 1 } else { 5 };
        }
        let icons = screen.roll_icons(&lines, 2);
        assert!(icons[0].is_empty(), "{icons:?}");
        let expected: Vec<(PartKind, Rgb)> = (0..count)
            .filter(|&i| i != drums && i != 1)
            .map(|i| (kinds[i], (200, 100, 50)))
            .collect();
        assert_eq!(
            icons[1], expected,
            "the drums fall on no roll; an unplayed part shows none"
        );
        // Nothing played: the screen watches, and every melodic part shows, dimmed.
        for line in &mut lines {
            line.played = false;
        }
        let icons = screen.roll_icons(&lines, 2);
        let expected: Vec<(PartKind, Rgb)> = (0..count)
            .filter(|&i| i != drums)
            .map(|i| (kinds[i], shade((200, 100, 50), 0.4)))
            .collect();
        assert_eq!(icons[1], expected, "watching shows every part, dim");
    }

    #[test]
    fn each_roll_has_its_own_color_only_beside_others() {
        // One roll: no color, whatever a part's roll says.
        assert_eq!(Screen::roll_color(0, 1), None);
        assert_eq!(Screen::roll_color(2, 1), None);
        // Several: a roll's color is fixed by its number, not by how many rolls there are.
        assert_eq!(Screen::roll_color(1, 2), Some(Screen::ROLL_COLORS[1]));
        assert_eq!(Screen::roll_color(1, 5), Some(Screen::ROLL_COLORS[1]));
        // A part on a roll past the last falls on the last, and takes its color.
        assert_eq!(Screen::roll_color(7, 3), Some(Screen::ROLL_COLORS[2]));
        let colors = Screen::ROLL_COLORS;
        for (i, a) in colors.iter().enumerate() {
            assert!(
                !colors[i + 1..].contains(a),
                "roll {} shares its color",
                i + 1
            );
        }
    }

    #[test]
    fn the_rolls_share_a_key_width_and_split_the_room_by_their_keys() {
        let main = KeyRange {
            first: 36,
            last: 72,
        };
        let second = KeyRange {
            first: 60,
            last: 72,
        };
        let boards = lay_out_rolls(&[main, second], 100.0, 1016.0, 1000.0);
        let [a, b] = &boards[..] else {
            panic!("two rolls: {boards:?}");
        };
        assert_eq!(a.white_width(), b.white_width());
        // 22 white keys and 8: 1000 pixels after the gap.
        assert!((a.white_width() - 1000.0 / 30.0).abs() < 1e-3);
        let end = a.span(72).map(|s| s.x + s.w).expect("C5");
        let start = b.span(60).expect("C4").x;
        assert!((start - end - Screen::ROLL_GAP).abs() < 1e-3);
        assert!((b.span(72).map(|s| s.x + s.w).expect("C5") - 1116.0).abs() < 1e-3);
        // Capped keys: the rolls are centered together.
        let boards = lay_out_rolls(&[main, second], 0.0, 1016.0, 20.0);
        let left = boards[0].span(36).expect("C2").x;
        let right = boards[1].span(72).map(|s| s.x + s.w).expect("C5");
        assert!((left - (1016.0 - right)).abs() < 1e-3, "{left} {right}");
        // Three: two gaps, every key as wide, left to right.
        let boards = lay_out_rolls(&[main, second, second], 0.0, 1032.0, 1000.0);
        assert_eq!(boards.len(), 3);
        assert!((boards[0].white_width() - 1000.0 / 38.0).abs() < 1e-3);
        assert!(
            boards
                .iter()
                .all(|b| b.white_width() == boards[0].white_width())
        );
        let third = boards[2].span(60).expect("C4").x;
        let second_end = boards[1].span(72).map(|s| s.x + s.w).expect("C5");
        assert!((third - second_end - Screen::ROLL_GAP).abs() < 1e-3);
    }

    #[test]
    fn text_shrinks_to_fit_and_never_grows() {
        assert_eq!(shrink_to_fit(500.0, 1000.0), 1.0);
        assert_eq!(shrink_to_fit(1000.0, 500.0), 0.5);
        assert_eq!(shrink_to_fit(0.0, 500.0), 1.0);
    }
}
