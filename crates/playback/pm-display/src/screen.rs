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

use std::cell::RefCell;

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
    self, DrumLane, DrumLanes, DrumStrip, Frame, Keys, Lit, Paint, PartView, PianoRoll, Spotlight,
    draw_label, draw_octave, pass_boxes, rgb, run_starts,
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
    /// How notes are colored.
    pub scheme: Scheme,
    /// Whether the note colors are softened, in every scheme: each note, drum hit and lit key
    /// drawn at [`crate::color::SOFT`] of its color's own brightness.
    pub soft_colors: bool,
    /// Which chords the columns show (experimental): none, the song's chart, or those
    /// detected from each part's notes.
    pub roll_chords: RollChords,
    /// Whether a faint line falls across the columns at every beat, the bar's first in a
    /// color of its own (experimental).
    pub beat_lines: bool,
    /// Whether, with [`Shown::roll_chords`], the chord that last reached the keyboard is named in
    /// each column's top-right corner (experimental).
    pub last_chord: bool,
    /// Keys held down on a MIDI instrument, outside its drum channel, one bit per key: drawn with
    /// an outline and a mark, over whatever color the key has. 0 with no MIDI input.
    pub held: u128,
    /// The chord those keys spell, named above the left end of the keys (experimental): the app's
    /// to name, since it holds the split that says which of them are the left hand. `None` draws
    /// nothing, as when the setting is off, no MIDI instrument is playing, or the keys held spell
    /// no chord.
    pub played_chord: Option<&'a str>,
    /// Keys held on the instrument's drum channel (10), one bit per key: their drum lanes' pads are
    /// marked as held keys are, when the drum strip is shown; otherwise they mark nothing.
    pub held_drums: u128,
    /// Whether the drum strip is shown whenever the song has drums, even when the parts played
    /// have none: the drum notes of parts not played, or out of focus, fall in it dimmed.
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
    /// The part picked out on the screen, on every column its notes fall on, and how strongly
    /// now, from 0 to 1 ([`crate::view::spotlight_strength`]); `None` while none is. Every other
    /// part's notes fade back while one is picked out.
    pub spotlight: Option<(usize, f32)>,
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
    /// The sections of auto-fit for the last choice of parts it was asked for.
    fitted: RefCell<Option<Fitted>>,
    /// Where the last frame drew each column's label, with the column's number from 0, for
    /// [`Screen::column_label_hit`]: a column's place depends on auto-fit's glide at that moment.
    column_labels: RefCell<Vec<(FRect, u8)>>,
    /// Where the last frame drew each part's notes on the columns, with the part's number, in the
    /// order they were drawn, for [`Screen::note_hit`]: the notes move with every frame.
    note_spots: RefCell<Vec<(FRect, usize)>>,
    /// How notes in no part are drawn, as drum guides.
    unassigned: DrumLanes,
    /// Whether the song has lyrics, so the screen keeps a row for them.
    has_lyrics: bool,
    /// Whether the song marks chords, so the lyrics row can keep a line for them.
    has_chords: bool,
    /// Height of the lyrics row over the falling notes; 0 with no row.
    lyrics_h: f32,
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
    /// The parts played, each part's column, how many columns, and whether the every column
    /// shows, they were made for.
    key: (Vec<bool>, Vec<u8>, u8, bool),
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
    /// The most columns there can be: a column's number is one digit.
    pub const MAX_COLUMNS: u8 = 9;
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

    /// The color of column `column`, from 0, out of `columns`: none with a single column, which
    /// needs telling from no other. A column past the last is the last, as its parts fall there.
    pub(crate) fn column_color(column: u8, columns: u8) -> Option<Rgb> {
        let columns = columns.min(Self::MAX_COLUMNS);
        (columns > 1).then(|| Self::COLUMN_COLORS[usize::from(column.min(columns - 1))])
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

    /// A screen showing `range`.
    pub fn new(range: KeyRange) -> Self {
        Self {
            range,
            lookahead_us: 3_000_000,
            views: Vec::new(),
            drum_parts: Vec::new(),
            all: Vec::new(),
            part_colors: Vec::new(),
            has_drums: false,
            part_keys: Vec::new(),
            part_notes: Vec::new(),
            duration_us: 0,
            activity: Vec::new(),
            fitted: RefCell::new(None),
            column_labels: RefCell::new(Vec::new()),
            note_spots: RefCell::new(Vec::new()),
            unassigned: DrumLanes,
            run_starts: Vec::new(),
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

    /// The lyrics row, at the top of a stage `width` wide; `None` when no row is kept.
    fn lyrics_row(&self, width: f32) -> Option<FRect> {
        (self.lyrics_h > 0.0).then(|| FRect::new(0.0, 0.0, width, self.lyrics_h))
    }

    /// Top of the falling area: under the lyrics row, if any.
    fn top(&self) -> f32 {
        self.lyrics_h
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
        canvas.set_viewport(Some(stage_rect(stage)));
        let drawn = self.draw_stage(canvas, text, shown, now_us, overlay, (stage.w, stage.h));
        canvas.set_viewport(None);
        drawn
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

    fn draw_stage(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        shown: Option<Shown>,
        now_us: u64,
        overlay: &Overlay,
        (width, height): (f32, f32),
    ) -> Result<(), sdl3::Error> {
        // Only the columns with a part on them are drawn, numbered from 0 in their order; `numbers`
        // keeps each one's own number, from 0, for its label and color.
        let columns_set = shown.map_or(1, |s| s.columns);
        let kept = shown.map(|s| self.columns_kept(&s));
        let shown = shown.map(|s| Shown {
            column: kept.as_ref().map_or(s.column, |(column, _)| column),
            columns: kept
                .as_ref()
                .map_or(s.columns, |(_, numbers)| numbers.len() as u8),
            ..s
        });
        let numbers: Vec<u8> = kept.as_ref().map_or_else(|| vec![0], |(_, n)| n.clone());
        let top = self.top();
        let keys_h = Self::keys_h(height);
        let hit_y = height - keys_h;

        canvas.set_draw_color(rgb(crate::ui::theme::STAGE));
        canvas.fill_rect(FRect::new(0.0, 0.0, width, height))?;

        // The notes and keys take the width left of the parts list.
        let room = width;
        let drums = shown.and_then(|shown| self.drum_strip(text, overlay.words(), shown, room));
        // The drums alone on the screen: their lanes take the width, and there is no keyboard.
        let drums_only = drums.is_some_and(|d| d.detailed);
        let keys_x = Self::keys_x(drums);
        let fit = shown
            .filter(|s| s.auto_fit && !drums_only)
            .map(|s| self.fitted_at(&s, now_us));
        let lay_out = |ranges: &[KeyRange]| {
            lay_out_columns(
                ranges,
                keys_x,
                room - keys_x,
                keys_h * Self::MAX_WHITE_SHARE,
            )
        };
        let boards: Vec<Keyboard> = match &fit {
            _ if drums_only => vec![Keyboard::within(self.range, room, 0.0)],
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
            None => lay_out(&shown.map_or_else(
                || vec![self.range],
                |s| self.column_ranges(s.played, Place::of(&s)),
            )),
        };
        // The keyboards drawn: none when the drums are alone.
        let drawn: &[Keyboard] = if drums_only { &[] } else { &boards };
        // Which columns have no melodic part on them, drawn dimmed.
        let empty: Vec<bool> = match shown {
            Some(s) if drawn.len() > 1 => self
                .column_parts(s.played, Place::of(&s))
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
        let soft_colors = shown.is_some_and(|s| s.soft_colors);
        self.note_spots.borrow_mut().clear();

        if let Some(shown) = shown {
            if let Some(strip) = drums {
                draw_lane_guides(canvas, strip, top, hit_y)?;
                if !drums_only {
                    draw_strip_divider(canvas, strip, top, height)?;
                }
            }
            for pair in drawn.windows(2) {
                draw_column_gap(canvas, &pair[0], &pair[1], top, height)?;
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
                chord_labels: &[],
            };
            let plain: Vec<Frame> = boards
                .iter()
                .map(|keyboard| Frame { keyboard, ..frame })
                .collect();
            // The chords each column shows, and where their names will go. The names are drawn
            // over the notes, so the notes have to know: one under a name keeps its box and
            // loses its letter.
            let until = now_us + self.lookahead_us;
            let marks = if drums_only {
                vec![Vec::new(); plain.len()]
            } else {
                self.roll_chord_marks(shown, plain.len(), (now_us, until))
            };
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
            let frames: Vec<Frame> = boards
                .iter()
                .zip(&labels)
                .map(|(keyboard, chord_labels)| Frame {
                    keyboard,
                    chord_labels,
                    ..frame
                })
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
            draw_roll_chords(canvas, (text, Layer::Lines), &frames, &marks, shown)?;
            self.draw_notes(canvas, &frames, shown, &mut lits)?;
            if drums_only {
                // No keys, so no notes on them to click.
                self.note_spots.borrow_mut().clear();
            }
            draw_roll_chords(canvas, (text, Layer::Names), &frames, &marks, shown)?;
            if let Some(fit) = &fit {
                for (frame, change) in frames.iter().zip(&fit.coming) {
                    if let Some(change) = change {
                        draw_fit_change(canvas, frame, *change)?;
                    }
                }
            }
            // A drum hit lights its pad whichever column its part is on.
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
        // What the player is holding, over the left end of the keys: once, whatever the columns,
        // since one pair of hands plays one instrument.
        if let (Some(name), Some(board)) = (shown.and_then(|s| s.played_chord), drawn.first()) {
            played::draw(canvas, text, name, board.edges(), hit_y)?;
        }
        // Every column is labeled, even alone: its number and its parts' pictures say what it
        // holds, and its label is where a click names it.
        let every = shown.is_some_and(|s| s.every) && !drums_only;
        let mut labels = self.column_labels.borrow_mut();
        labels.clear();
        let icons = self.column_icons(&overlay.parts, usize::from(columns_set));
        let every_icons = self.every_icons(&overlay.parts);
        let every_name = overlay.words().msg("screen-every-column");
        let side = Self::note_side(text);
        // The every column first, numbered 0 and never named; then the parts' own columns.
        let numbers = every
            .then_some(None)
            .into_iter()
            .chain(numbers.iter().map(|&n| Some(n)));
        for ((board, empty), number) in drawn.iter().zip(&empty).zip(numbers) {
            let label = match number {
                None => ColumnLabel {
                    number: 0,
                    name: &every_name,
                    typing: false,
                    color: Self::EVERY_COLOR,
                    icons: &every_icons,
                    side,
                },
                Some(number) => ColumnLabel {
                    number: u32::from(number) + 1,
                    name: overlay
                        .column_names
                        .get(usize::from(number))
                        .map_or("", String::as_str),
                    typing: overlay.column_naming == Some(number),
                    color: Self::COLUMN_COLORS[usize::from(number) % Self::COLUMN_COLORS.len()],
                    icons: icons
                        .get(usize::from(number))
                        .map_or(&[][..], Vec::as_slice),
                    side,
                },
            };
            let spot = draw_column_number(canvas, text, board, &label, *empty, (top, height))?;
            if let Some(number) = number {
                labels.push((spot, number));
            }
        }
        drop(labels);
        // The column of the part under the parts list's cursor, framed where its notes fall, down
        // to the line they reach: the keys stay unframed.
        let cursor_column = shown.and_then(|s| {
            let column = self.cursor_column(
                overlay.parts_cursor,
                s.played,
                s.column,
                drawn.len() - usize::from(every),
            )?;
            Some(column + usize::from(every))
        });
        if let Some(board) = cursor_column.and_then(|r| drawn.get(r)) {
            draw_column_frame(canvas, board, top, hit_y - 2.0)?;
        }
        // A column whose keys the window squeezes too narrow to read says so, rather than a column
        // being refused: the player widens the window or takes a column away.
        for board in drawn.iter().filter(|b| too_narrow(b)) {
            draw_too_narrow(canvas, text, overlay.words(), board, top)?;
        }
        if let Some(strip) = drums {
            let pads = Pads {
                lit: &lits[0],
                held: held_drums,
                muted: muted_lanes,
                solo: solo_lanes,
                soft: soft_colors,
            };
            draw_pads(canvas, text, overlay.words(), strip, hit_y, keys_h, pads)?;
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
        let strip = self.drum_strip(text, overlay.words(), shown, size.0)?;
        let hit_y = size.1 - Self::keys_h(size.1);
        if y < hit_y || y >= size.1 || x < strip.x || x >= strip.x + strip.width() {
            return None;
        }
        let slot = ((x - strip.x) / strip.lane_w) as usize;
        (slot < strip.slots()).then(|| strip.slot_lane(slot))
    }

    /// The drum strip, when the frame shows drums: a part with drums falls, or the song has
    /// drums and [`Shown::drums_always`] is on. Nothing is drawn while no part falls at all, so
    /// the strip is gone too. Its lanes are as wide as the
    /// widest label in `text`'s small size needs while a drum part is played, and
    /// [`Screen::NARROW_LANE`] of that otherwise; narrower still when the keys shown, on one column
    /// or two, would otherwise get less than [`Screen::COMFORT_WHITE`] a white key, or with note
    /// names shown [`view::WHITE_FOR_NAMES`]; the pads' pictures shrink to fit, and their labels
    /// too, or turn sideways where shrinking would cramp them. With [`Shown::narrow_lanes`] a lane
    /// is [`Screen::narrowest_lane`] whatever room there is.
    fn drum_strip(
        &self,
        text: &Text,
        words: &Catalog,
        shown: Shown,
        width: f32,
    ) -> Option<DrumStrip> {
        let falling = self.falling(&shown);
        if !falling.iter().any(|p| *p) || !self.shows_drums(falling, shown.drums_always) {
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
        // The keys shown, on every column, want a comfortable white key each; the lanes give up
        // their width to them, down to a narrow lane.
        let (whites, gaps) = self.keys_shown(shown);
        let keys_need = whites * Self::comfort(shown) + gaps + Self::STRIP_GAP;
        let narrowest = Self::narrowest_lane(small.line_height());
        let room = ((width - keys_need) / lanes).max(narrowest);
        // Lanes as wide as their names only while a drum part is played: beside a melody played,
        // they are narrower, their names shrunk or turned sideways. Narrow lanes asked for, they
        // stay at their narrowest whatever room there is.
        let named = (label_w + 12.0).max(36.0);
        let wanted = if shown.narrow_lanes {
            narrowest
        } else if self.drums_played(falling) {
            named
        } else {
            (named * Self::NARROW_LANE).max(narrowest)
        };
        let lane_w = wanted.min(width * Self::DRUM_SHARE / lanes).min(room);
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

    /// Where the keys start with `drums` the strip beside them: right of the strip and of the
    /// [`Screen::STRIP_GAP`] trench the divider is drawn in, so the divider covers no key and no
    /// pad. With no strip, or with the drums alone on the screen and no keyboard, they start at
    /// the left edge.
    fn keys_x(drums: Option<DrumStrip>) -> f32 {
        match drums {
            Some(strip) if !strip.detailed => strip.width() + Self::STRIP_GAP,
            Some(strip) => strip.width(),
            None => 0.0,
        }
    }

    /// Whether the drum strip is shown with `played` the parts falling: a part with drums
    /// falls, or `drums_always` is on and the song has drums.
    fn shows_drums(&self, played: &[bool], drums_always: bool) -> bool {
        self.drums_played(played) || drums_always && self.has_drums
    }

    /// The parts that fall somewhere for `shown`: every part while [the every
    /// column](Shown::every) shows, otherwise those played.
    fn falling<'a>(&'a self, shown: &Shown<'a>) -> &'a [bool] {
        if shown.every { &self.all } else { shown.played }
    }

    /// Whether a part with drums is among `played`.
    fn drums_played(&self, played: &[bool]) -> bool {
        played
            .iter()
            .zip(&self.drum_parts)
            .any(|(played, drums)| *played && *drums)
    }

    /// Whether a melodic note falls on any column for `shown`: a part with melodic notes falls.
    /// Without one the drums are alone on the screen.
    fn draws_melody(&self, shown: Shown) -> bool {
        let falling = self.falling(&shown);
        (0..self.part_keys.len()).any(|part| {
            self.part_keys[part].is_some() && falling.get(part).copied().unwrap_or(false)
        })
    }

    /// The columns of `shown` drawn: those with a melodic part on them, played or not, and the
    /// first when none has; none at all while [the every column](Shown::every) shows and no part
    /// is played, so it has the whole width to itself. As each part's column among them, from 0 in
    /// their order, by part number; and each one's own column, from 0. A column with no part is
    /// left out of the screen rather than drawn empty, though it is still counted as a column.
    fn columns_kept(&self, shown: &Shown) -> (Vec<u8>, Vec<u8>) {
        // With the every column alone falling, it takes the whole width: the parts' own columns
        // would all be empty.
        if shown.every && !shown.played.iter().any(|played| *played) {
            return (vec![0; shown.column.len()], Vec::new());
        }
        let place = Place::of(shown);
        let mut used = vec![false; place.count];
        for part in (0..self.views.len()).filter(|&p| self.part_keys[p].is_some()) {
            used[place.own(part)] = true;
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

    /// The column drawn, among `drawn` columns, that the part under the parts list's `cursor` falls
    /// on, with `column` each part's column among those drawn: framed, so the player sees which
    /// column is the part's. None with one column drawn, which needs no telling, none for a part
    /// not `played`, whose notes do not light its column, and none for a part with no melodic
    /// notes, such as the drums, which falls on no column.
    fn cursor_column(
        &self,
        cursor: Option<usize>,
        played: &[bool],
        column: &[u8],
        drawn: usize,
    ) -> Option<usize> {
        let part = cursor?;
        let melodic = self.part_keys.get(part).is_some_and(Option::is_some);
        (drawn > 1 && melodic && played.get(part).copied().unwrap_or(false))
            .then(|| usize::from(column.get(part).copied().unwrap_or(0)))
            .filter(|&r| r < drawn)
    }

    /// The kind pictures over [the every column](Shown::every): every melodic part of `parts`, in
    /// the list's order, in the part's color when notes are colored by part.
    fn every_icons(&self, parts: &[PartLine]) -> Vec<(PartKind, Rgb)> {
        parts
            .iter()
            .enumerate()
            .filter(|&(i, _)| self.part_keys.get(i).is_some_and(Option::is_some))
            .map(|(_, part)| (part.kind, part.color.unwrap_or((200, 200, 212))))
            .collect()
    }

    /// The kind pictures over each of `columns` columns, beside its number: every melodic part
    /// of `parts` played on it, in the list's order, in the part's color when notes are colored by
    /// part. A drum part falls in the drum strip, on no column, and a part on a column
    /// past the last is on the last, where its notes fall.
    fn column_icons(&self, parts: &[PartLine], columns: usize) -> Vec<Vec<(PartKind, Rgb)>> {
        let mut icons = vec![Vec::new(); columns];
        let Some(last) = columns.checked_sub(1) else {
            return icons;
        };
        let melodic = |i: usize| self.part_keys.get(i).is_some_and(Option::is_some);
        for (_, part) in parts
            .iter()
            .enumerate()
            .filter(|&(i, part)| melodic(i) && part.played)
        {
            let ink = part.color.unwrap_or((200, 200, 212));
            icons[usize::from(part.column).min(last)].push((part.kind, ink));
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
    /// the columns take, in pixels.
    fn keys_shown(&self, shown: Shown) -> (f32, f32) {
        let ranges = self.column_ranges(shown.played, Place::of(&shown));
        let whites: u16 = if shown.auto_fit {
            self.with_fitted(&shown, widest_together)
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
        let until = now_us + self.lookahead_us;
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
        );
        let mut fitted = self.fitted.borrow_mut();
        if fitted.as_ref().is_none_or(|f| f.key != key) {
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
                    self.lookahead_us,
                    fit,
                    (whole, idle),
                )
            };
            *fitted = Some(Fitted {
                columns: parts
                    .iter()
                    .zip(ranges)
                    .map(|(parts, whole)| sections(parts, whole))
                    .collect(),
                key,
            });
        }
        f(&fitted.as_ref().expect("made above").columns)
    }

    /// Draws the notes of the parts the player plays, each part on its column, lighting the keys
    /// of that column: a column with no part played on it shows no notes, and with no part played
    /// at all no note falls anywhere. With [`Shown::drums_always`], the drum notes of the parts
    /// not played are drawn dimmed too, under the rest, as a guide.
    fn draw_notes(
        &self,
        canvas: &mut WindowCanvas,
        frames: &[Frame],
        shown: Shown,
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
        let [guide, every, by_part] = self.sort_notes(shown, frames[0].now_us);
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
                // The last list is the notes in no part, so it is never the part picked out.
                spotlight: match shown.spotlight {
                    Some((picked, strength)) if picked == part => Spotlight::On(strength),
                    Some((_, strength)) => Spotlight::Behind(strength),
                    None => Spotlight::Off,
                },
            };
            // Guides fall in the drum strip, which every frame shares: the first draws them.
            let column = if is_guide || on_every {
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
    /// it holds every part's notes, the drums' included, and the drum notes are in no other list.
    fn sort_notes(&self, shown: Shown, now_us: u64) -> [Falling; 3] {
        // With no part falling at all the screen is empty: not even the drum guides fall.
        let falls = shown.every || shown.played.iter().any(|played| *played);
        let [mut guide, mut every, mut by_part] =
            std::array::from_fn(|_| Falling::new(self.views.len() + 1));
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
            if !(on_every && note.drums) {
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

/// Lays the columns' keys out in the `width` pixels from `left`, left to right in the order of
/// `ranges`, [`Screen::COLUMN_GAP`] apart, every white key as wide, no wider than `max_white`, and
/// all centered together when that leaves room. One column is centered on its own.
fn lay_out_columns(ranges: &[KeyRange], left: f32, width: f32, max_white: f32) -> Vec<Keyboard> {
    if let [range] = ranges {
        return vec![Keyboard::centered(*range, left, width, max_white)];
    }
    let gaps = ranges.len().saturating_sub(1) as f32 * Screen::COLUMN_GAP;
    let whites: f32 = ranges.iter().map(|r| f32::from(r.white_keys())).sum();
    let white = ((width - gaps).max(1.0) / whites.max(1.0)).min(max_white);
    let used = white * whites + gaps;
    let mut x = left + ((width - used) / 2.0).max(0.0);
    ranges
        .iter()
        .map(|&range| {
            let w = white * f32::from(range.white_keys());
            let board = Keyboard::within(range, x, w);
            x += w + Screen::COLUMN_GAP;
            board
        })
        .collect()
}

/// What labels a column at its top left: its number, from 1, on a chip in its color, its name, and
/// the kind pictures of the parts on it, `side` pixels square, after the chip.
struct ColumnLabel<'a> {
    number: u32,
    /// The name the player gave it; empty for none.
    name: &'a str,
    /// Whether its name is being typed: drawn with a caret, even empty.
    typing: bool,
    color: Rgb,
    icons: &'a [(PartKind, Rgb)],
    side: f32,
}

/// Draws `label` at the top left of a column's falling area (`top` down to `bottom`) over `board`;
/// a column with no melodic part played on it, `empty`, is shaded too. A name too long for the
/// column's width is cut short with an ellipsis, and the pictures that do not fit after it are left
/// out. Returns where the label is, chip and band.
fn draw_column_number(
    canvas: &mut WindowCanvas,
    text: &Text,
    board: &Keyboard,
    label: &ColumnLabel,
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

/// Frames `board`'s column, from `top` down to `bottom`, the line its notes reach, just outside its
/// edges, as the column of the part under the parts list's cursor.
fn draw_column_frame(
    canvas: &mut WindowCanvas,
    board: &Keyboard,
    top: f32,
    bottom: f32,
) -> Result<(), sdl3::Error> {
    let (left, right) = board.edges();
    canvas.set_draw_color(Color::RGB(150, 150, 235));
    for i in 0..COLUMN_FRAME as i32 {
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
    canvas.set_draw_color(Color::RGB(140, 140, 160));
    let rule = right + (Screen::STRIP_GAP - DIVIDER_W) / 2.0;
    canvas.fill_rect(FRect::new(rule, top, DIVIDER_W, bottom - top))?;
    Ok(())
}

/// How thick the drum strip's divider rule is, in pixels.
const DIVIDER_W: f32 = 2.0;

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
    use super::*;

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
    fn the_drum_strip_shows_with_a_drum_part_played_or_always_when_asked() {
        let mut screen = Screen {
            drum_parts: vec![false, true],
            has_drums: true,
            ..Screen::default()
        };
        assert!(
            !screen.shows_drums(&[false, false], false),
            "nothing played"
        );
        assert!(
            screen.shows_drums(&[false, true], false),
            "the drums played"
        );
        assert!(
            !screen.shows_drums(&[true, false], false),
            "the melody alone, wherever the drums' column"
        );
        assert!(
            screen.shows_drums(&[true, false], true),
            "the melody, drums always"
        );
        screen.drum_parts = vec![false, false];
        screen.has_drums = false;
        assert!(
            !screen.shows_drums(&[true, false], true),
            "a song without drums"
        );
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
            last_chord: false,
            played_chord: None,
            scheme: Scheme::default(),
            soft_colors: false,
            held: 0,
            held_drums: 0,
            drums_always: false,
            narrow_lanes: false,
            auto_fit: false,
            every: false,
            muted_lanes: [false; DrumLane::ALL.len()],
            solo_lanes: [false; DrumLane::ALL.len()],
            spotlight: None,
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
            last_chord: false,
            played_chord: None,
            scheme: Scheme::default(),
            soft_colors: false,
            held: 0,
            held_drums: 0,
            drums_always: false,
            narrow_lanes: false,
            auto_fit: false,
            every: false,
            muted_lanes: [false; DrumLane::ALL.len()],
            solo_lanes: [false; DrumLane::ALL.len()],
            spotlight: None,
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
            last_chord: false,
            played_chord: None,
            scheme: Scheme::default(),
            soft_colors: false,
            held: 0,
            held_drums: 0,
            drums_always: false,
            narrow_lanes: false,
            auto_fit: false,
            muted_lanes: [false; DrumLane::ALL.len()],
            solo_lanes: [false; DrumLane::ALL.len()],
            spotlight: None,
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
        let [guide, every, by_part] = screen.sort_notes(shown, 0);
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
                .drum_strip(&Text::debug(), english(), shown, 1280.0)
                .is_some()
        );
        let without = Shown {
            every: false,
            ..shown
        };
        assert!(
            screen
                .drum_strip(&Text::debug(), english(), without, 1280.0)
                .is_none()
        );
        let [_, every, _] = screen.sort_notes(without, 0);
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
            last_chord: false,
            played_chord: None,
            scheme: Scheme::default(),
            soft_colors: false,
            held: 0,
            held_drums: 0,
            drums_always,
            narrow_lanes: false,
            auto_fit: false,
            every: false,
            muted_lanes: [false; DrumLane::ALL.len()],
            solo_lanes: [false; DrumLane::ALL.len()],
            spotlight: None,
        };
        let count = |f: &Falling| f.notes.iter().map(Vec::len).sum::<usize>();
        // Nothing played: no note falls, on the columns or as a drum guide, and no drum strip.
        for drums_always in [false, true] {
            let nothing = shown(off, drums_always);
            let [guide, every, by_part] = screen.sort_notes(nothing, 0);
            assert_eq!(
                (count(&guide), count(&every), count(&by_part)),
                (0, 0, 0),
                "nothing played, drums always {drums_always}"
            );
            assert_eq!(
                screen.drum_strip(&Text::debug(), english(), nothing, 1280.0),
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
            let [guide, _, by_part] = screen.sort_notes(shown(played, drums_always), 0);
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
                last_chord: false,
                played_chord: None,
                scheme: Scheme::default(),
                soft_colors: false,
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
            };
            let strip = screen.drum_strip(&Text::debug(), english(), shown, width);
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
        // The drums alone: no keys and no divider, so no trench.
        let alone = DrumStrip {
            detailed: true,
            ..strip
        };
        assert_eq!(Screen::keys_x(Some(alone)), alone.width());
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
                .drum_strip(&Text::debug(), english(), shown, width)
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
            last_chord: false,
            played_chord: None,
            scheme: Scheme::default(),
            soft_colors: false,
            held: 0,
            held_drums: 0,
            drums_always: false,
            narrow_lanes: false,
            auto_fit: false,
            muted_lanes: [false; DrumLane::ALL.len()],
            solo_lanes: [false; DrumLane::ALL.len()],
            spotlight: None,
        }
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
            screen.cursor_column(Some(melodic[0]), &all, &column, 2),
            Some(0)
        );
        assert_eq!(
            screen.cursor_column(Some(melodic[1]), &all, &column, 2),
            Some(1)
        );
        // A part not played frames nothing.
        let mut played = all;
        played[melodic[1]] = false;
        assert_eq!(
            screen.cursor_column(Some(melodic[1]), &played, &column, 2),
            None
        );
        assert_eq!(
            screen.cursor_column(Some(melodic[0]), &played, &column, 2),
            Some(0)
        );
        // The drums fall on no column; no cursor, no frame.
        assert_eq!(screen.cursor_column(Some(drums), &all, &column, 2), None);
        assert_eq!(screen.cursor_column(None, &all, &column, 2), None);
        // One column drawn needs no telling.
        assert_eq!(
            screen.cursor_column(Some(melodic[1]), &all, &[0; 3], 1),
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
            line.color = Some((200, 100, 50));
            // Every part on column 2, the last of two, or past it.
            line.column = if i == 0 { 1 } else { 5 };
        }
        let icons = screen.column_icons(&lines, 2);
        assert!(icons[0].is_empty(), "{icons:?}");
        let expected: Vec<(PartKind, Rgb)> = (0..count)
            .filter(|&i| i != drums && i != 1)
            .map(|i| (kinds[i], (200, 100, 50)))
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
    fn each_column_has_its_own_color_only_beside_others() {
        // One column: no color, whatever a part's column says.
        assert_eq!(Screen::column_color(0, 1), None);
        assert_eq!(Screen::column_color(2, 1), None);
        // Several: a column's color is fixed by its number, not by how many columns there are.
        assert_eq!(Screen::column_color(1, 2), Some(Screen::COLUMN_COLORS[1]));
        assert_eq!(Screen::column_color(1, 5), Some(Screen::COLUMN_COLORS[1]));
        // A part on a column past the last falls on the last, and takes its color.
        assert_eq!(Screen::column_color(7, 3), Some(Screen::COLUMN_COLORS[2]));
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
        let boards = lay_out_columns(&[main, second], 100.0, 1016.0, 1000.0);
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
        let boards = lay_out_columns(&[main, second], 0.0, 1016.0, 20.0);
        let left = boards[0].span(36).expect("C2").x;
        let right = boards[1].span(72).map(|s| s.x + s.w).expect("C5");
        assert!((left - (1016.0 - right)).abs() < 1e-3, "{left} {right}");
        // Three: two gaps, every key as wide, left to right.
        let boards = lay_out_columns(&[main, second, second], 0.0, 1032.0, 1000.0);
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
