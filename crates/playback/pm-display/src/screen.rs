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
//! **A part can be moved to a second piano roll** ([`Shown::second`]), right of the first, so a
//! part with many notes does not bury the rest. The second roll's keys run only over the notes of
//! the parts on it, C to C; the first roll's over the rest of the song. Both share a white key's
//! width, so each takes the share of the width its keys need.
//!
//! **One part is on the screen at a time ([`Shown::focus`])**: with no part played, only the part
//! in focus falls, and the parts on the second roll beside it; the rest is not drawn. Every part
//! played falls, so playing them all shows the whole song. The parts list has a timeline column
//! ([`Overlay::timeline`]): where in the song each part plays, so the arrangement is still seen
//! without its notes on the keys.

use std::cell::RefCell;

use pm_song::{NO_PART, Note, Parts, Song};
use sdl3::pixels::Color;
use sdl3::render::{BlendMode, FPoint, FRect, WindowCanvas};

use crate::choices::{ChoiceHit, ChoiceLayout, ChoiceList};
use crate::color::{Coloring, Scheme};
use crate::color::{Rgb, shade, text_on, tint};
use crate::controls::{self, ControlHit, Controls, Strip};
use crate::keyboard::{KeyRange, Keyboard, note_name};
use crate::lyrics::{self, LyricsView, draw_lyrics};
use crate::pictures;
use crate::sections::{Change, Glide, Sections};
use crate::text::Text;
use crate::view::{
    self, DrumLane, DrumLanes, DrumStrip, Frame, Keys, Lit, Look, Paint, PartView, PianoRoll,
    draw_label, draw_octave, rgb,
};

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
    /// Small lines under the title: the keys, at most [`Screen::HELP_LINES`] lines, one per line
    /// of the string.
    pub help: String,
    /// The parts list, in a column at the right; empty to hide it.
    pub parts: Vec<PartLine>,
    /// The first part in view, when the list is longer than the room for it: it scrolls.
    pub parts_first: usize,
    /// The part the cursor is on, highlighted, if the cursor has been moved.
    pub parts_cursor: Option<usize>,
    /// The *Curated / By channel* switch on the list's heading line, with the side lit that the
    /// parts are grouped by: `Some(true)` by channel. `None` draws no switch, as for a loose
    /// file, whose parts are already by channel.
    pub parts_by_channel: Option<bool>,
    /// The control strip under the help lines; `None` hides it, leaving its row empty.
    pub controls: Option<Controls>,
    /// A list to pick from, over the middle of the screen, if one is open.
    pub choices: Option<ChoiceList>,
    /// The moment the parts list's timeline column marks, in microseconds; `None` leaves the column
    /// out.
    pub timeline: Option<u64>,
    /// Whether the parts list shows only each part's key, light and name: no switches, no
    /// Reset, no *Curated / By channel* switch.
    pub parts_names_only: bool,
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
    /// Whether it is muted and hidden too: while not played, its notes are drawn nowhere. Its
    /// Mute box is crossed.
    pub hidden: bool,
    /// Whether it is soloed: while any part is, only the soloed parts sound.
    pub solo: bool,
    /// Whether its notes fall on the second piano roll.
    pub second: bool,
    /// Its color, when notes are colored by part: its name is drawn in it.
    pub color: Option<Rgb>,
    /// Whether a note of it sounds now, lighting the light beside its name; `None` with the
    /// lights off.
    pub sounding: Option<bool>,
}

/// What a click on the parts list hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelHit {
    /// A part's Play box: toggle whether the player plays it.
    Play(usize),
    /// A part's name, or its row of the timeline: bring it into focus.
    Name(usize),
    /// A part's Mute box: toggle whether it sounds; a right-click mutes and hides it.
    Mute(usize),
    /// A part's Solo box: toggle whether it is soloed.
    Solo(usize),
    /// A part's 2nd box: toggle whether its notes fall on the second piano roll; a right-click
    /// moves every other part there instead.
    Second(usize),
    /// The Reset button on the heading line: every part back as the song opened.
    Reset,
    /// The Play heading over the Play boxes: play every part, or none when all are played.
    PlayAll,
    /// A side of the *Curated / By channel* switch on the heading line: `true` by channel.
    ByChannel(bool),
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
    /// Whether each part's notes fall on the second piano roll, by part number.
    pub second: &'a [bool],
    /// Whether falling notes carry their note's name. While they do, the drum lanes narrow sooner,
    /// so the keys are wide enough for a sharp's name on one line.
    pub note_names: bool,
    /// Whether, with [`Shown::note_names`], every note of a run of one key in a part is named; off,
    /// only the first is.
    pub repeated_names: bool,
    /// Whether each part is muted, by part number.
    pub muted: &'a [bool],
    /// Whether each part is hidden, by part number: while not played, its notes are drawn
    /// nowhere, not even dimmed.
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
    /// The part in focus: every other part not played and not on the second roll is drawn as if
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
    /// Where in the song each part plays, by part number: [`TIMELINE_BINS`] equal stretches of
    /// it, each true when a note of the part sounds in it. For the timeline column.
    activity: Vec<[bool; TIMELINE_BINS]>,
    /// The sections of auto-fit for the last choice of parts it was asked for.
    fitted: RefCell<Option<Fitted>>,
    /// How notes in no part are drawn, in watch mode.
    unassigned: DrumLanes,
    /// Height of a line of [`Text`], which sets the height of the title line.
    line_h: f32,
    /// Height of a line of [`Text::small`], which sets the height of the help lines.
    help_line_h: f32,
    /// Whether the song has lyrics, so the screen keeps a row for them.
    has_lyrics: bool,
    /// Height of the lyrics row over the falling notes; 0 with no row.
    lyrics_h: f32,
}

impl Default for Screen {
    fn default() -> Self {
        Self::new(KeyRange::PIANO)
    }
}

/// The sections of auto-fit for one choice of parts.
#[derive(Debug)]
struct Fitted {
    /// The parts played, hidden and on the second roll they were made for.
    key: (Vec<bool>, Vec<bool>, Vec<bool>),
    /// The first roll's sections.
    main: Sections,
    /// The second roll's, when there is one.
    second: Option<Sections>,
}

/// What auto-fit shows at a moment.
#[derive(Debug, Clone, Copy)]
struct FitNow {
    /// The first roll's keys.
    main: Glide,
    /// The second roll's, when there is one.
    second: Option<Glide>,
    /// The change of keys coming into view on each roll, first and second.
    coming: [Option<Change>; 2],
}

/// Where the parts list lies, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Panel {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    /// Height of a line; line 0 is the heading, line `n + 1` is part `first + n`.
    line_h: f32,
    /// The first part in view.
    first: usize,
    /// How many parts are in view.
    rows: usize,
    /// Left edges of the Play box's column, the Mute box's, the Solo box's, the 2nd box's, the
    /// light's, and the name's; the key's column is left of the Play box. The light's column is
    /// empty with the lights off, and the boxes' with only the names shown.
    play_x: f32,
    mute_x: f32,
    solo_x: f32,
    second_x: f32,
    light_x: f32,
    /// Left edge of the timeline column, between the light's and the name's; as wide as
    /// [`Screen::TIMELINE_W`] in focus mode, empty otherwise.
    timeline_x: f32,
    name_x: f32,
    /// Left edge of the Reset button, at the heading line's right end; none when only the names
    /// are shown.
    reset_x: Option<f32>,
    /// The *Curated / By channel* switch left of Reset, when it is shown: its left edge, where
    /// "By channel" starts, and its right edge.
    switch: Option<(f32, f32, f32)>,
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
    /// The drum strip's widest share of the window.
    const DRUM_SHARE: f32 = 0.35;
    /// A white key's width the drum lanes leave the keys before taking their own, in pixels, with
    /// note names hidden; shown, [`view::WHITE_FOR_NAMES`].
    const COMFORT_WHITE: f32 = 22.0;
    /// The narrowest a drum lane gets to leave the keys room, in pixels.
    const MIN_LANE: f32 = 20.0;
    /// The room between the two piano rolls, in pixels.
    const ROLL_GAP: f32 = 16.0;
    /// The width of the parts list's timeline column, in focus mode, in pixels.
    const TIMELINE_W: f32 = 120.0;
    /// The labels over the parts list's boxes, left to right.
    const BOXES: [&str; 4] = ["Play", "Mute", "Solo", "2nd"];
    /// The label of the button that puts every part back as the song opened.
    const RESET: &str = "Reset";
    /// The two sides of the switch between a packaged song's curated parts and parts by channel.
    const GROUPINGS: [&str; 2] = ["Curated", "By channel"];
    /// A white key's widest, against the keyboard's height, so a few octaves on a wide window
    /// do not make fat notes; the keyboard is centered in the room left over.
    const MAX_WHITE_SHARE: f32 = 0.35;
    /// Lines of help under the title.
    pub const HELP_LINES: usize = 2;
    /// Top of the title line.
    const TITLE_Y: f32 = 4.0;

    /// A screen showing `range`.
    pub fn new(range: KeyRange) -> Self {
        Self {
            range,
            lookahead_us: 3_000_000,
            views: Vec::new(),
            drum_parts: Vec::new(),
            has_drums: false,
            part_keys: Vec::new(),
            part_notes: Vec::new(),
            duration_us: 0,
            activity: Vec::new(),
            fitted: RefCell::new(None),
            unassigned: DrumLanes,
            line_h: Self::GLYPH * Self::TEXT_SCALE,
            help_line_h: Self::GLYPH + 4.0,
            has_lyrics: false,
            lyrics_h: 0.0,
        }
    }

    /// Keeps a row above the falling notes for lyrics drawn in `font`, when the song has lyrics
    /// and `font` is given (the lyrics are shown); otherwise the notes take the room.
    pub fn with_lyrics(mut self, font: Option<&Text>) -> Self {
        self.set_lyrics(font);
        self
    }

    /// As [`Screen::with_lyrics`], for the screen in place: when the lyrics are shown or hidden.
    pub fn set_lyrics(&mut self, font: Option<&Text>) {
        self.lyrics_h = match font {
            Some(font) if self.has_lyrics => lyrics::row_height(font),
            _ => 0.0,
        };
    }

    /// Lays the title and help lines out for `text`: the title in its size, the help in
    /// [`Text::small`].
    pub fn with_text(mut self, text: &Text) -> Self {
        self.line_h = text.line_height();
        self.help_line_h = text.small().line_height();
        self
    }

    /// Where the help line goes, under the title line.
    fn help_y(&self) -> f32 {
        self.line_h + 8.0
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
        screen.drum_parts = vec![false; parts.parts.len()];
        screen.part_keys = vec![None; parts.parts.len() + 1];
        screen.part_notes = vec![Vec::new(); parts.parts.len() + 1];
        screen.duration_us = song.duration_us;
        screen.activity = vec![[false; TIMELINE_BINS]; parts.parts.len()];
        for (i, note) in song.notes.iter().enumerate() {
            let part = parts.note_part.get(i).copied().unwrap_or(NO_PART);
            if let Some(bins) = screen.activity.get_mut(usize::from(part)) {
                let (from, to) = timeline_bins(note.start_us, note.end_us, song.duration_us);
                bins[from..=to].fill(true);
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

    /// The control strip's row, under the help lines, in a frame `width` wide.
    fn controls_row(&self, width: f32) -> FRect {
        let y = self.help_y() + Self::HELP_LINES as f32 * self.help_line_h + 4.0;
        FRect::new(8.0, y, (width - 16.0).max(1.0), self.help_line_h + 8.0)
    }

    /// The lyrics row, under the control strip's row, in a frame `width` wide; `None` when no row
    /// is kept.
    fn lyrics_row(&self, width: f32) -> Option<FRect> {
        let row = self.controls_row(0.0);
        (self.lyrics_h > 0.0).then(|| FRect::new(0.0, row.y + row.h + 6.0, width, self.lyrics_h))
    }

    /// Top of the falling area, under the title, the help lines, the control strip's row, which
    /// is kept while the strip is hidden so the notes do not move, and the lyrics row, if any.
    fn top(&self) -> f32 {
        let row = self.controls_row(0.0);
        row.y + row.h + 6.0 + self.lyrics_h
    }

    /// The control strip as laid out in a frame `width` wide, when the overlay shows it.
    fn strip(&self, text: &Text, width: f32, overlay: &Overlay) -> Option<Strip> {
        let controls = overlay.controls.as_ref()?;
        Some(controls::layout(text, self.controls_row(width), controls))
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
        Some(ChoiceLayout::new(text, self.falling_area(size), list).hit(list, x, y))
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

    /// Where the status starts, right-aligned in a frame `width` wide.
    fn status_x(text: &Text, width: f32, status: &str) -> f32 {
        width - text.width(status) - 8.0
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
        // Less one line for the heading.
        let rows = ((room / line_h).floor() as usize).saturating_sub(1).max(1);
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
        let key_w = overlay
            .parts
            .iter()
            .filter_map(|p| p.key)
            .map(|k| small.width(k.encode_utf8(&mut [0; 4])))
            .fold(0.0, f32::max)
            + pad;
        let names_only = overlay.parts_names_only;
        let box_w = if names_only {
            0.0
        } else {
            Self::BOXES
                .map(|label| small.width(label))
                .into_iter()
                .fold(0.0, f32::max)
                + pad * 0.5
        };
        let lights = overlay.parts.iter().any(|p| p.sounding.is_some());
        let light_w = if lights {
            Self::light_side(text) + pad
        } else {
            0.0
        };
        let timeline_w = if overlay.timeline.is_some() {
            Self::TIMELINE_W + pad
        } else {
            0.0
        };
        let name_w = overlay
            .parts
            .iter()
            .map(|p| small.width(&p.name))
            .fold(small.width("Part"), f32::max);
        let line_h = Self::panel_line_h(text);
        let count = overlay.parts.len();
        let rows = self.part_rows(text, height, count);
        let first = overlay.parts_first.min(count - rows);
        let heading_w = small.width(&Self::parts_heading(first, rows, count));
        let reset_w = if names_only {
            0.0
        } else {
            small.width(Self::RESET) + pad
        };
        let sides = Self::GROUPINGS.map(|label| small.width(label) + pad);
        let switch_w = if overlay.parts_by_channel.is_some() && !names_only {
            sides[0] + sides[1] + pad / 2.0
        } else {
            0.0
        };
        let name_w = name_w.max(heading_w + pad + switch_w + reset_w);
        let boxes = Self::BOXES.len() as f32;
        let w = (key_w + boxes * box_w + light_w + timeline_w + name_w + 2.0 * pad)
            .min(width * Self::PANEL_SHARE);
        let h = (rows + 1) as f32 * line_h + pad;
        let x = (width - w - 8.0).max(0.0);
        let play_x = x + pad + key_w;
        let light_x = play_x + boxes * box_w;
        let reset_x = x + w - pad / 2.0 - reset_w;
        let switch = overlay.parts_by_channel.filter(|_| !names_only).map(|_| {
            let end = reset_x - pad / 2.0;
            let left = end - sides[0] - sides[1];
            (left, left + sides[0], end)
        });
        Some(Panel {
            x,
            y: self.panel_y(),
            w,
            h,
            line_h,
            first,
            rows,
            play_x,
            mute_x: play_x + box_w,
            solo_x: play_x + 2.0 * box_w,
            second_x: play_x + 3.0 * box_w,
            light_x,
            timeline_x: light_x + light_w,
            name_x: light_x + light_w + timeline_w,
            reset_x: (!names_only).then_some(reset_x),
            switch,
        })
    }

    /// The width the piano rolls and the drum strip take from the left of a frame `size`: all of
    /// it with the parts list hidden, otherwise what the list's column leaves.
    fn roll_room(&self, text: &Text, size: (f32, f32), overlay: &Overlay) -> f32 {
        self.panel(text, size, overlay)
            .map_or(size.0, |panel| (panel.x - Panel::PAD).max(1.0))
    }

    /// The side of a check box in the parts list.
    fn box_side(text: &Text) -> f32 {
        (text.small().line_height() * 0.85).max(8.0)
    }

    /// The side and width of a light in the parts list.
    fn light_side(text: &Text) -> f32 {
        (text.small().line_height() * 0.6).max(6.0)
    }

    /// The list's heading over the names: "Part", or which parts are in view when it scrolls.
    fn parts_heading(first: usize, rows: usize, count: usize) -> String {
        if rows < count {
            format!("Part  ({}-{} of {count})", first + 1, first + rows)
        } else {
            "Part".to_owned()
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
        let line = ((y - panel.line_y(0)) / panel.line_h) as usize;
        if line == 0 && panel.reset_x.is_some_and(|reset_x| x >= reset_x) {
            return Some(PanelHit::Reset);
        }
        if line == 0 && (panel.play_x..panel.mute_x).contains(&x) {
            return Some(PanelHit::PlayAll);
        }
        if line == 0
            && let Some((left, split, end)) = panel.switch
            && (left..end).contains(&x)
        {
            return Some(PanelHit::ByChannel(x >= split));
        }
        let part = line.checked_sub(1).filter(|p| *p < panel.rows)? + panel.first;
        Some(if (panel.mute_x..panel.solo_x).contains(&x) {
            PanelHit::Mute(part)
        } else if (panel.solo_x..panel.second_x).contains(&x) {
            PanelHit::Solo(part)
        } else if (panel.second_x..panel.light_x).contains(&x) {
            PanelHit::Second(part)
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
        let shown = shown.map(|s| Shown {
            hidden: focus_hidden.as_deref().unwrap_or(s.hidden),
            ..s
        });
        let top = self.top();
        let keys_h = Self::keys_h(height);
        let hit_y = height - keys_h;

        canvas.set_draw_color(Color::RGB(18, 18, 24));
        canvas.clear();

        // The notes and keys take the width left of the parts list.
        let room = self.roll_room(text, (width, height), overlay);
        let drums = shown.and_then(|shown| self.drum_strip(text, shown, room));
        let strip_w = drums.map_or(0.0, |d| d.width());
        // The drums alone on the screen: their lanes take the width, and there is no keyboard.
        let drums_only = drums.is_some_and(|d| d.detailed);
        let fit = shown
            .filter(|s| s.auto_fit && !drums_only)
            .map(|s| self.fitted_at(&s, now_us));
        let lay_out = |ranges| {
            lay_out_rolls(
                ranges,
                strip_w,
                room - strip_w,
                keys_h * Self::MAX_WHITE_SHARE,
            )
        };
        let (keyboard, second) = match &fit {
            _ if drums_only => (Keyboard::within(self.range, room, 0.0), None),
            // Each roll glides between its sections' keys; laid out at either end, as the
            // second roll's place depends on the first's keys.
            Some(fit) => {
                let (from, from_second) = lay_out((fit.main.from, fit.second.map(|g| g.from)));
                let (to, to_second) = lay_out((fit.main.to, fit.second.map(|g| g.to)));
                let second = from_second
                    .zip(to_second)
                    .zip(fit.second)
                    .map(|((a, b), glide)| Keyboard::blend(&a, &b, glide.progress));
                (Keyboard::blend(&from, &to, fit.main.progress), second)
            }
            None => lay_out(shown.map_or((self.range, None), |s| {
                self.roll_ranges(s.played, s.hidden, s.second)
            })),
        };
        let mut lit = Lit::default();
        let mut lit_second = Lit::default();
        let held = shown.map_or(0, |s| s.held);
        let held_drums = shown.map_or(0, |s| s.held_drums);
        let muted_lanes = shown.map_or([false; DrumLane::ALL.len()], |s| s.muted_lanes);
        let solo_lanes = shown.map_or([false; DrumLane::ALL.len()], |s| s.solo_lanes);

        if let Some(shown) = shown {
            if let Some(strip) = drums {
                draw_lane_guides(canvas, strip, top, hit_y)?;
            }
            if let Some(second) = &second {
                draw_roll_gap(canvas, &keyboard, second, top, height)?;
            }
            // Octave guides: a faint line at each C.
            canvas.set_draw_color(Color::RGB(34, 34, 44));
            let boards = std::iter::once(&keyboard).filter(|_| !drums_only);
            for board in boards.chain(&second) {
                let range = board.range();
                for key in (range.first..=range.last).filter(|k| k % 12 == 0) {
                    if let Some(span) = board.span(key) {
                        canvas.draw_line(FPoint::new(span.x, top), FPoint::new(span.x, hit_y))?;
                    }
                }
            }
            let frame = Frame {
                keyboard: &keyboard,
                top,
                hit_y,
                now_us,
                lookahead_us: self.lookahead_us,
                drums,
                muted_lanes,
                names: shown.note_names,
                repeated_names: shown.repeated_names,
            };
            let second_frame = second.as_ref().map(|keyboard| Frame { keyboard, ..frame });
            let rolls = Rolls {
                main: &frame,
                second: second_frame.as_ref(),
            };
            self.draw_notes(canvas, rolls, shown, (&mut lit, &mut lit_second))?;
            if let Some(fit) = &fit {
                let frames = [Some(&frame), second_frame.as_ref()];
                for (frame, change) in frames.into_iter().zip(fit.coming) {
                    if let (Some(frame), Some(change)) = (frame, change) {
                        draw_fit_change(canvas, frame, change)?;
                    }
                }
            }
            // A drum hit lights its pad whichever roll its part is on.
            for (lane, hit) in lit.lanes.iter_mut().zip(lit_second.lanes) {
                *lane = lane.or(hit);
            }
            draw_loop_marks(canvas, &frame, shown.loop_marks, room)?;
            if let (Some(view), Some(row)) = (shown.lyrics, self.lyrics_row(width)) {
                draw_lyrics(canvas, view, shown.song, now_us, row)?;
            }
        }

        // The line notes reach.
        canvas.set_draw_color(Color::RGB(200, 200, 210));
        canvas.fill_rect(FRect::new(0.0, hit_y - 2.0, room, 2.0))?;

        if !drums_only {
            self.draw_keyboard(canvas, &keyboard, hit_y, keys_h, &lit, held)?;
        }
        if let Some(second) = &second {
            self.draw_keyboard(canvas, second, hit_y, keys_h, &lit_second, held)?;
        }
        if let Some(strip) = drums {
            let pads = Pads {
                lit: &lit,
                held: held_drums,
                muted: muted_lanes,
                solo: solo_lanes,
            };
            draw_pads(canvas, text, strip, hit_y, keys_h, pads)?;
        }
        self.draw_parts(canvas, text, overlay, (width, height))?;
        if let (Some(strip), Some(controls)) = (self.strip(text, width, overlay), &overlay.controls)
        {
            controls::draw(canvas, text, &strip, controls)?;
        }
        self.draw_text(canvas, text, overlay, width, height, keys_h)?;
        if let Some(list) = &overlay.choices {
            ChoiceLayout::new(text, self.falling_area((width, height)), list)
                .draw(canvas, text, list)?;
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
        let strip = self.drum_strip(text, shown, self.roll_room(text, size, overlay))?;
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
    fn drum_strip(&self, text: &Text, shown: Shown, width: f32) -> Option<DrumStrip> {
        if !self.shows_drums(shown.played, shown.second, shown.hidden, shown.drums_always) {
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
            .map(|lane| small.width(lane.name()))
            .fold(0.0, f32::max);
        let lanes = DrumLane::ALL.len() as f32;
        // The keys shown, on one roll or two, want a comfortable white key each; the lanes give
        // up their width to them, down to a narrow lane.
        let (main, second) = self.roll_ranges(shown.played, shown.hidden, shown.second);
        let whites = main.white_keys() + second.map_or(0, |r| r.white_keys());
        let gap = if second.is_some() {
            Self::ROLL_GAP
        } else {
            0.0
        };
        let comfort = if shown.note_names {
            view::WHITE_FOR_NAMES
        } else {
            Self::COMFORT_WHITE
        };
        let keys_need = f32::from(whites) * comfort + gap;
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

    /// Whether the drum strip is shown with `played` the parts played and `second` those on the
    /// second roll: a part with drums is played, or the song has drums and the first roll
    /// [watches](roll_watches) or `drums_always` is on, or the second roll watches with a part
    /// with drums on it. With `hidden` the parts [drawn as hidden](Screen::focus_hidden), the
    /// first roll watching shows it only when a part with drums on it is drawn: the part in
    /// focus.
    fn shows_drums(
        &self,
        played: &[bool],
        second: &[bool],
        hidden: &[bool],
        drums_always: bool,
    ) -> bool {
        let second = self.on_second_roll(second);
        let on_second = |part: usize| second.get(part).copied().unwrap_or(false);
        let drums_played = played
            .iter()
            .zip(&self.drum_parts)
            .any(|(played, drums)| *played && *drums);
        let second_watches_drums = roll_watches(played, second, true)
            && self
                .drum_parts
                .iter()
                .enumerate()
                .any(|(part, drums)| *drums && on_second(part));
        let first_watches_drums = self.drum_parts.iter().enumerate().any(|(part, drums)| {
            *drums && !on_second(part) && !hidden.get(part).copied().unwrap_or(false)
        });
        drums_played
            || second_watches_drums
            || roll_watches(played, second, false) && first_watches_drums
            || drums_always && self.has_drums
    }

    /// Whether a melodic note falls on either roll for `shown`: a part with melodic notes is drawn,
    /// played or on a roll that [watches](roll_watches), and not hidden. Without one the drums are
    /// alone on the screen.
    fn draws_melody(&self, shown: Shown) -> bool {
        let second = self.on_second_roll(shown.second);
        let on = |of: &[bool], part: usize| of.get(part).copied().unwrap_or(false);
        (0..self.part_keys.len())
            .filter(|&part| self.part_keys[part].is_some() && !hidden(part, shown))
            .any(|part| {
                on(shown.played, part) || roll_watches(shown.played, second, on(second, part))
            })
    }

    /// The parts drawn as hidden, by slot of `part_keys` (the parts, then the notes in no part):
    /// those hidden, every part but the one in focus and those on the second roll, and the notes
    /// in no part.
    fn focus_hidden(&self, shown: &Shown) -> Vec<bool> {
        let on = |of: &[bool], part: usize| of.get(part).copied().unwrap_or(false);
        let parts = self.views.len();
        (0..=parts)
            .map(|part| {
                part == parts
                    || on(shown.hidden, part)
                    || part != shown.focus && !on(shown.second, part)
            })
            .collect()
    }

    /// The parts whose keys each piano roll covers with `played` the parts played, `hidden` the
    /// parts hidden and `second` the parts on the second, as slots of `part_keys`: on each roll,
    /// the parts played on it or, when it [watches](roll_watches), its parts not hidden; failing
    /// both, all of its parts with melodic notes, so whether there is a second roll depends only
    /// on `second`. When every melodic note is on the second, it is the one roll; with no melodic
    /// note at all, there are none.
    fn roll_parts(
        &self,
        played: &[bool],
        hidden: &[bool],
        second: &[bool],
    ) -> (Vec<usize>, Option<Vec<usize>>) {
        let on = |part: usize, flags: &[bool]| flags.get(part).copied().unwrap_or(false);
        let melodic = |part: &usize| self.part_keys[*part].is_some();
        let slots = 0..self.part_keys.len();
        // With no melodic note on the second roll there is none, and every part is on the first.
        let second = if slots.clone().filter(melodic).any(|part| on(part, second)) {
            second
        } else {
            &[]
        };
        let parts_of = |on_second: bool| {
            let mine: Vec<usize> = slots
                .clone()
                .filter(melodic)
                .filter(|&part| on(part, second) == on_second)
                .collect();
            let watching = roll_watches(played, second, on_second);
            let drawn: Vec<usize> = mine
                .iter()
                .copied()
                .filter(|&part| {
                    if watching {
                        !on(part, hidden)
                    } else {
                        on(part, played)
                    }
                })
                .collect();
            if drawn.is_empty() { mine } else { drawn }
        };
        match (parts_of(false), parts_of(true)) {
            (main, second) if second.is_empty() => (main, None),
            (main, second) if main.is_empty() => (second, None),
            (main, second) => (main, Some(second)),
        }
    }

    /// The lowest and highest key of `parts`, slots of `part_keys`.
    fn keys_of(&self, parts: &[usize]) -> Option<(u8, u8)> {
        parts
            .iter()
            .filter_map(|&part| self.part_keys[part])
            .reduce(|(lo, hi), (l, h)| (lo.min(l), hi.max(h)))
    }

    /// The keys of the two piano rolls over the whole song, each covering the keys of its
    /// [parts](Screen::roll_parts): with one roll, in whole octaves of at least three; with two,
    /// each C to C over only its own keys.
    fn roll_ranges(
        &self,
        played: &[bool],
        hidden: &[bool],
        second: &[bool],
    ) -> (KeyRange, Option<KeyRange>) {
        let (main, second) = self.roll_parts(played, hidden, second);
        match (
            self.keys_of(&main),
            second.map(|parts| self.keys_of(&parts)),
        ) {
            (Some((lo, hi)), Some(Some((l, h)))) => {
                (KeyRange::fitting(lo, hi), Some(KeyRange::fitting(l, h)))
            }
            (Some((lo, hi)), _) => (KeyRange::around(lo, hi), None),
            _ => (self.range, None),
        }
    }

    /// As [`Screen::roll_ranges`], at `now_us` with auto-fit on: each roll's keys are those of
    /// the [section](Sections) of the song it is in, made once for each choice of parts, gliding
    /// between sections; with the change of keys each roll has coming into view, if any.
    fn fitted_at(&self, shown: &Shown, now_us: u64) -> FitNow {
        let key = (
            shown.played.to_vec(),
            shown.hidden.to_vec(),
            shown.second.to_vec(),
        );
        let mut fitted = self.fitted.borrow_mut();
        if fitted.as_ref().is_none_or(|f| f.key != key) {
            let (main, second) = self.roll_ranges(shown.played, shown.hidden, shown.second);
            let (main_parts, second_parts) =
                self.roll_parts(shown.played, shown.hidden, shown.second);
            let two = second.is_some();
            let sections = |parts: &[usize], whole: KeyRange| {
                let notes = parts
                    .iter()
                    .flat_map(|&part| self.part_notes[part].iter().copied());
                let fit = if two {
                    KeyRange::fitting
                } else {
                    KeyRange::around
                };
                Sections::new(notes, self.duration_us, self.lookahead_us, fit, whole)
            };
            *fitted = Some(Fitted {
                main: sections(&main_parts, main),
                second: second
                    .zip(second_parts)
                    .map(|(whole, parts)| sections(&parts, whole)),
                key,
            });
        }
        let fitted = fitted.as_ref().expect("made above");
        let until = now_us + self.lookahead_us;
        FitNow {
            main: fitted.main.glide_at(now_us),
            second: fitted.second.as_ref().map(|s| s.glide_at(now_us)),
            coming: [
                fitted.main.change_within(now_us, until),
                fitted
                    .second
                    .as_ref()
                    .and_then(|s| s.change_within(now_us, until)),
            ],
        }
    }

    /// `second`, the parts on the second piano roll, when there is one; none when its parts play
    /// no melodic note, as then every part falls on the first.
    fn on_second_roll<'a>(&self, second: &'a [bool]) -> &'a [bool] {
        if self.roll_ranges(&[], &[], second).1.is_some() {
            second
        } else {
            &[]
        }
    }

    /// Draws the notes of the parts the player plays, or every note dimmed when they play none,
    /// each part on its roll, lighting the keys of that roll. A roll with no part played on it
    /// [watches](roll_watches): its parts' notes are drawn dimmed, so it is not left empty. With [`Shown::drums_always`], the drum notes of the parts not drawn
    /// so, hidden or out of focus included, are drawn dimmed too, under the rest, as a guide.
    /// Otherwise a part hidden and not played is drawn in none of these ways.
    fn draw_notes(
        &self,
        canvas: &mut WindowCanvas,
        rolls: Rolls,
        shown: Shown,
        (lit, lit_second): (&mut Lit, &mut Lit),
    ) -> Result<(), sdl3::Error> {
        let frame = rolls.main;
        // With no second roll, every part's notes fall on the first.
        let second: &[bool] = if rolls.second.is_some() {
            shown.second
        } else {
            &[]
        };
        // A part's notes fall in one color, played or not, as its name's chip is drawn: a color
        // that changed at every click read as another part.
        let look = Look::Dim;
        let [guide, watched, by_part] = self.sort_notes(shown, second, frame.now_us);
        // Each list with its look, and whether it holds guides.
        let layers = [
            (&guide, Look::Dim, true),
            (&watched, Look::Dim, false),
            (&by_part, look, false),
        ];
        for (layer, keys, part) in draw_order(layers.len(), self.views.len() + 1) {
            let (lists, look, is_guide) = layers[layer];
            let notes = &lists[part];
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
                    part: (part < self.views.len()).then_some(part),
                },
                keys,
            };
            let on_second = shown.second.get(part).copied().unwrap_or(false);
            match rolls.second.filter(|_| on_second) {
                Some(second) => view.draw(canvas, second, notes, paint, lit_second)?,
                None => view.draw(canvas, frame, notes, paint, lit)?,
            }
        }
        Ok(())
    }

    /// The notes falling at `now_us`, sorted for [`Screen::draw_notes`] into the guide drums, the
    /// notes of a watching roll's parts while a part on the other is played, and the rest drawn,
    /// each as one list per part and then one for notes in no part. `second` is the parts on the
    /// second roll, empty when there is none.
    fn sort_notes(&self, shown: Shown, second: &[bool], now_us: u64) -> [Vec<Vec<Note>>; 3] {
        let watching = !shown.played.iter().any(|p| *p);
        // Whether the first roll watches, and the second.
        let roll_watching =
            [false, true].map(|on_second| roll_watches(shown.played, second, on_second));
        let mut by_part: Vec<Vec<Note>> = vec![Vec::new(); self.views.len() + 1];
        let mut watched: Vec<Vec<Note>> = vec![Vec::new(); self.views.len() + 1];
        let mut guide: Vec<Vec<Note>> = vec![Vec::new(); self.views.len() + 1];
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
            let on_second = second.get(usize::from(part)).copied().unwrap_or(false);
            let roll_watched = roll_watching[usize::from(on_second)];
            // A part out of focus counts as hidden: its drums still fall as a guide.
            if hidden(list, shown) || !(watching || played || roll_watched) {
                if shown.drums_always && note.drums {
                    guide[list].push(*note);
                }
                continue;
            }
            let mut note = *note;
            if !note.drums {
                note.key = (i16::from(note.key) + i16::from(shown.transpose)).clamp(0, 127) as u8;
            }
            if watching || played {
                by_part[list].push(note);
            } else {
                watched[list].push(note);
            }
        }
        [guide, watched, by_part]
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
    ) -> Result<(), sdl3::Error> {
        let Some(panel) = self.panel(text, size, overlay) else {
            return Ok(());
        };
        let small = text.small();
        // Its own column beside the rolls, a shade off the background.
        canvas.set_draw_color(Color::RGB(24, 24, 32));
        canvas.fill_rect(FRect::new(panel.x, panel.y, panel.w, panel.h))?;

        let box_w = panel.mute_x - panel.play_x;
        let centered = |label: &str, column: f32| column + (box_w - small.width(label)) / 2.0;
        let text_y = |line: usize| panel.line_y(line) + 3.0;
        let heading = Color::RGB(140, 140, 150);
        let columns = [panel.play_x, panel.mute_x, panel.solo_x, panel.second_x];
        let switches = !overlay.parts_names_only;
        for (label, column) in Self::BOXES.into_iter().zip(columns).filter(|_| switches) {
            small.draw(canvas, label, centered(label, column), text_y(0), heading)?;
        }
        let count = overlay.parts.len();
        let names = Self::parts_heading(panel.first, panel.rows, count);
        small.draw(canvas, &names, panel.name_x, text_y(0), heading)?;
        let label = Color::RGB(210, 210, 220);
        if let Some(reset_x) = panel.reset_x {
            let reset_w = panel.x + panel.w - Panel::PAD / 2.0 - reset_x;
            canvas.set_draw_color(Color::RGB(110, 110, 125));
            canvas.draw_rect(FRect::new(
                reset_x,
                panel.line_y(0) + 1.0,
                reset_w,
                panel.line_h - 2.0,
            ))?;
            let text_x = reset_x + (reset_w - small.width(Self::RESET)) / 2.0;
            small.draw(canvas, Self::RESET, text_x, text_y(0), label)?;
        }
        if let (Some((left, split, end)), Some(by_channel)) =
            (panel.switch, overlay.parts_by_channel)
        {
            let sides = [(left, split, !by_channel), (split, end, by_channel)];
            for (name, (from, to, on)) in Self::GROUPINGS.into_iter().zip(sides) {
                let rect = FRect::new(from, panel.line_y(0) + 1.0, to - from, panel.line_h - 2.0);
                // Lit as the control strip lights a switch that is on.
                let (fill, edge, ink) = if on {
                    (
                        Color::RGB(96, 80, 32),
                        Color::RGB(255, 220, 120),
                        Color::RGB(255, 220, 120),
                    )
                } else {
                    (Color::RGB(40, 40, 52), Color::RGB(72, 72, 88), label)
                };
                canvas.set_draw_color(fill);
                canvas.fill_rect(rect)?;
                canvas.set_draw_color(edge);
                canvas.draw_rect(rect)?;
                let x = from + (to - from - small.width(name)) / 2.0;
                small.draw(canvas, name, x, text_y(0), ink)?;
            }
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
            for (on, column, fill, crossed) in [
                (part.played, panel.play_x, (255, 220, 120), false),
                (part.muted, panel.mute_x, (230, 110, 110), part.hidden),
                (part.solo, panel.solo_x, (110, 190, 250), false),
                (part.second, panel.second_x, (150, 220, 150), false),
            ]
            .into_iter()
            .filter(|_| switches)
            {
                let rect = FRect::new(column + (box_w - check) / 2.0, check_y, check, check);
                // A hidden part's Mute box is crossed: muted, and its notes not drawn.
                let (colors, mark) = match (on, crossed) {
                    (false, _) => (((38, 38, 50), (88, 88, 104), fill), pictures::Mark::None),
                    (true, cross) => {
                        let mark = if cross {
                            pictures::Mark::Cross
                        } else {
                            pictures::Mark::Check
                        };
                        ((fill, fill, (24, 22, 28)), mark)
                    }
                };
                pictures::check_box(canvas, rect, colors, mark)?;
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
                    Self::TIMELINE_W,
                    panel.line_h - 6.0,
                );
                let color = part.color.unwrap_or((150, 150, 170));
                // One color whether the part is played or not, as its name's chip.
                let ink = shade(color, if silent { 0.35 } else { 0.6 });
                let bins = self
                    .activity
                    .get(i)
                    .copied()
                    .unwrap_or([false; TIMELINE_BINS]);
                self.draw_timeline(canvas, row, &bins, ink, now_us)?;
            }
            small.draw(canvas, &part.name, panel.name_x, text_y(line), rgb(name))?;
        }
        canvas.set_clip_rect(previous);
        Ok(())
    }

    /// Draws one part's row of the timeline in `row`: a bar over each stretch of the song where
    /// `bins` says it plays, in `ink`, and a line at `now_us`.
    fn draw_timeline(
        &self,
        canvas: &mut WindowCanvas,
        row: FRect,
        bins: &[bool; TIMELINE_BINS],
        ink: Rgb,
        now_us: u64,
    ) -> Result<(), sdl3::Error> {
        canvas.set_draw_color(Color::RGB(32, 32, 42));
        canvas.fill_rect(row)?;
        let bin_w = row.w / TIMELINE_BINS as f32;
        canvas.set_draw_color(rgb(ink));
        // Each run of stretches as one bar, so no seams show between them.
        let mut start = None;
        for (at, on) in bins.iter().copied().chain([false]).enumerate() {
            match (on, start) {
                (true, None) => start = Some(at),
                (false, Some(from)) => {
                    let x = row.x + from as f32 * bin_w;
                    canvas.fill_rect(FRect::new(x, row.y, (at - from) as f32 * bin_w, row.h))?;
                    start = None;
                }
                _ => {}
            }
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
        text.draw(canvas, &overlay.title, 8.0, y, white)?;
        let status_x = Self::status_x(text, width, &overlay.status);
        text.draw(canvas, &overlay.status, status_x, y, white)?;

        let lines = overlay.message.len() as f32;
        let mut y = (height - keys_h) / 2.0 - lines * (line_h + 8.0) / 2.0;
        for line in &overlay.message {
            let x = (width - text.width(line)) / 2.0;
            text.draw(canvas, line, x, y, Color::RGB(255, 220, 120))?;
            y += line_h + 8.0;
        }

        // The keys, small, under the title, where no note falls; shrunk together to fit a
        // narrow window.
        let small = text.small();
        let help: Vec<&str> = overlay.help.lines().take(Self::HELP_LINES).collect();
        let widest = help.iter().map(|l| small.width(l)).fold(0.0, f32::max);
        let scale = shrink_to_fit(widest, width - 16.0);
        for (i, line) in help.iter().enumerate() {
            let y = self.help_y() + i as f32 * self.help_line_h;
            small.draw_scaled(canvas, line, 8.0, y, Color::RGB(140, 140, 150), scale)?;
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

fn draw_order(layers: usize, parts: usize) -> impl Iterator<Item = (usize, Keys, usize)> {
    (0..layers).flat_map(move |layer| {
        Keys::PASSES
            .into_iter()
            .flat_map(move |keys| (0..parts).map(move |part| (layer, keys, part)))
    })
}

/// Whether a piano roll watches, the second when `on_second` and the first otherwise, with
/// `played` the parts played and `second` those on the second roll: no part played is on it, so
/// it shows its parts' notes dimmed rather than nothing. True when no part is played at all.
fn roll_watches(played: &[bool], second: &[bool], on_second: bool) -> bool {
    !played
        .iter()
        .enumerate()
        .any(|(part, played)| *played && second.get(part).copied().unwrap_or(false) == on_second)
}

/// Where a frame's notes fall: on the first piano roll, and on the second when a part is on it.
#[derive(Clone, Copy)]
struct Rolls<'a, 'k> {
    main: &'a Frame<'k>,
    second: Option<&'a Frame<'k>>,
}

/// Lays the first roll's keys, and the second's when there is one, out in the `width` pixels from
/// `left`: the second right of the first past [`Screen::ROLL_GAP`], every white key as wide, no
/// wider than `max_white`, and the two centered together when that leaves room.
fn lay_out_rolls(
    (main, second): (KeyRange, Option<KeyRange>),
    left: f32,
    width: f32,
    max_white: f32,
) -> (Keyboard, Option<Keyboard>) {
    let Some(second) = second else {
        return (Keyboard::centered(main, left, width, max_white), None);
    };
    let gap = Screen::ROLL_GAP;
    let whites = f32::from(main.white_keys());
    let whites_second = f32::from(second.white_keys());
    let white = ((width - gap).max(1.0) / (whites + whites_second)).min(max_white);
    let used = white * (whites + whites_second) + gap;
    let x = left + ((width - used) / 2.0).max(0.0);
    let main_w = white * whites;
    let second_x = x + main_w + gap;
    (
        Keyboard::within(main, x, main_w),
        Some(Keyboard::within(second, second_x, white * whites_second)),
    )
}

/// The room between the two rolls: darker than the falling area, from its top to the bottom of
/// the keys, so the rolls read as two.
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
    strip: DrumStrip,
    y: f32,
    h: f32,
    pads: Pads,
) -> Result<(), sdl3::Error> {
    let small = text.small();
    let sideways = sideways_labels(small, strip, h);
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
        let name = strip.slot_name(slot);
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
fn sideways_labels(small: &Text, strip: DrumStrip, pad_h: f32) -> Option<f32> {
    let lane_w = strip.lane_w;
    let widest = (0..strip.slots())
        .map(|slot| small.width(strip.slot_name(slot)))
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
    const ARROW: f32 = 9.0;
    let arrow_y = y - ARROW - 5.0;
    // -1 points left, 1 right, 0 leaves the end as it is.
    let left_way = f32::from(i8::from(to.first > from.first) - i8::from(to.first < from.first));
    let right_way = f32::from(i8::from(to.last > from.last) - i8::from(to.last < from.last));
    for (way, inner_x) in [(left_way, left + 6.0), (right_way, right - 6.0)] {
        if way == 0.0 {
            continue;
        }
        // Two chevrons from the end inward, their points the way the end moves.
        let inward = if inner_x < (left + right) / 2.0 {
            1.0
        } else {
            -1.0
        };
        for n in 0..2u8 {
            let base = inner_x + inward * (f32::from(n) * (ARROW + 3.0) + ARROW / 2.0);
            draw_chevron(canvas, (base, arrow_y), way, ARROW)?;
        }
    }
    Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;
    use pm_song::DRUM_CHANNEL;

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
            screen.shows_drums(&[false, false], &[], &[], false),
            "watching"
        );
        assert!(
            screen.shows_drums(&[false, true], &[], &[], false),
            "the drums played"
        );
        assert!(
            !screen.shows_drums(&[true, false], &[], &[], false),
            "the melody alone"
        );
        assert!(
            !screen.shows_drums(&[true, false], &[true, false], &[], false),
            "the melody's 2nd box with no other melodic part: one roll, not watching"
        );
        let mut two_rolls = Screen {
            drum_parts: vec![false, true, false],
            part_keys: vec![Some((48, 60)), None, Some((60, 72))],
            has_drums: true,
            ..Screen::default()
        };
        assert!(
            two_rolls.shows_drums(&[true, false, false], &[true, false, false], &[], false),
            "the melody alone on the second roll: the first watches"
        );
        assert!(
            two_rolls.shows_drums(&[true, false, false], &[false, true, true], &[], false),
            "the drums on the second roll, not played: the second watches"
        );
        two_rolls.part_keys[2] = None;
        assert!(
            !two_rolls.shows_drums(&[true, false, false], &[true, false, false], &[], false),
            "no melodic part left on the first: one roll"
        );
        assert!(
            screen.shows_drums(&[true, false], &[], &[], true),
            "the melody, drums always"
        );
        screen.drum_parts = vec![false, false];
        screen.has_drums = false;
        assert!(
            !screen.shows_drums(&[true, false], &[], &[], true),
            "a song without drums"
        );
    }

    #[test]
    fn a_roll_watches_when_no_part_played_is_on_it() {
        let first = |played, second| roll_watches(played, second, false);
        let second = |played, second| roll_watches(played, second, true);
        assert!(first(&[false, false], &[]), "nothing played");
        assert!(second(&[false, false], &[false, true]), "nothing played");
        assert!(!first(&[true, false], &[]), "one roll, played");
        assert!(
            first(&[false, true], &[false, true]),
            "the one played is on the second"
        );
        assert!(
            !second(&[false, true], &[false, true]),
            "the one played is on the second"
        );
        assert!(
            second(&[true, false], &[false, true]),
            "the one played is on the first"
        );
        assert!(
            !first(&[true, true], &[false, true]) && !second(&[true, true], &[false, true]),
            "one played on each roll"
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
                    name: format!("Part {i}"),
                    key: None,
                    played: false,
                    muted: false,
                    hidden: false,
                    solo: false,
                    second: false,
                    color: None,
                    sounding: None,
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
            parts_by_channel: Some(false),
            ..overlay(3)
        };
        let wide = screen.panel(&text, size, &full).expect("panel");
        let panel = screen.panel(&text, size, &names).expect("panel");
        assert!(panel.w < wide.w, "{} < {}", panel.w, wide.w);
        assert_eq!((panel.reset_x, panel.switch), (None, None));
        assert_eq!(panel.play_x, panel.light_x, "no box columns");
        // The rolls take what the narrower list leaves.
        assert!(screen.roll_room(&text, size, &names) > screen.roll_room(&text, size, &full));
        assert_eq!(screen.roll_room(&text, size, &Overlay::default()), size.0);
        let line = |l: usize| panel.line_y(l) + 2.0;
        let hit = |x, y| screen.panel_hit(&text, size, &names, x, y);
        assert_eq!(hit(panel.name_x + 2.0, line(1)), Some(PanelHit::Name(0)));
        assert_eq!(hit(panel.x + panel.w - 2.0, line(0)), None, "no Reset");
    }

    #[test]
    fn the_grouping_switch_sits_left_of_reset_only_when_given() {
        let screen = Screen::default();
        let text = Text::debug();
        let size = (1280.0, 720.0);
        let plain = overlay(3);
        let panel = screen.panel(&text, size, &plain).expect("panel");
        assert_eq!(panel.switch, None, "a loose file has no switch");

        let packaged = Overlay {
            parts_by_channel: Some(false),
            ..overlay(3)
        };
        let panel = screen.panel(&text, size, &packaged).expect("panel");
        let (left, split, end) = panel.switch.expect("a switch");
        assert!(
            left > panel.name_x + text.small().width("Part"),
            "right of the heading"
        );
        assert!(end < panel.reset_x.expect("reset"), "left of Reset");
        let y = panel.line_y(0) + panel.line_h / 2.0;
        let hit = |x| screen.panel_hit(&text, size, &packaged, x, y);
        assert_eq!(hit(left + 1.0), Some(PanelHit::ByChannel(false)));
        assert_eq!(hit(split + 1.0), Some(PanelHit::ByChannel(true)));
        assert_eq!(
            hit(panel.reset_x.expect("reset") + 1.0),
            Some(PanelHit::Reset)
        );
        assert_eq!(hit(panel.name_x + 1.0), None, "the heading");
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
            second: &[],
            note_names: true,
            repeated_names: true,
            muted: &played,
            hidden: &played,
            solo: &played,
            loop_marks: [None; 2],
            transpose: 0,
            lyrics: None,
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
        let strip = screen.drum_strip(&text, shown, size.0).expect("drum strip");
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
            second: &off,
            note_names: true,
            repeated_names: true,
            muted,
            hidden: muted,
            solo,
            loop_marks: [None; 2],
            transpose: 0,
            lyrics: None,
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
            second: &off,
            note_names: true,
            repeated_names: true,
            muted: hidden,
            hidden,
            solo: &off,
            loop_marks: [None; 2],
            transpose: 0,
            lyrics: None,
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
            hit(panel.second_x + 2.0, line(2)),
            Some(PanelHit::Second(1))
        );
        assert_eq!(
            panel.light_x, panel.name_x,
            "no light column with the lights off"
        );
        assert_eq!(
            hit(panel.name_x + 20.0, line(3)),
            Some(PanelHit::Name(2)),
            "the name"
        );
        assert_eq!(
            hit(panel.play_x + 2.0, line(0)),
            Some(PanelHit::PlayAll),
            "the Play heading"
        );
        assert_eq!(hit(panel.mute_x + 2.0, line(0)), None, "the Mute heading");
        let reset = panel.x + panel.w - Panel::PAD;
        assert_eq!(
            hit(reset, line(0)),
            Some(PanelHit::Reset),
            "the Reset button"
        );
        assert!(
            panel.reset_x.expect("reset") > panel.name_x + 30.0,
            "right of the heading"
        );
        assert_eq!(
            hit(reset, line(1)),
            Some(PanelHit::Name(0)),
            "a part's line"
        );
        assert_eq!(hit(panel.play_x + 2.0, line(4)), None, "below");
        assert_eq!(hit(5.0, line(1)), None, "left of the list");
        assert_eq!(
            screen.panel_hit(&text, size, &Overlay::default(), panel.play_x, line(1)),
            None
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
    fn a_part_on_the_second_roll_takes_only_the_keys_it_plays() {
        // A bass on channel 0 low down, and a busy part on channel 1 in one octave.
        let song = Song {
            notes: vec![note(36, 0), note(48, 0), note(64, 1), note(69, 1)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let (main, second) = screen.roll_ranges(&[], &[], &[]);
        assert_eq!(
            main,
            KeyRange::around(36, 69),
            "one roll for the whole song"
        );
        assert_eq!(second, None);
        let (main, second) = screen.roll_ranges(&[], &[], &[false, true]);
        assert_eq!(
            main,
            KeyRange {
                first: 36,
                last: 60
            },
            "only the keys the rest of the song plays"
        );
        assert_eq!(
            second,
            Some(KeyRange {
                first: 60,
                last: 72
            })
        );
        let (main, second) = screen.roll_ranges(&[], &[], &[true, true]);
        assert_eq!(
            (main, second),
            (KeyRange::around(36, 69), None),
            "all on the second is one roll"
        );
        // Transposed, the second roll follows the keys the notes sound on.
        let screen = Screen::for_song(&song, &parts, 5);
        let (_, second) = screen.roll_ranges(&[], &[], &[false, true]);
        assert_eq!(
            second,
            Some(KeyRange {
                first: 60,
                last: 84
            })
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
        assert_eq!(
            screen.roll_ranges(&[false, false], &[], &[]),
            (KeyRange::around(28, 76), None),
            "watching shows every key"
        );
        assert_eq!(
            screen.roll_ranges(&[false, true], &[], &[]),
            (KeyRange::around(64, 76), None),
            "the melody's keys only"
        );
        assert_eq!(
            screen.roll_ranges(&[true, true], &[], &[]),
            (KeyRange::around(28, 76), None),
            "both parts' keys"
        );
        // With two rolls, each fits the parts played on it, or all of its parts when none is.
        assert_eq!(
            screen.roll_ranges(&[false, true], &[], &[false, true]),
            (KeyRange::fitting(28, 40), Some(KeyRange::fitting(64, 76))),
        );
        // A hidden part is drawn nowhere while not played, so it widens no roll.
        assert_eq!(
            screen.roll_ranges(&[false, false], &[true, false], &[]),
            (KeyRange::around(64, 76), None),
            "watching, the bass hidden"
        );
        assert_eq!(
            screen.roll_ranges(&[true, false], &[true, false], &[]),
            (KeyRange::around(28, 40), None),
            "hidden but played"
        );
        // A roll with no part played on it watches: its parts not hidden, or all of them.
        assert_eq!(
            screen.roll_ranges(&[true, false], &[false, true], &[false, true]),
            (KeyRange::fitting(28, 40), Some(KeyRange::fitting(64, 76))),
            "every part on the second hidden"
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
            screen.roll_ranges(&played, &[], &[]),
            (KeyRange::around(28, 76), None)
        );
    }

    #[test]
    fn focus_mode_draws_the_part_in_focus_and_those_on_the_second_roll() {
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
        let shown = |focus: usize, second: &'static [bool]| Shown {
            song: &song,
            parts: &parts,
            played: &off,
            second,
            note_names: true,
            repeated_names: true,
            muted: &off,
            hidden: &off,
            solo: &off,
            loop_marks: [None; 2],
            transpose: 0,
            lyrics: None,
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
        assert_eq!(
            screen.roll_ranges(&off, &melody, &[]),
            (KeyRange::around(64, 76), None),
            "the keys fit the part in focus"
        );
        assert!(
            !screen.shows_drums(&off, &[], &melody, false),
            "no drum strip for a melody"
        );
        let drums = screen.focus_hidden(&shown(3, &[]));
        assert!(screen.shows_drums(&off, &[], &drums, false));
        // The drums in focus alone take the width, a lane per sound; beside a melody they do not.
        let text = Text::debug();
        let strip = |focus, second| {
            let shown = shown(focus, second);
            let hidden = screen.focus_hidden(&shown);
            let shown = Shown {
                hidden: &hidden,
                ..shown
            };
            screen.drum_strip(&text, shown, 1280.0)
        };
        let alone = strip(3, &[]).expect("drum strip");
        assert!(alone.detailed && alone.width() == 1280.0, "{alone:?}");
        let beside = strip(3, &[false, true, false, false]).expect("drum strip");
        assert!(
            !beside.detailed,
            "the melody on the second roll: {beside:?}"
        );
        assert_eq!(strip(1, &[]), None, "the melody alone");
        // The strings on the second roll stay in view beside the melody.
        let second = screen.focus_hidden(&shown(1, &[false, false, true, false]));
        assert_eq!(second, [true, false, false, true, true]);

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
            let [guide, _, by_part] = screen.sort_notes(shown, &[], 0);
            assert!(by_part[drums].is_empty(), "the drums are not in focus");
            guide[drums].len()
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
        let marked = screen.activity[0].iter().filter(|b| **b).count();
        assert_eq!(marked, 10, "the first tenth of the song");
    }

    #[test]
    fn the_timeline_takes_a_column_before_the_names_in_focus_mode() {
        let screen = Screen::default();
        let text = Text::debug();
        let size = (1280.0, 720.0);
        let mut overlay = overlay(2);
        let without = screen.panel(&text, size, &overlay).expect("panel");
        assert_eq!(without.timeline_x, without.name_x);
        overlay.timeline = Some(0);
        let panel = screen.panel(&text, size, &overlay).expect("panel");
        assert!(panel.name_x >= panel.timeline_x + Screen::TIMELINE_W);
        let y = panel.line_y(2) + panel.line_h / 2.0;
        assert_eq!(
            screen.panel_hit(&text, size, &overlay, panel.timeline_x + 5.0, y),
            Some(PanelHit::Name(1)),
            "a row of the timeline acts as its name does"
        );
    }

    #[test]
    fn the_drum_lanes_narrow_when_the_keys_need_the_room() {
        let lane_w = |notes: Vec<pm_song::Note>, second: &[bool], width: f32, note_names: bool| {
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
                second,
                note_names,
                repeated_names: true,
                muted: &played,
                hidden: &played,
                solo: &played,
                loop_marks: [None; 2],
                transpose: 0,
                lyrics: None,
                scheme: Scheme::default(),
                held: 0,
                held_drums: 0,
                drums_always: false,
                auto_fit: false,
                muted_lanes: [false; DrumLane::ALL.len()],
                solo_lanes: [false; DrumLane::ALL.len()],
                focus: 0,
            };
            let strip = screen.drum_strip(&Text::debug(), shown, width);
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
        let two = lane_w(split, &[false, true], 1280.0, false);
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
        let (main, second) = screen.roll_ranges(&[], &[], &[false, true]);
        assert_eq!(
            main,
            KeyRange {
                first: 36,
                last: 60
            },
            "the bass, kept"
        );
        assert_eq!(
            second,
            Some(KeyRange {
                first: 60,
                last: 72
            })
        );
    }

    #[test]
    fn the_two_rolls_share_a_key_width_and_split_the_room_by_their_keys() {
        let main = KeyRange {
            first: 36,
            last: 72,
        };
        let second = KeyRange {
            first: 60,
            last: 72,
        };
        let (a, b) = lay_out_rolls((main, Some(second)), 100.0, 1016.0, 1000.0);
        let b = b.expect("second roll");
        assert_eq!(a.white_width(), b.white_width());
        // 22 white keys and 8: 1000 pixels after the gap.
        assert!((a.white_width() - 1000.0 / 30.0).abs() < 1e-3);
        let end = a.span(72).map(|s| s.x + s.w).expect("C5");
        let start = b.span(60).expect("C4").x;
        assert!((start - end - Screen::ROLL_GAP).abs() < 1e-3);
        assert!((b.span(72).map(|s| s.x + s.w).expect("C5") - 1116.0).abs() < 1e-3);
        // Capped keys: the pair is centered.
        let (a, b) = lay_out_rolls((main, Some(second)), 0.0, 1016.0, 20.0);
        let left = a.span(36).expect("C2").x;
        let right = b.expect("second").span(72).map(|s| s.x + s.w).expect("C5");
        assert!((left - (1016.0 - right)).abs() < 1e-3, "{left} {right}");
    }

    #[test]
    fn text_shrinks_to_fit_and_never_grows() {
        assert_eq!(shrink_to_fit(500.0, 1000.0), 1.0);
        assert_eq!(shrink_to_fit(1000.0, 500.0), 0.5);
        assert_eq!(shrink_to_fit(0.0, 500.0), 1.0);
    }
}
