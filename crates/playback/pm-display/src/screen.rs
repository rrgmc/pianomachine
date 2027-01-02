//! Draws a frame: falling notes, the keyboard they fall onto, the parts, and text over them.
//! Keys and falling notes carry their note's name (C, D, E...) wherever it fits; a sharp on a
//! narrow black key keeps its letter's size, with a small sign beside or over it.
//!
//! **Only the parts the player plays are drawn.** Their notes fall in full color; the rest of the
//! song is not drawn, and with no part played nothing falls at all. Whether a part
//! sounds is a separate switch: a part being played can stay audible as a guide, and a part not
//! being played can be muted.
//!
//! **Drum notes do not fall beside the keys.** Drum keys are sounds, not pitches, so they fall
//! on no piano key: a part of drums falls in tracks of its own, a track per drum sound, only on a
//! lane given to it ([`Shown::lane`]), and in a box of its own in [the all-parts
//! grid](Shown::every_grid) with [`Shown::grid_drums`]. Everywhere else the drums are a row of
//! pads across the foot of the screen, a pad per drum, each lighting as its drum is hit: the row
//! is there under the grid where the drums have no box, and with [`Shown::drums_always`] whenever
//! the song has drums, except under a grid whose drums have a box: the box shows them already.
//! With both, it is one row across the whole width rather than two.
//!
//! **There can be several lanes side by side** ([`Shown::lanes`]), and each part falls on
//! one of them ([`Shown::lane`]), so a part with many notes does not bury the rest. With more
//! than one, each lane's keys run only over the notes of its own parts played, C to C, and a
//! lane with no melodic part played on it shows an octave, dimmed, and no notes: a part's lane
//! only says where it falls once played. They share a white key's width, so each takes the share of
//! the width its keys need.
//!
//! **Lettered lanes stand in boxes** where there is [a layout](Shown::layout): each lane drawn is
//! a stage of its own in its box, which keeps its size while the song plays, its keys stretched
//! to fill the box's width (capped against their height and centered). While the
//! player arranges them ([`Shown::arrange`]), the boxes dim and show their lanes' letters, and a
//! bar across the top holds *Shapes* and *Done*.
//!
//! **With no part played the screen is empty**: the lanes keep their keyboards and nothing
//! falls on them. Every part played falls, so playing them all shows the whole song.

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use pm_song::{ChordMark, NO_PART, Note, Parts, Song};
use pm_staff::{Clef, ClusterLayout, Duration, NoteHead, StaffMetrics, StaffStyle};
use sdl3::pixels::Color;
use sdl3::render::{BlendMode, FPoint, FRect, WindowCanvas};
use sm_locale::Catalog;
use sm_ui::Picture;

use crate::choices::{ChoiceHit, ChoiceLayout, ChoiceList};
use crate::chord_lane::{self, LaneBass, LaneType, Voicing};
use crate::color::{Coloring, Rgb, Scheme, pitch_class, shade, soften, text_on, tint};
use crate::color_guide::{ColorGuide, GuideLayout};
use crate::fretted::{self, Fingering, LaneCapo, LaneInstrument, Tuning};
use crate::grid::Grid;
use crate::help::{HelpLayout, HelpSheet};
use crate::keyboard::{KeyRange, KeySpan, Keyboard, note_name};
use crate::lane::{ChordsFrom, Letter};
use crate::layout::Layout;
use crate::lyrics::{self, LyricsView, draw_lyrics};
use crate::names_lane;
use crate::pictures;
use crate::played;
use crate::roll_chords::{self, Layer, RollChords};
use crate::sections::{Change, Glide, Sections};
use crate::sheet::{self, KeptChords, SheetChords, SheetLook, SheetState};
use crate::staff_lane::{self, LaneClef};
use crate::staff_roll::{self, Reach, StaffLine};
use crate::text::Text;
use crate::ui::{DebugTexts, Shapes, outline_rect};
use crate::view::{
    self, Darken, DrumStrip, DrumTrack, DrumTracks, Fate, Frame, Keys, LaneDrums, LaneSimplify,
    Lit, Paint, PartView, PianoRoll, label_box, label_fit_up_to, pass_boxes, queue_label,
    queue_label_up_to, queue_octave, rgb, run_starts,
};

/// The text drawn over the screen.
#[derive(Debug, Clone, Default)]
pub struct Overlay {
    /// The keys sheet, over the whole screen below the title, if it is open.
    pub help: Option<HelpSheet>,
    /// The color guide, over the middle of the screen, if it is open.
    pub color_guide: Option<ColorGuide>,
    /// The parts, for the pictures on each lane's label; the Parts panel lists them.
    pub parts: Vec<PartLine>,
    /// The part the cursor is on, highlighted, if the cursor has been moved.
    pub parts_cursor: Option<usize>,
    /// Whether the cursor is on the Parts panel's Lyrics line rather than on a part: the lane
    /// the lyrics have to themselves is framed instead of a part's.
    pub lyrics_cursor: bool,
    /// When the cursor is on the Parts panel's Chords (Chart) line, the lane (from 0) it sits on:
    /// that lane is framed instead of a part's.
    pub chart_cursor: Option<u8>,
    /// A list to pick from, over the middle of the screen, if one is open.
    pub choices: Option<ChoiceList>,
    /// The language the screen's own words are drawn in. What the app words for itself (the
    /// the parts' names, the lists' lines) arrives already in it.
    pub locale: sm_locale::Locale,
    /// What each lane is called, by lane number from 0, drawn at its top after its number and
    /// in its box while arranging: the name the player gave it, else its one part's name or its
    /// parts' families; empty,
    /// or past the list, for a lane called nothing. A lane is labeled whenever one is named,
    /// even alone.
    pub lane_names: Vec<String>,
    /// The lane whose name is being typed: its name in [`Overlay::lane_names`] is the text so
    /// far, drawn with a caret.
    pub lane_naming: Option<u8>,
    /// Each lane's hourglass after its badge, by lane number from 0, while wait mode is on: lit
    /// (`Some(true)`) on the lane the song waits on, dim on the other lanes that can wait, where a
    /// click ([`Screen::lane_wait_hit`]) makes it the wait lane; `None`, or past the list, draws
    /// none. Empty with wait mode off.
    pub lane_wait: Vec<Option<bool>>,
    /// Points to pixels, and whether the screen is touched.
    pub scale: crate::ui::Scale,
}

impl Overlay {
    /// The screen's words, in [`Overlay::locale`].
    #[must_use]
    pub fn words(&self) -> &'static sm_locale::Catalog {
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
    /// The lane its notes fall on, from 0 for the first.
    pub lane: u8,
    /// Whether its notes fall somewhere other than that lane, so the Parts panel strikes its
    /// lane chip: a drum part played beside a melody on its lane falls in the drum strip
    /// beside the keys (see [`Screen::off_lane`]).
    pub off_lane: bool,
    /// Its color, when notes are colored by part: its name is drawn in it.
    pub color: Option<Rgb>,
    /// The color of its kind picture over the lanes, whatever colors the notes: the color its
    /// part would have when notes are colored by part, so the pictures tell the parts apart even
    /// in the other schemes.
    pub icon_color: Rgb,
    /// Whether a note of it sounds now, lighting the light beside its name; `None` with the
    /// lights off.
    pub sounding: Option<bool>,
    /// Whether it plays the sung line, KaraokeMachine's melody channel: a note is drawn after its
    /// name.
    pub sings: bool,
    /// Whether it is the song's chord part, whose chords the lanes and the lyrics can show:
    /// marked after its name in the Parts panel.
    pub chords: bool,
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
    /// The song's chord chart: the Chords line heading the parts list, never a part's instrument.
    Chords,
}

impl PartKind {
    /// Every kind, in the order the enum has them.
    pub const ALL: [PartKind; 13] = [
        PartKind::Keys,
        PartKind::Mallets,
        PartKind::Guitar,
        PartKind::Bass,
        PartKind::Strings,
        PartKind::Voice,
        PartKind::Brass,
        PartKind::Winds,
        PartKind::Synth,
        PartKind::Drums,
        PartKind::Effects,
        PartKind::Lyrics,
        PartKind::Chords,
    ];

    /// Its name in the API (`PartDto::kind`): `keys`, `guitar`, `drums`…
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            PartKind::Keys => "keys",
            PartKind::Mallets => "mallets",
            PartKind::Guitar => "guitar",
            PartKind::Bass => "bass",
            PartKind::Strings => "strings",
            PartKind::Voice => "voice",
            PartKind::Brass => "brass",
            PartKind::Winds => "winds",
            PartKind::Synth => "synth",
            PartKind::Drums => "drums",
            PartKind::Effects => "effects",
            PartKind::Lyrics => "lyrics",
            PartKind::Chords => "chords",
        }
    }

    /// The kind [`PartKind::name`] names.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }

    /// The catalog key naming this kind of instrument (as the all-parts grid labels its boxes).
    #[must_use]
    pub fn label_key(self) -> &'static str {
        grid_name_id(self)
    }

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

/// The chords the player is holding on a MIDI instrument, for the left hand (below the split) and
/// the right hand (at and above it).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PlayedChords<'a> {
    /// The chord held below the split, if the keys spell one.
    pub left: Option<&'a str>,
    /// The chord held at and above the split, if the keys spell one.
    pub right: Option<&'a str>,
}

/// The keys wait mode waits for while the song stands still, lit on the wait lane: each key still
/// awaited pulses in the lane's color, and turns solid once struck; on a lane of keys each is
/// marked too, a ring turning to a dot once struck, and the keys still awaited glow up behind the
/// notes. A key a bent note's bend takes it to, which passes for it too, has a faint ring. With
/// both hands, each wait lane lights its own keys, in its own color ([`Awaited::split`]). See [the
/// decision](../../../docs/decisions/playback.md#the-song-can-wait-for-the-players-notes-on-one-lane).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Awaited {
    /// The wait lane, by its letter's place from 0 ([`Letter::index`]); `None` lights nothing.
    pub lane: Option<u8>,
    /// The second wait lane, by its letter's place, while the song waits for both hands.
    pub second: Option<u8>,
    /// With [a second wait lane](Awaited::second), the melodic keys each lane awaits, the wait
    /// lane's then the second's, a key both await in both; unread without one.
    pub hands: [u128; 2],
    /// Melodic keys the other wait lane awaits: such a key held is no wrong note on this one.
    pub others: u128,
    /// The keys awaited, one bit per key as they are drawn (transposed): melodic keys, and drum
    /// keys, whose tracks' pads light.
    pub keys: (u128, u128),
    /// Of those, the ones struck since the song stopped: lit solid.
    pub struck: (u128, u128),
    /// Melodic keys that pass for a key still awaited, besides its own: the keys its bend takes it
    /// to. Each has a faint ring, steady, and is not lit.
    pub also: u128,
    /// Every melodic key a bend takes a key awaited to, struck or not: such a key held is no wrong
    /// note.
    pub bent: u128,
    /// Where the pulse of the keys still awaited stands, from 0 (faint) to 1 (strong).
    pub pulse: f32,
}

impl Awaited {
    /// Each wait lane's part, to light on its own keys: the wait lane's, then, with both hands,
    /// the second's, each with its own keys awaited and struck. The drums go with both, lit on
    /// whichever lane's pads. With one lane, it is all the wait lane's.
    #[must_use]
    pub fn split(&self) -> [Option<Awaited>; 2] {
        let Some(second) = self.second else {
            return [Some(*self), None];
        };
        let hand = |at: usize, lane: Option<u8>| {
            let keys = self.hands[at];
            Awaited {
                lane,
                second: None,
                hands: [0; 2],
                others: self.hands[1 - at] | self.others,
                keys: (keys, self.keys.1),
                struck: (self.struck.0 & keys, self.struck.1),
                ..*self
            }
        };
        [Some(hand(0, self.lane)), Some(hand(1, Some(second)))]
    }

    /// The color key `key` (melodic, or a drum key with `drums`) is lit in over `base`, its own
    /// color unlit: the wait lane's color, solid once struck, else mixed into `base` as far as
    /// the pulse goes; `None` for a key not awaited.
    #[must_use]
    pub fn color(&self, key: u8, drums: bool, base: Rgb) -> Option<Rgb> {
        let color = Letter::from_index(usize::from(self.lane?))?.color();
        let (keys, struck) = if drums {
            (self.keys.1, self.struck.1)
        } else {
            (self.keys.0, self.struck.0)
        };
        let bit = 1u128 << key.min(127);
        if keys & bit == 0 {
            return None;
        }
        Some(if struck & bit != 0 {
            color
        } else {
            crate::color::mix(base, color, 0.25 + 0.5 * self.pulse.clamp(0.0, 1.0))
        })
    }

    /// Lights the keys awaited on `keyboard` in `lit`, the wait lane's.
    fn light_keys(&self, keyboard: &Keyboard, lit: &mut Lit) {
        let range = keyboard.range();
        for key in range.first..=range.last {
            let Some(span) = keyboard.span(key) else {
                continue;
            };
            let base = if span.black {
                view::BLACK_KEY
            } else {
                view::WHITE_KEY
            };
            if let Some(color) = self.color(key, false, lit[usize::from(key)].unwrap_or(base)) {
                lit[usize::from(key)] = Some(color);
            }
        }
    }

    /// The melodic keys still awaited: awaited, and not struck yet.
    fn missing(&self) -> u128 {
        self.keys.0 & !self.struck.0
    }

    /// The melodic keys that pass for a key still awaited and are marked faintly: those
    /// [`Awaited::also`] gives that are not awaited themselves, none without a wait lane.
    fn also_marked(&self) -> u128 {
        if self.lane.is_none() {
            return 0;
        }
        self.also & !self.keys.0
    }

    /// The wait lane's color; `None` without one.
    fn lane_color(&self) -> Option<Rgb> {
        Some(Letter::from_index(usize::from(self.lane?))?.color())
    }

    /// The keys `held` that play no note awaited: their note is none of the awaited keys', the
    /// other wait lane's, or the keys a bend takes them to, in any octave. A key an octave off may still count, as the
    /// Practice panel's Octaves says, so only a wrong note is told. None while nothing is
    /// awaited.
    fn wrong(&self, held: u128) -> u128 {
        if self.lane.is_none() || self.keys.0 == 0 {
            return 0;
        }
        let notes = (0..128u8)
            .filter(|&key| (self.keys.0 | self.bent | self.others) & (1u128 << key) != 0)
            .fold(0u16, |notes, key| notes | (1 << (key % 12)));
        (0..128u8)
            .filter(|&key| held & (1u128 << key) != 0 && notes & (1 << (key % 12)) == 0)
            .fold(0, |wrong, key| wrong | (1u128 << key))
    }

    /// Draws a glow rising from each key still awaited on `keyboard`, from the keys (`hit_y`)
    /// toward `top`, a little wider than the key: drawn under the notes, it shows on either side of
    /// the note awaited and above it, however many others cross the line. In the wait lane's
    /// color, brighter as the pulse rises; once some of the chord is struck, the keys still
    /// missing glow lighter, so the ones left stand out; a key struck has none. Each key `held`
    /// that is a wrong note ([`Awaited::wrong`]) glows red.
    fn draw_glow(
        &self,
        canvas: &mut WindowCanvas,
        keyboard: &Keyboard,
        (top, hit_y): (f32, f32),
        held: u128,
    ) -> Result<(), sdl3::Error> {
        let Some(color) = self.lane_color() else {
            return Ok(());
        };
        let tall = ((hit_y - top) * AWAITED_GLOW_SHARE).max(0.0);
        if tall < 1.0 {
            return Ok(());
        }
        let pulse = self.pulse.clamp(0.0, 1.0);
        let peak = AWAITED_GLOW_ALPHA.0 + (AWAITED_GLOW_ALPHA.1 - AWAITED_GLOW_ALPHA.0) * pulse;
        let missing = self.missing();
        let color = if self.keys.0 & self.struck.0 != 0 {
            crate::color::mix(color, (255, 255, 255), AWAITED_GLOW_LIGHTER)
        } else {
            color
        };
        canvas.set_blend_mode(BlendMode::Blend);
        glow(canvas, keyboard, (missing, color, peak), (tall, hit_y))?;
        let wrong = self.wrong(held);
        glow(
            canvas,
            keyboard,
            (wrong, WRONG_GLOW, AWAITED_GLOW_ALPHA.1),
            (tall, hit_y),
        )?;
        canvas.set_blend_mode(BlendMode::None);
        Ok(())
    }

    /// Marks each key awaited on `keyboard`, its keys standing `h` tall from `y` and filled as
    /// `lit` says: a ring while it is still awaited, swelling with the pulse, and a solid dot once
    /// struck. The mark is near black or near white as the key's fill needs
    /// ([`held_mark`]), so it reads on every key whatever color lights it. A key that passes for
    /// one still awaited, the key its bend takes it to ([`Awaited::also`]), has a thinner ring
    /// in half that ink, which does not pulse.
    fn draw_marks(
        &self,
        canvas: &mut WindowCanvas,
        keyboard: &Keyboard,
        (y, h): (f32, f32),
        lit: &Lit,
    ) -> Result<(), sdl3::Error> {
        if self.lane.is_none() || self.keys.0 == 0 {
            return Ok(());
        }
        let also = self.also_marked();
        let range = keyboard.range();
        let mut pen = Shapes::default();
        for key in range.first..=range.last {
            let bit = 1u128 << key;
            if (self.keys.0 | also) & bit == 0 {
                continue;
            }
            let Some(span) = keyboard.span(key) else {
                continue;
            };
            let (spot, fill) = awaited_spot(span, (y, h));
            let fill = lit[usize::from(key)].unwrap_or(fill);
            let ink = held_mark(fill);
            if also & bit != 0 {
                let radius = spot.2 * 0.8;
                pen.circle((spot.0, spot.1), radius, crate::color::mix(fill, ink, 0.5));
                pen.circle((spot.0, spot.1), radius * 0.7, fill);
            } else if self.struck.0 & bit != 0 {
                pen.circle((spot.0, spot.1), spot.2 * 0.8, ink);
            } else {
                let radius = spot.2 * (0.8 + 0.2 * self.pulse.clamp(0.0, 1.0));
                pen.circle((spot.0, spot.1), radius, ink);
                pen.circle((spot.0, spot.1), radius * 0.55, fill);
            }
        }
        pen.draw(canvas)
    }

    /// Lights the pads of the drum keys awaited on `strip` in `lit`, the wait lane's.
    fn light_pads(&self, strip: DrumStrip, lit: &mut Lit) {
        for key in 0..128u8 {
            let slot = strip.slot_of_key(key);
            let base = shade(strip.slot_color(slot), 0.4);
            if let Some(color) = self.color(key, true, base)
                && let Some(track) = lit.tracks.get_mut(slot)
            {
                *track = Some(color);
            }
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
    /// The lane each part's notes fall on, from 0 for the first, by part number; a part
    /// past the list, or on a lane past [`Shown::lanes`], falls on the first or the last.
    pub lane: &'a [u8],
    /// How many lanes there are, side by side: at least one.
    pub lanes: u8,
    /// Whether each lane is hidden on the stage, by lane number from 0: hidden lanes keep
    /// their parts and names, and are skipped when laying out the stage.
    pub lane_hidden: &'a [bool],
    /// What each lane shows, by lane number from 0: its parts' notes, or [chords](LaneType)
    /// voiced on its keys. A lane past the list shows notes.
    pub lane_types: &'a [LaneType],
    /// Whether each lane of chords shows a slash chord's bass, by lane number from 0, read as
    /// [`Shown::lane_types`] is; a lane past the list follows [`Shown::chord_bass`].
    pub lane_bass: &'a [LaneBass],
    /// What each lane of chords is drawn as, by lane number from 0, read as
    /// [`Shown::lane_types`] is: keys, [a fretted instrument's strings](LaneInstrument), or a
    /// musical staff. A lane past the list is keys.
    pub lane_instruments: &'a [LaneInstrument],
    /// Which clef each staff chord lane uses, by lane number from 0, read as
    /// [`Shown::lane_types`] is; a lane past the list uses [`LaneClef::Auto`].
    pub lane_clefs: &'a [LaneClef],
    /// Each lane's [capo](LaneCapo), by lane number from 0, read as [`Shown::lane_types`] is: a
    /// lane of chords drawn on strings or as names shows the shapes held behind it. A lane past
    /// the list has none.
    pub lane_capos: &'a [LaneCapo],
    /// How each lane of drums splits its hits, by lane number from 0, read as
    /// [`Shown::lane_types`] is; a lane past the list has a track per sound.
    pub lane_drums: &'a [LaneDrums],
    /// Whether each lane of notes draws them simplified ([`crate::LaneSimplify`]), by lane
    /// number from 0, read as [`Shown::lane_types`] is; a lane past the list draws them as written.
    pub lane_simplify: &'a [LaneSimplify],
    /// Each lane's own number, from 0, by its place among the lanes drawn, once only some are
    /// [kept](Screen::lanes_kept): how [`Shown::lane_types`] is read. Empty while every lane is
    /// its own.
    pub lane_own: &'a [u8],
    /// Which lanes there are, by lane number from 0, which is then [a letter's
    /// place](crate::Letter::index): the lanes are lettered A to F, each drawn while it exists
    /// and is not [hidden](Shown::lane_hidden), a lane of chords or of [the
    /// lyrics](Shown::lyrics_lane) with no part on it included, and each labeled with its
    /// letter's badge. `None` leaves the screen to infer the lanes, numbered, from the parts
    /// played, as All parts does with its one lane: a lane is drawn while a part played
    /// falls on it, the lyrics have it to themselves, or it shows the song's chart.
    pub lanes_on: Option<&'a [bool]>,
    /// Whether All parts is shown instead of the selected lanes: every part of the song falls on
    /// the whole stage (as one lane, or as [a grid](Shown::every_grid)), and the player's own
    /// lanes and lyrics lane are not drawn alongside it.
    pub every: bool,
    /// Whether [All parts](Shown::every) is drawn as a grid instead: a box per melodic part, each
    /// with its own keys fitted to it, in the Parts panel's order, so a family's parts stand
    /// together. A song with a single melodic part keeps the one lane.
    pub every_grid: bool,
    /// The parts [the grid](Shown::every_grid) has boxes for, by part number, where it shows one
    /// family alone; `None` for every part. The grid alone honors it: where it would hold fewer
    /// than two boxes, a family alone is drawn as a lane of its own instead.
    pub grid_only: Option<&'a [bool]>,
    /// Whether, in [the grid](Shown::every_grid), notes fall as fast as on the whole stage: each
    /// box shows as much less of the song ahead as it is shorter. Off, every box shows the whole
    /// lookahead, and its notes fall slower the shorter it is.
    pub grid_speed: bool,
    /// Whether, in [the grid](Shown::every_grid), the drums are a box of their own, their hits
    /// falling in tracks as on a lane of drums, with the box's pads at its foot. Off, they are a
    /// row of pads across the foot of the grid, and nothing falls into them.
    pub grid_drums: bool,
    /// The shape the lanes stand in: the lanes on each row, from the top, each row a stage of
    /// its own with keys of its own. The rows share the height evenly, so with
    /// [`Shown::grid_speed`] each shows as much less of the song ahead as it is shorter. A grid
    /// of one row, such as [`Grid::default`], stands every lane drawn on that row, however many;
    /// lanes past a grid of more rows go on rows as long as its last.
    pub grid: Grid,
    /// The lanes of [the row of lanes](Shown::grid) this stage is, by their own
    /// numbers, [the every lane](Shown::every) as `None`: only these are drawn, the parts of
    /// the other rows having been moved onto this one. `None` is the whole stage, which draws
    /// every lane the player made, empty ones included.
    pub of_row: Option<&'a [Option<u8>]>,
    /// Whether falling notes carry their note's name. While they do, the drum tracks narrow sooner,
    /// so the keys are wide enough for a sharp's name on one line.
    pub note_names: bool,
    /// Whether, with [`Shown::note_names`], every note of a run of one key in a part is named; off,
    /// only the first is.
    pub repeated_names: bool,
    /// Whether the dots and rings on a fretted lane's neck carry their notes' letters: a
    /// setting of its own, apart from [`Shown::note_names`].
    pub neck_names: bool,
    /// Whether a staff chord lane's noteheads carry their notes' letters beside them: a
    /// setting of its own, apart from [`Shown::note_names`].
    pub staff_names: bool,
    /// Whether a staff lane of notes writes each note's length as a note value (head, stem,
    /// flags and dot) rather than a tail as long as it lasts.
    pub staff_durations: bool,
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
    /// The lane the Lyrics line is on, from 0, as a part's lane is. While no part played
    /// falls on it, the lyrics have that lane to themselves and are drawn there in two rows,
    /// KaraokeMachine's way, instead of in the row above the notes; `None` keeps them in the row.
    pub lyrics_lane: Option<u8>,
    /// How notes are colored.
    pub scheme: Scheme,
    /// Whether the note colors are softened, in every scheme: each note, drum hit and lit key
    /// drawn at [`crate::color::SOFT`] of its color's own brightness.
    pub soft_colors: bool,
    /// Whether a note says how hard it is struck: a strong note marked by a white triangle
    /// across the top of its box, and, where the colors are the pitches', a soft one lifted
    /// toward white.
    /// The drum tracks show it whatever this says.
    pub note_strength: bool,
    /// Whether a note is drawn dark once it starts sounding, to the end of its fall, so the notes
    /// still to play are the brightest on the stage; the key it lights keeps its full color.
    pub dim_sounding: bool,
    /// Whether a note its channel bends shows the key it is bent to, and lights that key as it
    /// sounds ([`pm_song::Bend`]).
    pub bends: bool,
    /// Whether a bend to the next key joins the two notes in one box cut corner to corner,
    /// rather than an arrow.
    pub bend_join: bool,
    /// Whether a lane of chords lights its chords' keys in the notes' colors, as
    /// [`Shown::scheme`] colors them, rather than all in one blue.
    pub chord_note_colors: bool,
    /// Whether a staff chord lane colors its noteheads in the notes' colors rather than blue.
    pub staff_note_colors: bool,
    /// Whether a lane of chords shows a slash chord's bass under the chord, where the lane
    /// does not say (the View panel's switch).
    pub chord_bass: bool,
    /// Which chords the lanes show: none, the song's chart, or those
    /// detected from each part's notes.
    pub roll_chords: RollChords,
    /// The chords drawn over the lyrics, by time, while they are on (the View panel's Chords):
    /// a staff lane names them along its top when it names no chords of its own.
    pub lyric_chords: Option<&'a [ChordMark]>,
    /// Whether a faint line falls across the lanes at every beat, the bar's first in a
    /// color of its own.
    pub beat_lines: bool,
    /// Whether the moment to play is a line a little above the keys ([`Screen::HIT_LINE_US`] of
    /// fall), rather than the keys' top edge: a note crosses it as it sounds and falls on to the
    /// keys.
    pub hit_line: bool,
    /// Where the play line stands on [a staff lane](LaneKind::Staff): a share of its width from
    /// its left.
    pub staff_line: StaffLine,
    /// Whether, with [`Shown::roll_chords`], the chord that last reached the keyboard is named in
    /// each lane's top-right corner.
    pub last_chord: bool,
    /// The part chosen as the song's chord part, whose detected chords [`RollChords::Part`] and
    /// [a lane of the chord part's chords](LaneType::ChordPart) show; `None` leaves it to
    /// [`Screen::chord_part`], the part that names chords longest.
    pub chord_part: Option<usize>,
    /// Whether a lane of chord names writes each name in its root's pitch color rather than in
    /// the chords' blue.
    pub chord_name_colors: bool,
    /// Keys held down on a MIDI instrument, outside its drum channel, one bit per key: drawn with
    /// an outline and a mark, over whatever color the key has. 0 with no MIDI input.
    pub held: u128,
    /// The chords those keys spell, for the left hand (below the split) and right hand (at and
    /// above it): `None` when the setting is off; `Some` when on, with each side `None` where no
    /// chord is held. Drawn beside [the input keyboard](Shown::input_keys) when it shows, else
    /// above the left and right ends of the lanes' keys.
    pub played_chords: Option<PlayedChords<'a>>,
    /// Keys held on the instrument's drum channel (10), one bit per key: their drum tracks' pads are
    /// marked as held keys are, wherever pads are drawn; otherwise they mark nothing.
    pub held_drums: u128,
    /// The keys wait mode is waiting for, lit on the wait lane's keys and pads.
    pub awaited: Awaited,
    /// The player's own instrument, from its lowest key to its highest: [a band across the foot
    /// of the screen](Screen::input_band) draws those keys in full and marks the ones
    /// [held](Shown::held), so a press the lanes' keys do not reach still lands somewhere true.
    /// `None` when the setting is off, or no MIDI instrument is connected to press them on.
    pub input_keys: Option<KeyRange>,
    /// Whether [the row of drum pads](Screen::pads_band) is shown across the foot of the screen
    /// whenever the song has drums, whatever is played: every drum hit of the song lights its pad
    /// as it sounds. Off, the row shows only under [the all-parts grid](Shown::every_grid), which
    /// keeps one of its own; on, that row grows to the whole width and the grid draws none.
    pub drums_always: bool,
    /// Whether each lane's keys fit the section of the song it is in, of at least
    /// fifteen seconds, rather than the whole song.
    pub auto_fit: bool,
    /// The drum tracks silent, muted or left out of a solo, in [`DrumTrack::ALL`]'s order: their
    /// pads are drawn switched off.
    pub muted_tracks: [bool; DrumTrack::ALL.len()],
    /// The drum tracks soloed, in [`DrumTrack::ALL`]'s order: their pads are framed.
    pub solo_tracks: [bool; DrumTrack::ALL.len()],
    /// The parts picked out on the screen (a part, or a lane's), on every lane their notes fall
    /// on, and how far back every other part is now, from 0 to 1
    /// ([`crate::view::spotlight_strength`]); `None` while none is. The parts picked out are
    /// drawn as they always are.
    pub spotlight: Option<(crate::view::Spotlit, f32)>,
    /// Where the lettered lanes stand: each lane drawn stands in its own box of the layout,
    /// [laid out](Layout::rects) over [the stage under the lyrics row](Screen::layout_area),
    /// [`Screen::BOX_GAP`] apart, its keys stretched to fill the box's width. Only while the lanes
    /// are lettered ([`Shown::lanes_on`]) and [All parts](Shown::every) is off; `None`, or a
    /// layout holding none of the lanes drawn, stands them on one row as before.
    pub layout: Option<&'a Layout>,
    /// Arrange, while the player arranges [the layout](Shown::layout) on the Stage: `None` the
    /// rest of the time.
    pub arrange: Option<Arrange>,
}

impl Shown<'_> {
    /// Which notes that have started are drawn dark: those started before now while wait mode is
    /// on ([`Awaited::lane`]), so the notes already played stand back from the ones awaited, else
    /// each as it starts with [`Shown::dim_sounding`].
    #[must_use]
    pub fn darken(&self) -> Darken {
        Darken::of(self.dim_sounding, self.awaited.lane.is_some())
    }
}

/// Arrange on the Stage, as the screen draws it: the notes dimmed, each box showing its lane's
/// letter and name large in its middle (the box is what is grabbed), a bar across the top of the
/// stage with *Shapes* and *Done*, and while a lane is dragged, its badge at the pointer and
/// where it would land lit.
///
/// Every point is in the stage's own pixels, as [`Screen::arrange_hit`] takes them.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Arrange {
    /// The lane being dragged, and where the pointer is: its badge follows it.
    pub dragging: Option<(Letter, (f32, f32))>,
    /// Where the lane dragged would land if dropped now, as [`Layout::drop_at`] finds it: that
    /// box's edge strip, or the whole box for [the middle](crate::layout::Drop::Middle), is lit
    /// in the dragged lane's color.
    pub target: Option<(Letter, crate::layout::Drop)>,
}

/// What a press hit while arranging: see [`Screen::arrange_hit`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrangeHit {
    /// The bar's *Shapes*: opens the list of shapes for the lanes there are.
    Shapes,
    /// The bar's *Done*: ends arranging.
    Done,
    /// A lane's box, anywhere on it: the whole box is the handle a lane is dragged by.
    Lane(Letter),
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
    /// Each part's color when notes are colored by part, by part number: see
    /// [`crate::color::part_colors`].
    part_colors: Vec<Rgb>,
    /// Whether the song has drum notes, in a part or in none.
    has_drums: bool,
    /// The lowest and highest melodic key each part plays, transposed, by part number, then the
    /// notes in no part's; `None` for a part with no melodic note. Empty for a screen not made
    /// for a song, which then has only the first lane.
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
    /// Cached combined timeline for the seek bar, recomputed only when the parts on the lanes or
    /// the seek bar's bin count change.
    seek_cache: RefCell<Option<SeekTimelineCache>>,
    /// Whether each of the song's notes starts a run of its key in its part, by note index; see
    /// [`run_starts`]. Empty for a screen not made for a song.
    run_starts: Vec<bool>,
    /// What becomes of each of the song's notes on a lane that simplifies them, by note index;
    /// see [`view::simplified`]. Empty for a screen not made for a song.
    simple: Vec<Fate>,
    /// The sections of auto-fit for the last choices of parts it was asked for: a few, as [the
    /// grid](Shown::every_grid) asks for one per box every frame.
    fitted: RefCell<Vec<Fitted>>,
    /// Where the last frame drew each lane's label, with the lane's number from 0, for
    /// [`Screen::lane_label_hit`]: a lane's place depends on auto-fit's glide at that moment.
    lane_labels: RefCell<Vec<(FRect, u8)>>,
    /// Where the last frame drew each lane, from its label to the foot of its keys, with the
    /// lane's number from 0, for [`Screen::lane_area_hit`]: a right-click there opens the lane's
    /// menu.
    lane_areas: RefCell<Vec<(FRect, u8)>>,
    /// Where the last frame drew each lane's "⋯" button, at the top right of its falling area,
    /// with the lane's number from 0, for [`Screen::lane_more_hit`]: a click there opens the
    /// lane's menu, as a right-click on the lane does.
    lane_more: RefCell<Vec<(FRect, u8)>>,
    /// Where the last frame drew each lane's dim hourglass, after its badge, with the lane's
    /// number from 0, for [`Screen::lane_wait_hit`]: a click there makes it the wait lane.
    lane_wait: RefCell<Vec<(FRect, u8)>>,
    /// Where the last frame drew each part's notes on the lanes, with the part's number, in the
    /// order they were drawn, for [`Screen::note_hit`]: the notes move with every frame.
    note_spots: RefCell<Vec<(FRect, usize)>>,
    /// Where the last frame drew each part's picture in a lane's label, with the part's number,
    /// for [`Screen::icon_hit`].
    icon_spots: RefCell<Vec<(FRect, usize)>>,
    /// Where the last frame drew each box of [the grid](Shown::every_grid)'s falling notes, in the
    /// stage's pixels, and its parts by part number: a click there off a note picks among them.
    box_spots: RefCell<Vec<(FRect, Vec<usize>)>>,
    /// Where the last frame drew each lane's falling notes, in the stage's own pixels, with the
    /// parts played on it, for [`Screen::lane_box_hit`]: a click anywhere in a lane picks its
    /// next part, as a click in a box of the grid does.
    lane_spots: RefCell<Vec<(FRect, Vec<usize>)>>,
    /// The sheet the lyrics' lane draws, laid out, and where the last frame drew it.
    sheet: RefCell<SheetState>,
    /// The chords of that sheet, for the look and the chord part they were made for.
    sheet_chords: RefCell<Option<KeptChords>>,
    /// The chords [`Screen::lyrics_held`] made, for these chords and this capo.
    lyrics_held: RefCell<Option<HeldMarks>>,
    /// Where the last frame drew each [row of lanes](Shown::grid), from the top, in the stage's
    /// own pixels, for [`Screen::row_divider_hit`]: empty while the lanes stand on one row.
    row_spots: RefCell<Vec<FRect>>,
    /// The area the last frame laid [the layout](Shown::layout)'s boxes in, in the stage's own
    /// pixels: `None` while the lanes did not stand in boxes.
    layout_spot: Cell<Option<FRect>>,
    /// Where the last frame drew each lettered lane's box, in the stage's own pixels, in
    /// reading order: empty while the lanes did not stand in boxes.
    lane_boxes_drawn: RefCell<Vec<(Letter, FRect)>>,
    /// Arrange's bar as the last frame laid it out, in the stage's own pixels, for
    /// [`Screen::arrange_hit`]: `None` while not arranging.
    arrange_bar: RefCell<Option<(FRect, crate::ui::Layer<ArrangeHit>)>>,
    /// How tall Arrange's bar was in the last frame, in pixels: 0 while not arranging. The
    /// boxes stand under it, so a hit test between frames finds them where they were drawn.
    arrange_bar_h: Cell<f32>,
    /// Whether the stage being drawn is a lane's box of [the layout](Shown::layout): its keys
    /// stretch to fill it ([`Screen::stretched_white`]), while the rest of the screen is
    /// left as it is.
    box_stretch: Cell<bool>,
    /// Whether the box of [the layout](Shown::layout) being drawn holds the part under the parts
    /// list's cursor (or the Chords or Lyrics line it is on): its frame is drawn in the cursor's
    /// color, as a box of the grid's is, rather than in the quiet gray around every lane.
    box_cursor: Cell<bool>,
    /// How notes in no part are drawn, as drum guides.
    unassigned: DrumTracks,
    /// Whether the song has lyrics, so the screen keeps a row for them.
    has_lyrics: bool,
    /// The key the song's notes are most likely in, untransposed, for a song whose file writes
    /// none; `None` with no melodic note.
    guessed_key: Option<pm_song::KeySignature>,
    /// Height of the lyrics row over the falling notes; 0 with no row.
    lyrics_h: f32,
    /// Whether the frame being drawn has the lyrics on a lane of their own, so the row above the
    /// notes is given back to them: see [`Shown::lyrics_lane`].
    lyrics_apart: Cell<bool>,
    /// The height the keys take in the stage being drawn, where it is not the one its own height
    /// asks for: [a box of the grid](Screen::grid_keys_h) has shorter keys than a stage.
    keys_h_set: Cell<Option<f32>>,
    /// Whether the frame being drawn is All parts: its stage, and the room between its boxes, are
    /// [tinted](Screen::EVERY_STAGE) so it never passes for the Stage.
    every_tint: Cell<bool>,
    /// Pixels per point of the frame last drawn ([`Overlay::scale`]), so the keys can tell a
    /// screen short to the eye from one only short in pixels: see [`Screen::keys_h`].
    px: Cell<f32>,
    /// The chords detected from each part's notes, transposed, as the lanes label them: each
    /// change's start and the chord's name, by part number. Empty for a screen not made for a
    /// song.
    part_chords: roll_chords::PartMarks,
    /// As [`Screen::part_chords`], each change where it is struck.
    part_chords_struck: roll_chords::PartMarks,
    /// How long each part names a chord, in microseconds, by part number: a lane shows the
    /// chords of the part on it that names them longest.
    part_chords_us: Vec<u64>,
    /// [`Screen::part_chords`] as chord marks, by part number, for the chords over the lyrics
    /// taken from [the chord part](Shown::chord_part).
    part_chord_marks: Vec<Vec<ChordMark>>,
    /// The song's chart voiced for [a lane of chords](LaneType::Chart), transposed; `None` with no
    /// chart.
    chart_voicing: Option<Rc<Voicing>>,
    /// The chords detected from the notes of a set of parts together, voiced for a lane of
    /// chords ([detected](LaneType::Detected) or [the chord part's](LaneType::ChordPart)),
    /// transposed, for the last few sets of parts asked for (by part number, in order); `None`
    /// for a set that names none.
    lane_voicings: RefCell<Vec<PartsVoicing>>,
    /// The notes of a set of parts on [a staff lane](LaneKind::Staff) over the whole song (by
    /// part number, in order), worked out once for the last few sets asked for.
    staff_reaches: RefCell<Vec<(Vec<usize>, Rc<Reach>)>>,
    /// The clef [`LaneClef::Auto`] picks for a staff lane of chords, by the set of parts it
    /// reads (by part number, in order) and the transposition, for the last few asked for: it
    /// reads every note of the song, too much to do each frame.
    chord_clefs: RefCell<Vec<PartsClef>>,
    /// How each chord is held on each fretted instrument, found once; `None` for a chord with
    /// no shape found.
    fingerings: RefCell<Fingerings>,
    /// The part each of the song's notes is in, by note index, for detecting a lane's chords.
    note_part: Vec<u8>,
    /// The semitones the screen was made for, which a lane's chords are transposed by.
    transpose: i8,
}

impl Default for Screen {
    fn default() -> Self {
        Self::new(KeyRange::PIANO)
    }
}

/// A set of parts, by part number in order, and the chords of their notes together, voiced.
type PartsVoicing = (Vec<usize>, Option<Rc<Voicing>>);

/// A set of parts, by part number in order, and a transposition, with the clef their notes pick.
type PartsClef = ((Vec<usize>, i8), Clef);

/// The sections of auto-fit for one choice of parts.
#[derive(Debug)]
struct Fitted {
    /// The parts played, each part's lane, how many lanes, whether the every lane shows,
    /// whether the lane stands alone on the screen rather than on a row of lanes, and the
    /// lookahead, they were made for.
    key: (Vec<bool>, Vec<u8>, u8, bool, bool, u64),
    /// Each lane's sections.
    lanes: Vec<Sections>,
}

/// What auto-fit shows at a moment.
#[derive(Debug, Clone)]
struct FitNow {
    /// Each lane's keys.
    lanes: Vec<Glide>,
    /// The change of keys coming into view on each lane.
    coming: Vec<Option<Change>>,
}

impl Screen {
    /// The room between two lanes, in pixels.
    const LANE_GAP: f32 = 16.0;
    /// How many choices of parts auto-fit keeps the sections of: one for each box of [the
    /// grid](Shown::every_grid), with room for the lanes as played.
    const FITTED_KEPT: usize = 16;
    /// The room between two boxes of [the grid](Shown::every_grid), in pixels.
    const GRID_GAP: f32 = 6.0;
    /// The room between two [rows of lanes](Shown::grid), in pixels: a box's room,
    /// since the rows read as boxes too.
    const ROW_GAP: f32 = Self::GRID_GAP;
    /// The room between two boxes of [the layout](Shown::layout), in pixels: a row's room, in
    /// its color. What [`Layout::rects`], [`Layout::dividers`], [`Layout::drag`] and
    /// [`Layout::drop_at`] are given as their gap, with [`Screen::layout_area`].
    pub const BOX_GAP: f32 = Self::ROW_GAP;
    /// How far either side of the room between two boxes of [the layout](Shown::layout) a press
    /// still counts as on the divider there, in points: multiply by the scale's pixels a point.
    /// The room is only [`Screen::BOX_GAP`] wide, too thin to grab by itself.
    pub const DIVIDER_SLOP: f32 = 8.0;
    /// The color of that room: darker than the stage, so the boxes read as boxes.
    pub const GRID_GAP_COLOR: Rgb = (10, 10, 14);
    /// The stage's color behind All parts: the stage's own warmed a little toward the accent,
    /// which lights All parts' side of the view switch and edges its stage, so the whole song
    /// reads apart from the Stage at a glance without changing how its notes look.
    const EVERY_STAGE: Rgb = (29, 27, 22);
    /// [`Screen::GRID_GAP_COLOR`] behind All parts, warmed as [`Screen::EVERY_STAGE`] is.
    const EVERY_GAP: Rgb = (17, 15, 11);
    /// The width against the height a box of [the grid](Shown::every_grid) is laid out nearest
    /// to: wider than tall, as keys are.
    const GRID_SHAPE: f32 = 1.6;
    /// The room [the grid's row of drum pads](Screen::pads_strip) keeps above and below a line of
    /// its labels, in pixels: the band is that line and a little more, and no taller.
    const PADS_ROOM: f32 = 9.0;
    /// The share of the screen's height [the band of the player's own keyboard](Screen::input_band)
    /// takes, between [`Screen::INPUT_BAND_MIN`] and [`Screen::INPUT_BAND_MAX`] pixels: a smaller
    /// share than the lanes' keys, which it stands under, since across the whole width its keys
    /// are wide enough to read while short.
    const INPUT_BAND_SHARE: f32 = 0.10;
    /// The shortest [that band](Screen::input_band) is drawn, in pixels.
    const INPUT_BAND_MIN: f32 = 40.0;
    /// The tallest [that band](Screen::input_band) is drawn, in pixels.
    const INPUT_BAND_MAX: f32 = 110.0;
    /// The least that must be left for the notes to fall in, in pixels, for [that
    /// band](Screen::input_band) to be drawn at all: under it the band is dropped, as the notes
    /// are what the screen is for.
    const INPUT_BAND_KEEP: f32 = 220.0;
    /// The order of the boxes of [the grid](Shown::every_grid): the melodic percussion last,
    /// under the rest, and the drums last of all where [they have a box](Shown::grid_drums);
    /// otherwise they are [a row of pads](Screen::pads_strip).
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
    /// The most lanes there can be: the 16 cells of the 4 × 4 reference grid.
    pub const MAX_LANES: u8 = 16;

    /// How long a note falls below the hit line before it reaches the keys, in microseconds: a
    /// short way, so the line stays close to the keys, but long enough to see a note cross it.
    pub const HIT_LINE_US: u64 = 250_000;
    /// How far ahead a screen shows unless told otherwise ([`Screen::set_lookahead`]), in
    /// microseconds.
    pub const LOOKAHEAD_US: u64 = 3_000_000;
    /// Each numbered lane's own color, by its cell number from 0, the same whichever song is
    /// shown: its number chip over the lane and the lane chip of every part on it are filled with
    /// it, so a part's lane is told at a glance. One for each of the [`Self::MAX_LANES`] (16)
    /// cells, the first six [the letters'](Letter::color), which [`Screen::lane_color`] gives
    /// for them; the rest only numbered lanes and the old cells still reach.
    const LANE_COLORS: [Rgb; Self::MAX_LANES as usize] = [
        (130, 210, 140),
        (110, 170, 240),
        (240, 150, 90),
        (200, 140, 235),
        (235, 210, 90),
        (90, 205, 205),
        (240, 120, 150),
        (175, 205, 95),
        (195, 165, 125),
        (145, 145, 240),
        (240, 120, 100),
        (100, 215, 175),
        (235, 140, 205),
        (130, 195, 235),
        (230, 185, 115),
        (170, 175, 195),
    ];

    /// The color of [the every lane](Shown::every)'s number chip: a neutral one, as no part's
    /// Play box is in it.
    const EVERY_COLOR: Rgb = (215, 215, 222);

    /// The color of lane `lane`, from 0, out of `lanes`: for the six lettered lanes, [its
    /// letter's](Letter::color); the first lane's own color even when it is the only one, so a
    /// part's chip reads the same whether or not the song has more lanes. A lane past the last is
    /// the last, as its parts fall there.
    #[must_use]
    pub fn lane_color(lane: u8, lanes: u8) -> Rgb {
        let last = lanes.clamp(1, Self::MAX_LANES) - 1;
        let lane = usize::from(lane.min(last));
        Letter::from_index(lane).map_or(Self::LANE_COLORS[lane], Letter::color)
    }

    /// Each part's timeline, by part number: how busily it plays in each of [`TIMELINE_BINS`]
    /// stretches of the song, from 0 to 1. Empty for a screen not made for a song.
    #[must_use]
    pub fn timelines(&self) -> &[[f32; TIMELINE_BINS]] {
        &self.activity
    }

    /// Combined timeline for the parts where `included[part]` is true across `bins` equal stretches
    /// of `song`, from 0 (silent) to 1 (their busiest stretch). All zeroes when no part is included
    /// or none has notes. Cached for the last `(included, bins)` so per-frame calls do no work
    /// until the parts on the lanes or the bar's width change.
    #[must_use]
    pub fn combined_timeline(&self, song: &Song, included: &[bool], bins: usize) -> Vec<f32> {
        let bins = bins.max(1);
        if let Some(cached) = self.seek_cache.borrow().as_ref()
            && cached.bins == bins
            && cached.included.as_slice() == included
        {
            return cached.heights.clone();
        }
        let mut sounding = vec![false; bins];
        let mut onsets = vec![0u32; bins];
        let mut any = false;
        for (i, note) in song.notes.iter().enumerate() {
            let part = usize::from(self.note_part.get(i).copied().unwrap_or(NO_PART));
            if !included.get(part).copied().unwrap_or(false) {
                continue;
            }
            let (from, to) = timeline_bins_n(note.start_us, note.end_us, song.duration_us, bins);
            sounding[from..=to].fill(true);
            onsets[from] = onsets[from].saturating_add(1);
            any = true;
        }
        let heights = if !any {
            vec![0.0; bins]
        } else {
            let busiest = onsets.iter().copied().max().unwrap_or(0).max(1) as f32;
            (0..bins)
                .map(|at| match onsets[at] {
                    0 if sounding[at] => TIMELINE_HELD,
                    0 => 0.0,
                    n => TIMELINE_HELD + (1.0 - TIMELINE_HELD) * (n as f32 / busiest).sqrt(),
                })
                .collect()
        };
        *self.seek_cache.borrow_mut() = Some(SeekTimelineCache {
            included: included.to_vec(),
            bins,
            heights: heights.clone(),
        });
        heights
    }

    /// How far into the song `now_us` is, from 0 to 1, for the mark across the timelines.
    #[must_use]
    pub fn progress(&self, now_us: u64) -> f32 {
        (now_us as f32 / self.duration_us.max(1) as f32).clamp(0.0, 1.0)
    }

    /// The keys of a lane with no melodic part on it, beside others: the octave from middle C.
    const EMPTY_LANE: KeyRange = KeyRange {
        first: 60,
        last: 72,
    };
    /// A white key's widest, against the keyboard's height, so a few octaves on a wide window
    /// do not make fat notes; the keyboard is centered in the room left over.
    const MAX_WHITE_SHARE: f32 = 0.35;
    /// A white key's widest in a stretched box of [the layout](Shown::layout), against the
    /// keyboard's height, the keyboard centered in the room left over: a little over
    /// [`Screen::MAX_WHITE_SHARE`]. A note falls as wide as its key, so keys any wider make fat
    /// notes, and the notes of a chord of three or more run into one wall of color.
    const STRETCH_WHITE_SHARE: f32 = 0.4;
    /// A stage's share of its height the keys take on a tall screen; see [`Screen::keys_h_at`].
    const KEYS_SHARE: f32 = 0.18;
    /// A stage's share of its height the keys take on a short screen; see [`Screen::keys_h_at`].
    const KEYS_SHARE_SHORT: f32 = 0.11;
    /// A stage this many points tall, or shorter, has keys [`Screen::KEYS_SHARE_SHORT`] of it:
    /// an iPad's in landscape is about 640, under the title and the bar.
    const KEYS_SHORT_PT: f32 = 600.0;
    /// A stage this many points tall, or taller, has keys [`Screen::KEYS_SHARE`] of it.
    const KEYS_TALL_PT: f32 = 850.0;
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
    /// The shortest a box of [the grid](Shown::every_grid) is laid out, in lines of the text the
    /// app draws: a keyboard and some three times that of notes falling over it. A box the keys
    /// crowd shows the one thing it is read for, the notes coming, in a sliver, so rows that
    /// short are taken only when no arrangement keeps them.
    ///
    /// It is counted in lines rather than in pixels because the window is drawn at the display
    /// scale: the font the app loads is the only thing in a stage that says how large a pixel
    /// reads to the player, so a tablet at twice the scale asks twice the pixels of a box, as it
    /// does of a line of text.
    const GRID_BOX_MIN_LINES: f32 = 6.0;

    /// A screen showing `range`.
    pub fn new(range: KeyRange) -> Self {
        Self {
            range,
            lookahead_us: Self::LOOKAHEAD_US,
            box_lookahead_us: Cell::new(None),
            views: Vec::new(),
            drum_parts: Vec::new(),
            part_kinds: Vec::new(),
            part_colors: Vec::new(),
            has_drums: false,
            part_keys: Vec::new(),
            part_notes: Vec::new(),
            duration_us: 0,
            activity: Vec::new(),
            seek_cache: RefCell::new(None),
            fitted: RefCell::new(Vec::new()),
            lane_labels: RefCell::new(Vec::new()),
            lane_areas: RefCell::new(Vec::new()),
            lane_more: RefCell::new(Vec::new()),
            lane_wait: RefCell::new(Vec::new()),
            note_spots: RefCell::new(Vec::new()),
            icon_spots: RefCell::new(Vec::new()),
            box_spots: RefCell::new(Vec::new()),
            lane_spots: RefCell::new(Vec::new()),
            sheet: RefCell::default(),
            sheet_chords: RefCell::new(None),
            lyrics_held: RefCell::new(None),
            row_spots: RefCell::new(Vec::new()),
            layout_spot: Cell::new(None),
            lane_boxes_drawn: RefCell::new(Vec::new()),
            arrange_bar: RefCell::new(None),
            arrange_bar_h: Cell::new(0.0),
            box_stretch: Cell::new(false),
            box_cursor: Cell::new(false),
            unassigned: DrumTracks,
            run_starts: Vec::new(),
            simple: Vec::new(),
            has_lyrics: false,
            guessed_key: None,
            lyrics_h: 0.0,
            lyrics_apart: Cell::new(false),
            keys_h_set: Cell::new(None),
            every_tint: Cell::new(false),
            px: Cell::new(1.0),
            part_chords: Vec::new(),
            part_chords_struck: Vec::new(),
            part_chords_us: Vec::new(),
            part_chord_marks: Vec::new(),
            chart_voicing: None,
            lane_voicings: RefCell::new(Vec::new()),
            staff_reaches: RefCell::new(Vec::new()),
            chord_clefs: RefCell::new(Vec::new()),
            fingerings: RefCell::new(HashMap::new()),
            note_part: Vec::new(),
            transpose: 0,
        }
    }

    /// Keeps a row above the falling notes for lyrics drawn in `font`, when the song has lyrics
    /// and `font` is given (the lyrics are shown); otherwise the notes take the room. With
    /// `chords`, chords to draw over the words (the song's chart, or its chord part's, not
    /// empty), the row keeps a line for them; with `two_lines`, the row is two stacked lines
    /// tall.
    pub fn with_lyrics(mut self, font: Option<&Text>, chords: bool, two_lines: bool) -> Self {
        self.set_lyrics(font, chords, two_lines);
        self
    }

    /// As [`Screen::with_lyrics`], for the screen in place: when the lyrics, the chords or the
    /// two-line setting change.
    pub fn set_lyrics(&mut self, font: Option<&Text>, chords: bool, two_lines: bool) {
        self.lyrics_h = match font {
            Some(font) if self.has_lyrics => lyrics::row_height(font, chords, two_lines),
            _ => 0.0,
        };
    }

    /// A screen fitted to the keys `song` plays transposed by `transpose` (leaving out stray
    /// keys, which are not drawn: see [`Song::shown_key_range`]), with a lane for
    /// each melodic part of `parts` and drum tracks for each part with drum notes.
    pub fn for_song(song: &Song, parts: &Parts, transpose: i8) -> Self {
        let shift = |key: u8| (i16::from(key) + i16::from(transpose)).clamp(0, 127) as u8;
        let shown = song.shown_key_range();
        let mut screen = match shown {
            Some((lo, hi)) => Self::new(KeyRange::around(shift(lo), shift(hi))),
            None => Self::default(),
        };
        screen.has_lyrics = !song.lyrics.is_empty();
        let melodic = song.notes.iter().filter(|n| !n.drums);
        screen.guessed_key =
            pm_song::estimate_key(melodic.map(|n| (n.key, n.end_us.saturating_sub(n.start_us))));
        screen.drum_parts = vec![false; parts.parts.len()];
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
        screen.simple = view::simplified(&song.notes, &parts.note_part);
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
                // A stray key stretches neither lane, as it does not stretch the one.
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
        screen.part_chord_marks = screen
            .part_chords
            .iter()
            .map(|marks| {
                marks
                    .iter()
                    .map(|(time_us, _, name)| ChordMark {
                        time_us: *time_us,
                        symbol: name.clone(),
                    })
                    .collect()
            })
            .collect();
        screen.chart_voicing =
            chord_lane::voice(&chord_lane::chart_spans(song, transpose)).map(Rc::new);
        screen.note_part = parts.note_part.clone();
        screen.transpose = transpose;
        screen.views = screen
            .drum_parts
            .iter()
            .map(|&drums| {
                if drums {
                    Box::new(DrumTracks) as Box<dyn PartView>
                } else {
                    Box::new(PianoRoll)
                }
            })
            .collect();
        screen
    }

    /// The song's chord part: `chosen`, when it is one of the song's parts, else the part that
    /// names chords longest; `None` where no part names any.
    #[must_use]
    pub fn chord_part(&self, chosen: Option<usize>) -> Option<usize> {
        if let Some(part) = chosen.filter(|&p| p < self.part_chords_us.len()) {
            return Some(part);
        }
        self.part_chords_us
            .iter()
            .enumerate()
            .filter(|&(_, &us)| us > 0)
            // The first of two equal parts, as the parts list reads.
            .max_by_key(|&(part, &us)| (us, std::cmp::Reverse(part)))
            .map(|(part, _)| part)
    }

    /// The parts that name chords, by part number in order: those worth choosing as the chord
    /// part.
    #[must_use]
    pub fn chord_parts(&self) -> Vec<usize> {
        (0..self.part_chords_us.len())
            .filter(|&p| self.part_chords_us[p] > 0)
            .collect()
    }

    /// The chords detected for `part`, transposed, as chord marks: each change's time and its
    /// name, in English. Empty for a part that names none.
    #[must_use]
    pub fn part_chord_marks(&self, part: usize) -> &[ChordMark] {
        self.part_chord_marks.get(part).map_or(&[], Vec::as_slice)
    }

    /// How far ahead the screen shows, in microseconds: the time a note takes to fall. A new
    /// screen shows [`Screen::LOOKAHEAD_US`].
    #[must_use]
    pub fn lookahead_us(&self) -> u64 {
        self.lookahead_us
    }

    /// Shows `lookahead_us` ahead rather than [`Screen::LOOKAHEAD_US`], at least a tenth of a
    /// second: a short stage that keeps its notes tall, as a compact screen's on a phone.
    /// Auto-fit's sections follow it, as they hold the notes in view.
    pub fn set_lookahead(&mut self, lookahead_us: u64) {
        let lookahead_us = lookahead_us.max(100_000);
        if lookahead_us != self.lookahead_us {
            self.lookahead_us = lookahead_us;
            self.fitted.borrow_mut().clear();
        }
    }

    /// Replaces the per-part colors drawn in [`Scheme::Part`]: called when the player overrides a
    /// part's color, resets parts, or applies a saved view.
    pub fn set_part_colors(&mut self, colors: Vec<Rgb>) {
        self.part_colors = colors;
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
        let whole = height - self.top() - self.keys_h(height);
        let fall = rect.h - keys_h;
        let share = (fall / whole.max(1.0)).clamp(0.05, 1.0);
        Some((self.lookahead_us as f64 * f64::from(share)) as u64)
    }

    /// The lyrics row, at the top of a stage `width` wide; `None` when no row is kept, or the
    /// lyrics are on a lane of their own.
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

    /// The parts' own lane, from 0, that the lyrics have to themselves for `shown`: the
    /// Lyrics line's, while the song has lyrics and they are shown, All parts is off, and no part
    /// played falls on it.
    fn lyrics_alone(&self, shown: &Shown) -> Option<usize> {
        if shown.every {
            return None;
        }
        let lane = shown.lyrics_lane?;
        if shown.lyrics.is_none() || !self.has_lyrics {
            return None;
        }
        let place = Place::of(shown);
        let own = usize::from(lane).min(place.count.saturating_sub(1));
        if Self::is_lane_hidden(shown, own) {
            return None;
        }
        let played = |part: usize| shown.played.get(part).copied().unwrap_or(false);
        let taken = (0..self.views.len()).any(|part| played(part) && place.own(part) == own);
        (!taken).then_some(own)
    }

    /// The lane whose label the last frame drew at `(x, y)`, numbered from 0: a click there names
    /// it.
    pub fn lane_label_hit(&self, x: f32, y: f32) -> Option<u8> {
        self.lane_labels
            .borrow()
            .iter()
            .find(|(spot, _)| {
                x >= spot.x && x < spot.x + spot.w && y >= spot.y && y < spot.y + spot.h
            })
            .map(|&(_, lane)| lane)
    }

    /// The lane the last frame drew at `(x, y)`, in the stage's pixels, numbered from 0: anywhere
    /// from its label to the foot of its keys. A right-click there opens the lane's menu.
    pub fn lane_area_hit(&self, x: f32, y: f32) -> Option<u8> {
        self.lane_areas
            .borrow()
            .iter()
            .find(|(spot, _)| {
                x >= spot.x && x < spot.x + spot.w && y >= spot.y && y < spot.y + spot.h
            })
            .map(|&(_, lane)| lane)
    }

    /// The lane whose dim hourglass the last frame drew at `(x, y)`, in the stage's pixels,
    /// numbered from 0: a click there makes it the lane wait mode waits on.
    pub fn lane_wait_hit(&self, x: f32, y: f32) -> Option<u8> {
        self.lane_wait
            .borrow()
            .iter()
            .find(|(spot, _)| {
                x >= spot.x && x < spot.x + spot.w && y >= spot.y && y < spot.y + spot.h
            })
            .map(|&(_, lane)| lane)
    }

    /// The lane whose "⋯" button the last frame drew at `(x, y)`, in the stage's pixels, numbered
    /// from 0: a click there opens the lane's menu, so a touch screen has it at a tap.
    pub fn lane_more_hit(&self, x: f32, y: f32) -> Option<u8> {
        self.lane_more
            .borrow()
            .iter()
            .find(|(spot, _)| {
                x >= spot.x && x < spot.x + spot.w && y >= spot.y && y < spot.y + spot.h
            })
            .map(|&(_, lane)| lane)
    }

    /// The part whose picture the last frame drew at `(x, y)` in a lane's label, or a box's of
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

    /// The parts played on the lane whose falling notes the last frame drew around `(x, y)`, in
    /// the stage's pixels, by part number: a click there off a note picks the next of them.
    pub fn lane_box_hit(&self, x: f32, y: f32) -> Option<Vec<usize>> {
        self.lane_spots
            .borrow()
            .iter()
            .find(|(spot, _)| {
                x >= spot.x && x < spot.x + spot.w && y >= spot.y && y < spot.y + spot.h
            })
            .map(|(_, parts)| parts.clone())
    }

    /// The part whose note the last frame drew at `(x, y)` on a lane, in the stage's pixels: the
    /// one drawn on top where notes overlap. A click there picks the part.
    pub fn lane_note_hit(&self, x: f32, y: f32) -> Option<usize> {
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
    pub fn lane_note_hit_near(&self, x: f32, y: f32, slop: f32) -> Option<usize> {
        if let Some(part) = self.lane_note_hit(x, y) {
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
        let hit_y = size.1 - self.keys_h(size.1);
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

    /// How tall the keys are in a stage `height` pixels tall, at the scale of the frame last
    /// drawn: see [`Screen::keys_h_at`].
    fn keys_h(&self, height: f32) -> f32 {
        Self::keys_h_at(height, self.px.get())
    }

    /// How tall the keys are in a stage `height` pixels tall at `px` pixels a point:
    /// [`Screen::KEYS_SHARE`] of it on a tall screen, going down to
    /// [`Screen::KEYS_SHARE_SHORT`] on one short to the eye, such as a tablet's in landscape, whose
    /// notes falling need what little height there is more than the keys do; held between 60 and
    /// 200 pixels.
    fn keys_h_at(height: f32, px: f32) -> f32 {
        let points = height / px.max(1.0);
        let tall = ((points - Self::KEYS_SHORT_PT) / (Self::KEYS_TALL_PT - Self::KEYS_SHORT_PT))
            .clamp(0.0, 1.0);
        let share = Self::KEYS_SHARE_SHORT + (Self::KEYS_SHARE - Self::KEYS_SHARE_SHORT) * tall;
        (height * share).clamp(60.0, 200.0)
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
    /// The shortest a box of [the grid](Shown::every_grid) is laid out, in pixels:
    /// [`Screen::GRID_BOX_MIN_LINES`] lines of `text`, which the app loads at the display scale.
    fn grid_box_min_h(text: &Text) -> f32 {
        Self::GRID_BOX_MIN_LINES * text.line_height()
    }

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

    /// The widest a white key gets in a stretched box of [the layout](Shown::layout) under keys
    /// `keys_h` pixels tall: [`Screen::STRETCH_WHITE_SHARE`] of their height, but never so
    /// narrow that a white key's note loses the size of its letter ([`view::WHITE_FOR_LETTER`]).
    fn stretched_white(keys_h: f32) -> f32 {
        (keys_h * Self::STRETCH_WHITE_SHARE)
            .max(view::WHITE_FOR_LETTER)
            .max(NARROW_WHITE)
    }

    /// The height the keys take in the stage being drawn, `height` pixels tall: [what it is told
    /// to take](Screen::keys_h_set), or what its own height asks for.
    fn keys_height(&self, height: f32) -> f32 {
        self.keys_h_set.get().unwrap_or_else(|| self.keys_h(height))
    }

    /// The color behind the notes in the frame being drawn: [tinted](Screen::EVERY_STAGE) on All
    /// parts.
    fn stage_color(&self) -> Rgb {
        if self.every_tint.get() {
            Self::EVERY_STAGE
        } else {
            crate::ui::theme::STAGE
        }
    }

    /// The color of the room between boxes and rows in the frame being drawn: [tinted](Screen::EVERY_GAP)
    /// on All parts.
    fn gap_color(&self) -> Rgb {
        if self.every_tint.get() {
            Self::EVERY_GAP
        } else {
            Self::GRID_GAP_COLOR
        }
    }

    /// The side of the note marking the part that plays the sung line, and of a part's kind
    /// picture.
    fn note_side(text: &Text) -> f32 {
        (text.small().line_height() * 0.8).max(8.0)
    }

    /// Draws one frame at `now_us` into `stage`, a rectangle of `canvas` in pixels, which is
    /// filled first: the notes, the keys, the lanes' labels and the parts list. Everything is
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
        self.px.set(overlay.scale.px.max(1.0));
        self.note_spots.borrow_mut().clear();
        self.icon_spots.borrow_mut().clear();
        self.lane_labels.borrow_mut().clear();
        self.lane_areas.borrow_mut().clear();
        self.lane_more.borrow_mut().clear();
        self.lane_wait.borrow_mut().clear();
        self.box_spots.borrow_mut().clear();
        self.lane_spots.borrow_mut().clear();
        self.row_spots.borrow_mut().clear();
        self.layout_spot.set(None);
        self.lane_boxes_drawn.borrow_mut().clear();
        *self.arrange_bar.borrow_mut() = None;
        self.arrange_bar_h.set(0.0);
        self.lyrics_apart
            .set(shown.is_some_and(|s| self.lyrics_have_lane(&s)));
        self.every_tint.set(shown.is_some_and(|s| s.every));
        let whole = stage;
        // The row of drum pads across the foot of the whole screen takes its band first: the rest
        // is drawn in what is left, so the band stands under the grid and the lanes alike.
        let grid = shown.is_some_and(|s| self.grid_shows(&s));
        let band = shown.and_then(|s| self.pads_band(text, &s, (whole.w, whole.h), grid));
        let pads_taken = band.map_or(0.0, |(_, row)| row.h + Self::GRID_GAP);
        // Then the player's own keyboard, over the pads and under everything else.
        let keys_band = shown.and_then(|s| self.input_band(&s, (whole.w, whole.h), pads_taken));
        let foot = pads_taken + keys_band.map_or(0.0, |row| row.h + Self::GRID_GAP);
        let stage = if foot > 0.0 {
            FRect::new(whole.x, whole.y, whole.w, (whole.h - foot).max(1.0))
        } else {
            whole
        };
        let stage_shown = shown.map(|mut s| {
            if keys_band.is_some() {
                s.played_chords = None;
            }
            s
        });
        let cells = stage_shown.and_then(|s| self.grid_cells(text, &s, (stage.w, stage.h)));
        let drawn = if let Some(cells) = cells.as_ref() {
            self.draw_grid(canvas, text, stage_shown, now_us, overlay, (cells, stage))
        } else {
            self.draw_lanes(canvas, text, stage_shown, now_us, overlay, stage)
        };
        canvas.set_viewport(None);
        drawn?;
        if let Some(s) = shown
            && (band.is_some() || keys_band.is_some())
        {
            canvas.set_viewport(Some(stage_rect(whole)));
            // The room above the bands in the room's own color, as between the boxes of the grid.
            canvas.set_draw_color(rgb(self.gap_color()));
            canvas.fill_rect(FRect::new(
                0.0,
                stage.h,
                whole.w,
                (whole.h - stage.h).max(0.0),
            ))?;
            let drawn = keys_band
                .zip(s.input_keys)
                .map_or(Ok(()), |(row, range)| {
                    self.draw_input_band(
                        canvas,
                        text,
                        range,
                        (s.held, s.soft_colors, s.played_chords),
                        row,
                    )
                })
                .and_then(|()| {
                    band.map_or(Ok(()), |(strip, row)| {
                        self.draw_band(canvas, text, overlay, (&s, strip, row), now_us)
                    })
                });
            canvas.set_viewport(None);
            drawn?;
        }
        Ok(())
    }

    /// Draws [the row of drum pads](Screen::pads_band) `strip` across `row`, lit by every drum
    /// note of the song sounding now.
    fn draw_band(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        overlay: &Overlay,
        (shown, strip, row): (&Shown, DrumStrip, FRect),
        now_us: u64,
    ) -> Result<(), sdl3::Error> {
        let lit = self.pads_lit(shown, strip, now_us);
        let pads = Pads {
            lit: &lit,
            held: shown.held_drums,
            muted: shown.muted_tracks,
            solo: shown.solo_tracks,
            soft: shown.soft_colors,
        };
        draw_pads_band(canvas, text, overlay.words(), strip, row, pads)
    }

    /// Draws `shown` into `area`, a rectangle of the canvas: as one stage, or, where [the
    /// lanes](Shown::grid) do not all fit one row, as a row of lanes under another,
    /// each a stage of its own with keys of its own, under one lyrics row across the top. Where
    /// the notes, pictures and labels were drawn is kept in `area`'s own pixels.
    fn draw_lanes(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        shown: Option<Shown>,
        now_us: u64,
        overlay: &Overlay,
        area: FRect,
    ) -> Result<(), sdl3::Error> {
        let boxes = self.place_lanes(text, overlay, shown, (area.w, area.h));
        if let (Some(whole), Some(boxes)) = (shown, boxes) {
            return self.draw_boxes(canvas, text, (whole, &boxes), now_us, overlay, area);
        }
        self.draw_rows(canvas, text, shown, now_us, overlay, area)?;
        // Arranging with no box to arrange: the bar still stands, over the top, to end it.
        canvas.set_viewport(Some(stage_rect(area)));
        let bar = self.draw_arrange_bar(canvas, text);
        canvas.set_viewport(None);
        bar
    }

    /// Lays out where the lanes of `shown` stand in a stage `size`, and keeps it for the hit
    /// tests: Arrange's bar while arranging, and each lane's box of [the layout](Shown::layout)
    /// when they stand in boxes, which it gives back as [`Screen::lane_boxes`] does.
    fn place_lanes(
        &self,
        text: &Text,
        overlay: &Overlay,
        shown: Option<Shown>,
        size: (f32, f32),
    ) -> Option<Vec<(Letter, u8, FRect)>> {
        self.layout_spot.set(None);
        self.lane_boxes_drawn.borrow_mut().clear();
        *self.arrange_bar.borrow_mut() = None;
        self.arrange_bar_h.set(0.0);
        let whole = shown?;
        if whole.arrange.is_some() && !whole.every {
            self.arrange_bar_h
                .set(Self::arrange_bar_height(text, overlay.scale));
            *self.arrange_bar.borrow_mut() = Some(self.arrange_bar_layout(text, overlay, size.0));
        }
        let boxes = self.lane_boxes(&whole, size)?;
        self.layout_spot.set(Some(self.boxes_area(size)));
        *self.lane_boxes_drawn.borrow_mut() = boxes.iter().map(|&(l, _, r)| (l, r)).collect();
        Some(boxes)
    }

    /// [`Screen::draw_lanes`] with no layout: as one stage, or as rows of lanes.
    fn draw_rows(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        shown: Option<Shown>,
        now_us: u64,
        overlay: &Overlay,
        area: FRect,
    ) -> Result<(), sdl3::Error> {
        let rows = shown.as_ref().and_then(|s| self.lane_rows(s));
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
        canvas.set_draw_color(rgb(self.gap_color()));
        canvas.fill_rect(FRect::new(0.0, 0.0, area.w, area.h))?;
        if let (Some(view), Some(row)) = (whole.lyrics, self.lyrics_row(area.w)) {
            canvas.set_draw_color(rgb(self.stage_color()));
            canvas.fill_rect(row)?;
            draw_lyrics(canvas, view, whole.song, now_us, row)?;
        }
        let row_rects = self.row_rects(&whole.grid, rows.len(), (area.w, area.h));
        self.row_spots.borrow_mut().clone_from(&row_rects);
        for (row, rect) in rows.iter().zip(&row_rects) {
            let rect = *rect;
            let (played, lane) = Self::row_parts(&whole, row);
            let shown = self.row_shown(&whole, row, (&played, &lane));
            canvas.set_viewport(Some(stage_rect(FRect::new(
                area.x + rect.x,
                area.y + rect.y,
                rect.w,
                rect.h,
            ))));
            let spots = self.spots_kept();
            self.box_lookahead_us.set(self.box_lookahead(
                &whole,
                (area.w, area.h),
                rect,
                self.keys_h(rect.h),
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
            self.move_spots(spots, (rect.x, rect.y));
        }
        canvas.set_viewport(None);
        Ok(())
    }

    /// How many notes, pictures, labels and lanes the frame has kept the places of so far, for
    /// [`Screen::move_spots`] to move only those a stage drawn after adds.
    fn spots_kept(&self) -> [usize; 7] {
        [
            self.note_spots.borrow().len(),
            self.icon_spots.borrow().len(),
            self.lane_labels.borrow().len(),
            self.lane_spots.borrow().len(),
            self.lane_areas.borrow().len(),
            self.lane_more.borrow().len(),
            self.lane_wait.borrow().len(),
        ]
    }

    /// Moves the places kept since [`Screen::spots_kept`] gave `from` by `(dx, dy)`: a stage
    /// drawn in a row or a box keeps them in its own pixels, and every hit test takes the whole
    /// stage's.
    fn move_spots(
        &self,
        [notes, icons, labels, lanes, areas, more, wait]: [usize; 7],
        (dx, dy): (f32, f32),
    ) {
        let shift = |spot: &mut FRect| {
            spot.x += dx;
            spot.y += dy;
        };
        for (spot, _) in &mut self.note_spots.borrow_mut()[notes..] {
            shift(spot);
        }
        for (spot, _) in &mut self.icon_spots.borrow_mut()[icons..] {
            shift(spot);
        }
        for (spot, _) in &mut self.lane_labels.borrow_mut()[labels..] {
            shift(spot);
        }
        for (spot, _) in &mut self.lane_spots.borrow_mut()[lanes..] {
            shift(spot);
        }
        for (spot, _) in &mut self.lane_areas.borrow_mut()[areas..] {
            shift(spot);
        }
        for (spot, _) in &mut self.lane_more.borrow_mut()[more..] {
            shift(spot);
        }
        for (spot, _) in &mut self.lane_wait.borrow_mut()[wait..] {
            shift(spot);
        }
    }

    /// The area [the layout](Shown::layout)'s boxes are laid in, in a stage `(width, height)`:
    /// under the lyrics row, and under Arrange's bar while arranging.
    fn boxes_area(&self, (width, height): (f32, f32)) -> FRect {
        let top = self.top() + self.arrange_bar_h.get();
        FRect::new(0.0, top, width.max(1.0), (height - top).max(1.0))
    }

    /// Each lane shown in its box of [the layout](Shown::layout) of `shown`, in a stage `size`:
    /// its letter, its own number and its box, in reading order. `None` when the lanes do not
    /// stand in boxes: they are not lettered, All parts shows, there is no layout, or it holds
    /// none of the lanes shown.
    ///
    /// A lane is shown when [`Shown::lanes_on`] has it and it is not hidden, as the app's
    /// `Lanes::shown` says, so the boxes drawn are the ones the app arranges, drags dividers
    /// between and fits the lookahead to. [`Screen::lanes_kept`] keeps one more: with no lane
    /// shown, it leaves lane A standing empty, which is not a lane and stands on its own, in no
    /// box.
    fn lane_boxes(&self, shown: &Shown, size: (f32, f32)) -> Option<Vec<(Letter, u8, FRect)>> {
        let layout = shown.layout?;
        let on = shown.lanes_on.filter(|_| !shown.every)?;
        let drawn = |letter: Letter| {
            let own = letter.index();
            on.get(own).copied().unwrap_or(false) && !Self::is_lane_hidden(shown, own)
        };
        let boxes: Vec<(Letter, u8, FRect)> = layout
            .rects(self.boxes_area(size), drawn, Self::BOX_GAP)
            .into_iter()
            .map(|(letter, rect)| (letter, letter.index() as u8, rect))
            .collect();
        (!boxes.is_empty()).then_some(boxes)
    }

    /// `shown` as the box of its lane `number` draws it: [a row](Screen::row_shown) of that lane
    /// alone, `played` and `lane` from [`Screen::row_parts`], with no layout of its own.
    fn box_shown<'a>(
        &self,
        shown: &Shown<'a>,
        row: &'a [Option<u8>],
        (played, lane): (&'a [bool], &'a [u8]),
    ) -> Shown<'a> {
        Shown {
            layout: None,
            arrange: None,
            ..self.row_shown(shown, row, (played, lane))
        }
    }

    /// Draws `whole` into `area`, a rectangle of the canvas, each lane drawn in its box of
    /// `boxes`, a stage of its own whose keys stretch to fill it, under one lyrics row across the
    /// top; then, while arranging, Arrange over them. Where the notes, pictures and labels were
    /// drawn is kept in `area`'s own pixels.
    fn draw_boxes(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        (whole, boxes): (Shown, &[(Letter, u8, FRect)]),
        now_us: u64,
        overlay: &Overlay,
        area: FRect,
    ) -> Result<(), sdl3::Error> {
        canvas.set_viewport(Some(stage_rect(area)));
        // The room between the boxes, in the room's own color, as between rows.
        canvas.set_draw_color(rgb(self.gap_color()));
        canvas.fill_rect(FRect::new(0.0, 0.0, area.w, area.h))?;
        if let (Some(view), Some(row)) = (whole.lyrics, self.lyrics_row(area.w)) {
            canvas.set_draw_color(rgb(self.stage_color()));
            canvas.fill_rect(row)?;
            draw_lyrics(canvas, view, whole.song, now_us, row)?;
        }
        let rows: Vec<[Option<u8>; 1]> = boxes.iter().map(|&(_, n, _)| [Some(n)]).collect();
        for (row, &(_, _, rect)) in rows.iter().zip(boxes) {
            let (played, lane) = Self::row_parts(&whole, row);
            let shown = self.box_shown(&whole, row, (&played, &lane));
            canvas.set_viewport(Some(stage_rect(FRect::new(
                area.x + rect.x,
                area.y + rect.y,
                rect.w,
                rect.h,
            ))));
            let spots = self.spots_kept();
            self.box_lookahead_us.set(self.box_lookahead(
                &whole,
                (area.w, area.h),
                rect,
                self.keys_h(rect.h),
            ));
            self.box_stretch.set(true);
            self.box_cursor
                .set(boxes.len() > 1 && Self::holds_cursor(&whole, overlay, row[0]));
            let drawn = self.draw_stage(
                canvas,
                text,
                Some(shown),
                now_us,
                overlay,
                ((rect.w, rect.h), Inside::Row),
            );
            self.box_cursor.set(false);
            self.box_stretch.set(false);
            self.box_lookahead_us.set(None);
            drawn?;
            self.move_spots(spots, (rect.x, rect.y));
        }
        let drawn = match whole.arrange {
            Some(arrange) => {
                canvas.set_viewport(Some(stage_rect(area)));
                self.draw_arrange(canvas, text, overlay, arrange, boxes)
                    .and_then(|()| self.draw_arrange_bar(canvas, text))
                    .and_then(|()| draw_ghost(canvas, text, overlay.scale, arrange))
            }
            None => Ok(()),
        };
        canvas.set_viewport(None);
        drawn
    }

    /// Whether lane `number`, standing in a box of its own, holds what the parts list's cursor is
    /// on: the part, while it is played on that lane, or the Chords or Lyrics line, while that
    /// lane shows them.
    fn holds_cursor(whole: &Shown, overlay: &Overlay, number: Option<u8>) -> bool {
        let Some(number) = number else {
            return false;
        };
        if overlay.lyrics_cursor {
            return whole.lyrics_lane == Some(number);
        }
        if let Some(chart) = overlay.chart_cursor {
            return chart == number;
        }
        overlay.parts_cursor.is_some_and(|part| {
            whole.played.get(part).copied().unwrap_or(false)
                && whole.lane.get(part).copied() == Some(number)
        })
    }

    /// The area the last frame laid [the layout](Shown::layout)'s boxes in: the stage under the
    /// lyrics row, and under Arrange's bar while arranging. `None` while the lanes did not stand
    /// in boxes. In the stage's own pixels, from the top left of the `stage` given to
    /// [`Screen::draw`], as every other hit test ([`Screen::icon_hit`],
    /// [`Screen::lane_label_hit`], [`Screen::arrange_hit`]) takes them: what to give
    /// [`Layout::dividers`], [`Layout::drag`] and [`Layout::drop_at`], with
    /// [`Screen::BOX_GAP`].
    #[must_use]
    pub fn layout_area(&self) -> Option<FRect> {
        self.layout_spot.get()
    }

    /// Each lettered lane's box as the last frame drew it, in the stage's own pixels, in reading
    /// order: empty while the lanes did not stand in boxes.
    #[must_use]
    pub fn lane_boxes_drawn(&self) -> Vec<(Letter, FRect)> {
        self.lane_boxes_drawn.borrow().clone()
    }

    /// What a press at `(x, y)` hits while arranging, as the last frame drew it, in the stage's
    /// own pixels as [`Screen::layout_area`]: the bar's *Shapes* or *Done*, or a lane's box,
    /// anywhere on it. `None` elsewhere, and whenever the last frame was not arranging.
    #[must_use]
    pub fn arrange_hit(&self, x: f32, y: f32) -> Option<ArrangeHit> {
        let bar = self.arrange_bar.borrow();
        let (rect, layer) = bar.as_ref()?;
        if crate::ui::inside(*rect, x, y) {
            return layer.hit(x, y);
        }
        self.lane_boxes_drawn
            .borrow()
            .iter()
            .find(|(_, r)| crate::ui::inside(*r, x, y))
            .map(|&(letter, _)| ArrangeHit::Lane(letter))
    }

    /// Where the last frame drew what `hit` names while arranging, in the stage's own pixels:
    /// the bar's *Shapes*, to hang its list from, or *Done*; a lane's box. `None` when the last
    /// frame was not arranging, or drew no such thing.
    #[must_use]
    pub fn arrange_button(&self, hit: ArrangeHit) -> Option<FRect> {
        let bar = self.arrange_bar.borrow();
        let (_, layer) = bar.as_ref()?;
        if let ArrangeHit::Lane(letter) = hit {
            return self
                .lane_boxes_drawn
                .borrow()
                .iter()
                .find(|&&(l, _)| l == letter)
                .map(|&(_, r)| r);
        }
        layer
            .widgets
            .iter()
            .find(|w| w.hit == Some(hit))
            .map(|w| w.rect)
    }

    /// How tall Arrange's bar is: a button's height and a little room around it.
    #[must_use]
    pub fn arrange_bar_height(text: &Text, scale: crate::ui::Scale) -> f32 {
        arrange_button_h(text, scale) + 2.0 * scale.pt(6.0)
    }

    /// Lays out Arrange's bar `width` wide at the top of the boxes' room, under the lyrics row:
    /// the hint at its left, *Shapes* and *Done* at its right.
    fn arrange_bar_layout(
        &self,
        text: &Text,
        overlay: &Overlay,
        width: f32,
    ) -> (FRect, crate::ui::Layer<ArrangeHit>) {
        arrange_bar(
            text,
            (overlay.scale, overlay.locale),
            (0.0, self.top()),
            width,
        )
    }

    /// Draws Arrange's bar as [`Screen::place_lanes`] laid it out; nothing while not arranging.
    fn draw_arrange_bar(&self, canvas: &mut WindowCanvas, text: &Text) -> Result<(), sdl3::Error> {
        match &*self.arrange_bar.borrow() {
            Some((_, layer)) => layer.draw(canvas, text, None),
            None => Ok(()),
        }
    }

    /// Draws Arrange over the lanes' `boxes`: each dimmed, with its lane's letter large and its
    /// name in its middle, and the box a lane dragged would land in lit, its edge strip or the
    /// whole of it.
    fn draw_arrange(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        overlay: &Overlay,
        arrange: Arrange,
        boxes: &[(Letter, u8, FRect)],
    ) -> Result<(), sdl3::Error> {
        let named: Vec<(Letter, &str, FRect)> = boxes
            .iter()
            .map(|&(letter, number, rect)| {
                let name = overlay
                    .lane_names
                    .get(usize::from(number))
                    .map_or("", String::as_str);
                (letter, name, rect)
            })
            .collect();
        draw_arrange_boxes(
            canvas,
            text,
            (overlay.scale, self.stage_color()),
            arrange,
            &named,
        )
    }

    /// The [rows of lanes](Shown::grid) `shown` is drawn on, each the lanes on it by their
    /// own numbers, [the every lane](Shown::every) as `None` prepended to the first row where it
    /// shows; `None` when they all fit one row, which is how a single row is drawn. A grid of one
    /// row is never wrapped: every lane drawn stands on it, as the lettered lanes do until they
    /// stand in a layout of their own.
    fn lane_rows(&self, shown: &Shown) -> Option<Vec<Vec<Option<u8>>>> {
        if shown.grid.rows().len() < 2 {
            return None;
        }
        let (_, numbers) = self.lanes_kept(shown);
        let mut sizes: Vec<usize> = shown
            .grid
            .rows()
            .iter()
            .map(|&row| usize::from(row))
            .collect();
        let last = sizes.last().copied().unwrap_or(1).max(1);
        let mut held: usize = sizes.iter().sum();
        while held < numbers.len() {
            sizes.push(last);
            held += last;
        }
        let mut rows = Vec::new();
        let mut left = numbers.as_slice();
        for size in sizes {
            let size = size.min(left.len());
            if size == 0 {
                break;
            }
            let (row, rest) = left.split_at(size);
            rows.push(row.iter().copied().map(Some).collect::<Vec<_>>());
            left = rest;
        }
        if rows.len() < 2 {
            return None;
        }
        Some(rows)
    }

    /// Where each of `rows` [rows of lanes](Shown::grid) lies in a stage `size`, under
    /// the lyrics row: [`Grid::fractions`] of `grid` of the height left, [`Screen::ROW_GAP`]
    /// apart. A row past the grid's, which only the every lane can carry onto one of its own,
    /// takes the last row's share, and the shares are made to fill the height again.
    fn row_rects(&self, grid: &Grid, rows: usize, (width, height): (f32, f32)) -> Vec<FRect> {
        let top = self.top();
        let gaps = Self::ROW_GAP * rows.saturating_sub(1) as f32;
        let room = (height - top - gaps).max(rows as f32);
        let mut shares = grid.fractions();
        shares.truncate(rows);
        let last = shares.last().copied().unwrap_or(1.0);
        shares.resize(rows, last);
        let sum: f32 = shares.iter().sum::<f32>().max(f32::EPSILON);
        let mut y = top;
        shares
            .iter()
            .map(|share| {
                let h = (room * share / sum).max(1.0);
                let rect = FRect::new(0.0, y, width, h);
                y += h + Self::ROW_GAP;
                rect
            })
            .collect()
    }

    /// The room between two [rows of lanes](Shown::grid) the last frame drew at `(x, y)`, in
    /// the stage's pixels, as the row above it from 0: dragging it up or down shares the height
    /// between the two rows anew. `slop` pixels either side of the room count as on it, since
    /// it is only [`Screen::ROW_GAP`] tall.
    #[must_use]
    pub fn row_divider_hit(&self, x: f32, y: f32, slop: f32) -> Option<usize> {
        let spots = self.row_spots.borrow();
        spots.windows(2).position(|pair| {
            let (above, below) = (pair[0], pair[1]);
            x >= above.x
                && x < above.x + above.w
                && y >= above.y + above.h - slop
                && y < below.y + slop
        })
    }

    /// How many [rows of lanes](Shown::grid) the last frame drew: 0 while the lanes stand on
    /// one row, so there is no room between rows to look for.
    #[must_use]
    pub fn rows_drawn(&self) -> usize {
        self.row_spots.borrow().len()
    }

    /// Where `y`, in the stage's pixels, lies down the two [rows of lanes](Shown::grid) either
    /// side of the room under row `divider`, as the last frame drew them, for
    /// [`Grid::with_divider`]: 0 at the top of the upper, 1 at the foot of the lower, the room
    /// itself taken out. `None` where there is no such room.
    #[must_use]
    pub fn row_divider_at(&self, divider: usize, y: f32) -> Option<f32> {
        let spots = self.row_spots.borrow();
        let (above, below) = (spots.get(divider)?, spots.get(divider + 1)?);
        let span = above.h + below.h;
        (span > 0.0).then(|| ((y - Self::ROW_GAP / 2.0 - above.y) / span).clamp(0.0, 1.0))
    }

    /// `shown` as [a row of lanes](Shown::grid) `row` shows it: `played` and `lane`
    /// from [`Screen::row_parts`], and [the every lane](Shown::every) only where the row holds
    /// it. The lyrics go to the row holding [the lane they have to
    /// themselves](Screen::lyrics_alone); without such a lane they are drawn once over the
    /// rows, so no row keeps them.
    fn row_shown<'a>(
        &self,
        shown: &Shown<'a>,
        row: &'a [Option<u8>],
        (played, lane): (&'a [bool], &'a [u8]),
    ) -> Shown<'a> {
        let lyrics = self
            .lyrics_alone(shown)
            .filter(|&own| row.contains(&Some(own as u8)))
            .and(shown.lyrics);
        Shown {
            played,
            lane,
            every: false,
            lyrics,
            // A row of equal boxes keeps the widest row's cells, so a short row's boxes are as
            // wide as a full row's.
            grid: if shown.grid.equal() {
                Grid::new(&[shown.grid.across().max(row.len() as u8)]).with_equal(true)
            } else {
                Grid::new(&[row.len() as u8])
            },
            of_row: Some(row),
            ..*shown
        }
    }

    /// The parts played, and each part's lane, as [a row of lanes](Shown::grid) `row`
    /// shows them: only the parts on its lanes are played, and every other part is moved to the
    /// row's first lane, so the lanes of the other rows hold nothing and are left out, while
    /// each lane of this row keeps its own number and color.
    fn row_parts(shown: &Shown, row: &[Option<u8>]) -> (Vec<bool>, Vec<u8>) {
        let place = Place::of(shown);
        let first = row.iter().find_map(|&lane| lane).unwrap_or(0);
        let here = |part: usize| row.contains(&Some(place.own(part) as u8));
        let parts = shown.lane.len().max(shown.played.len());
        let played = (0..parts)
            .map(|part| here(part) && shown.played.get(part).copied().unwrap_or(false))
            .collect();
        let lane = (0..parts)
            .map(|part| {
                if here(part) {
                    place.own(part) as u8
                } else {
                    first
                }
            })
            .collect();
        (played, lane)
    }

    /// Whether the lyrics are drawn on a lane of their own for `shown`, rather than in the row
    /// above the notes. Never while [All parts](Shown::every) is shown: All parts takes the whole
    /// stage on its own.
    #[must_use]
    pub fn lyrics_have_lane(&self, shown: &Shown) -> bool {
        self.lyrics_alone(shown).is_some()
    }

    /// Whether the last frame drew the lyrics on a lane of their own ([`Self::lyrics_have_lane`]),
    /// for laying out between frames what a frame drawn now would.
    #[must_use]
    pub fn lyrics_had_lane(&self) -> bool {
        self.lyrics_apart.get()
    }

    /// Whether [the grid](Shown::every_grid) is drawn for `shown`: it is on, and the song has
    /// more than one box, so the every lane alone would not show as much. With
    /// [`Shown::grid_drums`] the drums count as a box: a melody and drums are a grid of two.
    fn grid_shows(&self, shown: &Shown) -> bool {
        shown.every && shown.every_grid && self.grid_groups(shown).len() >= 2
    }

    /// How many boxes of melody [the grid](Shown::every_grid) would hold for the parts `only`,
    /// by part number: those of them with melodic notes. A family with two or more is worth
    /// [a grid of its own](Shown::grid_only).
    #[must_use]
    pub fn grid_parts_of(&self, only: &[bool]) -> usize {
        (0..only.len().min(self.part_keys.len()))
            .filter(|&part| only[part] && self.part_keys[part].is_some())
            .count()
    }

    /// The area [the grid](Shown::every_grid)'s boxes are laid out over, `width` wide in a stage
    /// `height` tall: under the lyrics row and over [the row of drum
    /// pads](Screen::grid_pads_row) where one shows.
    fn grid_area(&self, text: &Text, shown: &Shown, width: f32, height: f32) -> FRect {
        let top = self.top();
        let taken = match self.grid_pads_row(text, shown, (width, height)) {
            Some((_, row)) => row.h + Self::GRID_GAP,
            None => 0.0,
        };
        FRect::new(0.0, top, width.max(1.0), (height - top - taken).max(1.0))
    }

    /// How [the grid](Shown::every_grid) of `shown` is laid out in a stage `size`: its boxes'
    /// groups, how many stand across a row, how wide a box is drawn, and how wide the grid itself
    /// is. `None` when the grid is not shown: it is off, or the song has a single melodic part, which
    /// the every lane shows as well.
    ///
    /// A box is no wider than its own keys need: the keys of a box are capped against their
    /// height ([`Screen::max_white`]), so a box given more width than that would only pad its
    /// keyboard with dark on either side. The grid stands in the middle of the stage, as a lane's
    /// keyboard stands in the middle of its lane, rather than leaving all the rest on one side.
    /// That cap is what [`grid_across`] weighs the arrangements by, since it is the box the player
    /// sees; an arrangement that fills the room is worth boxes further off the shape.
    fn grid_layout(
        &self,
        text: &Text,
        shown: &Shown,
        (width, height): (f32, f32),
    ) -> Option<GridLayout> {
        if !self.grid_shows(shown) {
            return None;
        }
        let groups = self.grid_groups(shown);
        let area = self.grid_area(text, shown, width, height);
        // How wide the boxes of a row are drawn in a box `h` pixels tall: their keys are capped
        // against their own height, so a taller row is a wider box.
        let widest = |h: f32| {
            let most = Self::max_white(Self::grid_keys_h(h));
            groups
                .iter()
                .map(|(_, parts)| self.grid_box_width(parts, most))
                .fold(0.0, f32::max)
        };
        // The arrangement is chosen in the whole stage, on the box as it is drawn there, so
        // trimming the width never moves a box to another row: it only takes the dark off the
        // boxes' sides.
        let across = grid_across(
            groups.len(),
            area,
            (
                Self::GRID_GAP,
                Self::GRID_SHAPE,
                Self::grid_box_min_h(text),
                true,
            ),
            widest,
        );
        let rows = groups.len().div_ceil(across);
        let box_h = grid_box_size(across, rows, area, Self::GRID_GAP).1;
        let box_w = widest(box_h);
        let gaps = Self::GRID_GAP * (across - 1) as f32;
        let used = (box_w * across as f32 + gaps).min(width).max(1.0).ceil();
        let left = ((width - used) / 2.0).floor().max(0.0);
        Some(GridLayout {
            groups,
            across,
            box_w,
            width: used,
            left,
        })
    }

    /// How wide a box of [the grid](Shown::every_grid) holding `parts` is drawn, with a white key
    /// `most` pixels wide at the most: its keys over the whole song, and the frame around them.
    /// Auto-fit only ever narrows a box's keys, so the whole song's are the widest it gets.
    fn grid_box_width(&self, parts: &[bool], most: f32) -> f32 {
        let on: Vec<usize> = (0..parts.len()).filter(|&part| parts[part]).collect();
        let keys = self
            .keys_of(&on)
            .map_or(Self::EMPTY_LANE, |(lo, hi)| KeyRange::around(lo, hi));
        f32::from(keys.white_keys()) * most + 2.0 * ROW_LANE_FRAME_WIDTH
    }

    /// How wide [the grid](Shown::every_grid) of `shown` draws in a stage `size`, trimmed to what
    /// its boxes need.
    #[cfg(test)]
    fn grid_width(&self, text: &Text, shown: &Shown, size: (f32, f32)) -> f32 {
        self.grid_layout(text, shown, size)
            .map_or(size.0, |grid| grid.width)
    }

    /// The boxes of [the grid](Shown::every_grid) for `shown` in a stage `size`, under the lyrics
    /// row and over [the row of drum pads](Screen::grid_pads) where one shows, in [its
    /// width](Screen::grid_width) from [its left edge](GridLayout::left); `None` when the grid
    /// is not shown.
    fn grid_cells(
        &self,
        text: &Text,
        shown: &Shown,
        (width, height): (f32, f32),
    ) -> Option<Vec<GridCell>> {
        let grid = self.grid_layout(text, shown, (width, height))?;
        let mut area = self.grid_area(text, shown, grid.width, height);
        area.x += grid.left;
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

    /// The row of drum pads `width` pixels wide: a pad per drum, each lighting while its drum is
    /// being hit. `None` where the song has no drum note. Notes falling in tracks took a strip of
    /// the screen the whole height, and reading them is playing them; lit pads say which drums
    /// the song has and when they play, in a band as tall as a label, and leave the height to the
    /// parts the player reads.
    ///
    /// A pad per [`DrumTrack`], the six drums the sounds group into, however wide the row is: as
    /// a lane of drums and the drums' box of the grid show them unless asked for every sound.
    fn pads_strip(&self, width: f32) -> Option<DrumStrip> {
        if !self.has_drums {
            return None;
        }
        Some(DrumStrip {
            x: 0.0,
            track_w: width / DrumTrack::ALL.len() as f32,
            detailed: false,
        })
    }

    /// [The row of drum pads](Screen::pads_strip) across the foot of the whole screen, and where
    /// it is drawn in a stage `width` by `height` pixels, with `grid` saying whether [the
    /// grid](Screen::grid_shows) is drawn: the band is the screen's own, so everything else is
    /// laid out above it.
    ///
    /// It is there with [`Shown::drums_always`], and with [the every lane](Shown::every) where
    /// no grid shows, since the every lane stands for the whole song and the drums are part of
    /// it. Where only the grid asks for pads, they are [the grid's own row](Screen::grid_pads_row)
    /// across the foot of the grid instead, which leaves the lanes played their full height.
    /// `None` where the song has no drum note, and where the grid shows with [the drums in a box
    /// of their own](Shown::grid_drums): the box already shows the drums, even with
    /// [`Shown::drums_always`], so a band would show them twice; so does [a lane of
    /// drums](Screen::drum_lane_shows) where no grid shows, with pads of its own.
    fn pads_band(
        &self,
        text: &Text,
        shown: &Shown,
        (width, height): (f32, f32),
        grid: bool,
    ) -> Option<(DrumStrip, FRect)> {
        if !(shown.drums_always || shown.every && !grid)
            || grid && self.grid_drums_boxed(shown)
            || !grid && self.drum_lane_shows(shown)
        {
            return None;
        }
        let strip = self.pads_strip(width)?;
        let h = Self::pads_h(text).min(height);
        Some((strip, FRect::new(0.0, height - h, width, h)))
    }

    /// Whether the lanes of `shown`, [kept](Screen::lanes_kept) as the stage draws them, include
    /// [a lane of drums](LaneKind::Drums): its hits fall in tracks onto pads of its own.
    fn drum_lane_shows(&self, shown: &Shown) -> bool {
        let (lane, numbers) = self.lanes_kept(shown);
        let played = Self::kept_played(shown, &numbers);
        let kept = self.kept_shown(*shown, &played, &lane, &numbers);
        self.lane_kinds(&kept).contains(&LaneKind::Drums)
    }

    /// [The grid's own row of drum pads](Screen::pads_strip) and where it is drawn in a grid
    /// `width` by `height` pixels: across the foot of the grid, under the boxes and under the
    /// lyrics row, as tall as its labels and pictures need. `None` where [the screen's own
    /// band](Screen::pads_band) shows instead, which spans the lanes played as well, and where
    /// the drums [have a box of their own](Shown::grid_drums), with its own pads; nor where the
    /// grid shows [a family alone](Shown::grid_only), which leaves the drums out.
    fn grid_pads_row(
        &self,
        text: &Text,
        shown: &Shown,
        (width, height): (f32, f32),
    ) -> Option<(DrumStrip, FRect)> {
        if shown.drums_always || shown.grid_only.is_some() || self.grid_drums_boxed(shown) {
            return None;
        }
        let strip = self.pads_strip(width)?;
        let top = self.top();
        let area = (height - top).max(1.0);
        let h = Self::pads_h(text).min(area);
        Some((strip, FRect::new(0.0, top + area - h, width, h)))
    }

    /// [The grid's own row of drum pads](Screen::grid_pads_row) of `shown` where it is drawn in a
    /// stage `size`: as wide as [the grid](Screen::grid_width) and under its boxes, from [its left
    /// edge](GridLayout::left). `None` where the grid or the row does not show.
    fn grid_pads_placed(
        &self,
        text: &Text,
        shown: &Shown,
        size: (f32, f32),
    ) -> Option<(DrumStrip, FRect)> {
        let grid = self.grid_layout(text, shown, size)?;
        let (mut strip, mut row) = self.grid_pads_row(text, shown, (grid.width, size.1))?;
        strip.x += grid.left;
        row.x += grid.left;
        Some((strip, row))
    }

    /// How tall a row of drum pads is, in pixels: a line of its labels and
    /// [`Screen::PADS_ROOM`].
    fn pads_h(text: &Text) -> f32 {
        text.small().line_height() + Self::PADS_ROOM
    }

    /// The band of the player's own keyboard across the foot of a screen `width` by `height`
    /// pixels, under everything but [the row of drum pads](Screen::pads_band), which has already
    /// taken `taken` pixels of the foot: [`Screen::INPUT_BAND_SHARE`] of the height, held between
    /// [`Screen::INPUT_BAND_MIN`] and [`Screen::INPUT_BAND_MAX`].
    ///
    /// `None` where the player has no instrument connected ([`Shown::input_keys`]), and where the
    /// notes would be left under [`Screen::INPUT_BAND_KEEP`] pixels to fall in: the band is worth
    /// its room only while the screen still does what it is for.
    fn input_band(&self, shown: &Shown, (width, height): (f32, f32), taken: f32) -> Option<FRect> {
        shown.input_keys.filter(|range| range.first < range.last)?;
        let h = (height * Self::INPUT_BAND_SHARE).clamp(Self::INPUT_BAND_MIN, Self::INPUT_BAND_MAX);
        let foot = taken + h + Self::GRID_GAP;
        (height - foot >= Self::INPUT_BAND_KEEP)
            .then(|| FRect::new(0.0, height - taken - h, width, h))
    }

    /// Draws [the band of the player's own keyboard](Screen::input_band) across `row`: its whole
    /// range of keys, centered, with the keys held on the MIDI instrument lit in their pitch-class
    /// colors. When played-chord naming is on, reserves slots to the left and right of the keys
    /// for the left-hand and right-hand chord names.
    fn draw_input_band(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        range: KeyRange,
        (held, soft, chords): (u128, bool, Option<PlayedChords<'_>>),
        row: FRect,
    ) -> Result<(), sdl3::Error> {
        let slot_w = chords.map_or(0.0, |_| played::slot_width(text, row.w));
        let board_w = (row.w - 2.0 * slot_w).max(1.0);
        let board = Keyboard::centered(range, row.x + slot_w, board_w, Self::max_white(row.h));
        let lit = input_lit(range, held, soft);
        self.draw_keyboard(canvas, &board, row.y, row.h, &lit, 0)?;
        if let Some(chords) = chords
            && slot_w > 0.0
        {
            let (left_edge, right_edge) = board.edges();
            if let Some(name) = chords.left {
                let slot = FRect::new(left_edge - slot_w, row.y, slot_w, row.h);
                played::draw_in_slot(canvas, text, name, slot)?;
            }
            if let Some(name) = chords.right {
                let slot = FRect::new(right_edge, row.y, slot_w, row.h);
                played::draw_in_slot(canvas, text, name, slot)?;
            }
        }
        Ok(())
    }

    /// The drums lit at `now_us` for [a row of pads](Screen::pads_strip): every drum note of the
    /// song sounding now lights its pad, whatever part it is in and whether or not it is played,
    /// so the row says what the whole kit is doing. A hit stays lit for
    /// [`DrumTracks::FLASH_US`] however short it is, as it does in the tracks; a silenced part's
    /// hits and a muted track's light nothing.
    fn pads_lit(&self, shown: &Shown, strip: DrumStrip, now_us: u64) -> Lit {
        let mut lit = Lit::default();
        let from = now_us.saturating_sub(DrumTracks::FLASH_US);
        for (i, note) in shown.song.notes_between(from, now_us + 1) {
            if !note.drums {
                continue;
            }
            let part = usize::from(shown.parts.note_part.get(i).copied().unwrap_or(NO_PART));
            let track = DrumTrack::of_key(note.key);
            if shown.muted_tracks[track as usize]
                || shown.solo_tracks.contains(&true) && !shown.solo_tracks[track as usize]
                || silent((part < self.views.len()).then_some(part), *shown)
            {
                continue;
            }
            if note.start_us <= now_us
                && now_us < note.end_us.max(note.start_us + DrumTracks::FLASH_US)
            {
                let slot = strip.slot_of_key(note.key);
                lit.tracks[slot] = Some(crate::color::soften(
                    strip.slot_color(slot),
                    shown.soft_colors,
                ));
            }
        }
        lit
    }

    /// The boxes of [the grid](Shown::every_grid): a box per part with melodic notes in the song,
    /// by kind of instrument in [`Screen::GRID_ORDER`], and within a kind by part number, so a
    /// family's parts stand together in the Parts panel's order. With [`Shown::grid_drums`], the
    /// parts with drum notes and no melodic note share the one box of [`PartKind::Drums`], last,
    /// whatever kind they are named: their box is a lane of drums, as no melody falls in it.
    /// Without, they take no box, and the drums are [the grid's row of pads](Screen::grid_pads_row).
    /// Only the parts of [`Shown::grid_only`] have a box, where it is set.
    fn grid_groups(&self, shown: &Shown) -> Vec<(PartKind, Vec<bool>)> {
        let parts = self.views.len().min(self.part_kinds.len());
        let notes = |part: usize| self.part_keys.get(part).is_some_and(Option::is_some);
        let kept = |part: usize| {
            shown
                .grid_only
                .is_none_or(|only| only.get(part).copied().unwrap_or(false))
        };
        let drums = |part: usize| {
            shown.grid_drums
                && self.drum_parts.get(part).copied().unwrap_or(false)
                && !notes(part)
                && kept(part)
        };
        let alone = |part: usize| -> Vec<bool> { (0..parts).map(|p| p == part).collect() };
        let mut groups = Vec::new();
        for &kind in &Self::GRID_ORDER {
            if kind == PartKind::Drums {
                let on: Vec<bool> = (0..parts).map(drums).collect();
                if on.contains(&true) {
                    groups.push((kind, on));
                }
                continue;
            }
            groups.extend(
                (0..parts)
                    .filter(|&part| self.part_kinds[part] == kind && notes(part) && kept(part))
                    .map(|part| (kind, alone(part))),
            );
        }
        groups
    }

    /// Whether [the grid](Shown::every_grid) of `shown` holds a box of drums: see
    /// [`Shown::grid_drums`].
    fn grid_drums_boxed(&self, shown: &Shown) -> bool {
        shown.grid_drums
            && self
                .grid_groups(shown)
                .iter()
                .any(|(kind, _)| *kind == PartKind::Drums)
    }

    /// `shown` as a box of [the grid](Shown::every_grid) shows it: its parts played on a single
    /// lane, `zeros` each part's lane, colored by part whatever [`Shown::scheme`] says, without
    /// the lyrics (drawn once over the boxes), the chord held or the guides of the other parts'
    /// drums.
    fn cell_shown<'a>(shown: &Shown<'a>, cell: &'a GridCell, zeros: &'a [u8]) -> Shown<'a> {
        Shown {
            scheme: Scheme::Part,
            played: &cell.parts,
            lane: zeros,
            lanes: 1,
            lane_types: &[],
            lane_bass: &[],
            lane_instruments: &[],
            lane_clefs: &[],
            lane_capos: &[],
            lane_drums: &[],
            lane_simplify: &[],
            lane_own: &[],
            // The box is a lane of its own: none of the player's lanes, hidden or lettered, is it.
            lane_hidden: &[],
            lanes_on: None,
            every: false,
            every_grid: false,
            grid_only: None,
            grid_speed: false,
            grid_drums: false,
            grid: Grid::default(),
            lyrics: None,
            played_chords: None,
            drums_always: false,
            ..*shown
        }
    }

    /// What the label of a box of [the grid](Shown::every_grid) `width` pixels wide starts with:
    /// the name of its one part, [over the notes](Chip::Over) and cut short to leave its picture
    /// room after it, or the drums' box's kind on a chip, as it holds every part of drums.
    fn grid_chip(
        cell: &GridCell,
        overlay: &Overlay,
        small: &Text,
        (width, side): (f32, f32),
    ) -> Chip {
        let mut parts = (0..cell.parts.len()).filter(|&p| cell.parts[p]);
        match (cell.kind, parts.next(), parts.next()) {
            (PartKind::Drums, ..) | (_, None, _) | (_, Some(_), Some(_)) => {
                Chip::Words(overlay.words().msg(grid_name_id(cell.kind)).to_string())
            }
            (_, Some(part), None) => {
                let name = overlay
                    .parts
                    .get(part)
                    .map_or("", |line| line.name.as_str());
                // As `draw_lane_number` lays a label out: a margin either side, the chip's own
                // padding, and the band of one picture with its padding.
                let room = width - 2.0 * ROW_LANE_FRAME_WIDTH - 6.0 * LABEL_PAD - side - 1.0;
                Chip::Over(fit_name(small, name, room))
            }
        }
    }

    /// Draws [the grid](Shown::every_grid) of `shown` into the left `grid_w` of `stage`: the lyrics
    /// row across the whole top, and under it each of `cells` as a stage of its own, one lane
    /// with its own keys and [its part's name](Screen::grid_chip) over it. Where each box drew its
    /// notes is kept in the stage's pixels.
    fn draw_grid(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        shown: Option<Shown>,
        now_us: u64,
        overlay: &Overlay,
        (cells, stage): (&[GridCell], FRect),
    ) -> Result<(), sdl3::Error> {
        canvas.set_viewport(Some(stage_rect(stage)));
        canvas.set_draw_color(rgb(self.gap_color()));
        canvas.fill_rect(FRect::new(0.0, 0.0, stage.w, stage.h))?;
        let Some(shown) = shown else {
            return Ok(());
        };
        if let (Some(view), Some(row)) = (shown.lyrics, self.lyrics_row(stage.w)) {
            canvas.set_draw_color(rgb(self.stage_color()));
            canvas.fill_rect(row)?;
            draw_lyrics(canvas, view, shown.song, now_us, row)?;
        }
        // Where the drums have no box of their own, a row of pads across the foot of the grid
        // lights as they are hit, so they take a band rather than a strip the whole height of it.
        // With the screen's own band, drawn across the width under everything, or a box of drums
        // with pads of its own, the grid keeps no row of its own: the drums are shown once.
        if let Some((strip, row)) = self.grid_pads_placed(text, &shown, (stage.w, stage.h)) {
            self.draw_band(canvas, text, overlay, (&shown, strip, row), now_us)?;
        }
        let zeros = vec![0u8; shown.lane.len().max(self.views.len())];
        let side = Self::note_side(text);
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
                .map(|(i, part)| {
                    let corner = on_lane(part, shown.lanes, shown.lanes_on.is_some());
                    let sound = Sound::of(part, &overlay.parts);
                    (i, part.kind, part.icon_color, sound, corner)
                })
                .collect();
            let label = LaneLabel {
                chip: Self::grid_chip(cell, overlay, text.small(), (rect.w, side)),
                name: "",
                typing: false,
                color: Self::EVERY_COLOR,
                icons: &icons,
                side,
                wait: None,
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
                draw_inner_frame(canvas, falling, CURSOR_FRAME_COLOR, LANE_FRAME)?;
            }
        }
        Ok(())
    }

    /// Draws what lies over everything in `stage`, after the frame: the list to pick from, the
    /// keys sheet and the color guide.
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
        if let (Ok(()), Some(guide)) = (&drawn, &overlay.color_guide) {
            drawn = GuideLayout::new(text, self.help_area(size)).draw(canvas, text, guide);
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
    /// `inside` saying whether it is the whole stage, a box of the grid labeled with its part, or
    /// [a row of lanes](Shown::grid); neither of the last two keeps a lyrics row.
    fn draw_stage(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        shown: Option<Shown>,
        now_us: u64,
        overlay: &Overlay,
        ((width, height), inside): ((f32, f32), Inside),
    ) -> Result<(), sdl3::Error> {
        // A box of the grid, and a row of lanes, has no lyrics row of its own: it is drawn once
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
        // Only the lanes with a part on them are drawn, numbered from 0 in their order; `numbers`
        // keeps each one's own number, from 0, for its label and color.
        let lanes_set = shown.map_or(1, |s| s.lanes);
        let kept = shown.map(|s| {
            let (lane, numbers) = self.lanes_kept(&s);
            let played = Self::kept_played(&s, &numbers);
            (played, lane, numbers)
        });
        let shown = shown
            .zip(kept.as_ref())
            .map(|(s, (played, lane, numbers))| self.kept_shown(s, played, lane, numbers));
        let numbers: Vec<u8> = kept.as_ref().map_or_else(|| vec![0], |(_, _, n)| n.clone());
        let keys_h = self.keys_height(height);
        let hit_y = height - keys_h;
        let line_y = self.line_y(shown.is_some_and(|s| s.hit_line), inside, (top, hit_y));

        canvas.set_draw_color(rgb(self.stage_color()));
        canvas.fill_rect(FRect::new(0.0, 0.0, width, height))?;

        // The notes and keys take the width left of the parts list.
        let room = width;
        let stage = match shown {
            Some(s) => self.stage(s, (room, height), now_us),
            None => Stage::bare(self.range, room, keys_h),
        };
        let Stage {
            kinds, boards, fit, ..
        } = &stage;
        // The lanes whose keys are drawn; a lane of drums has tracks instead.
        let drawn: Vec<&Keyboard> = boards
            .iter()
            .zip(kinds)
            .filter(|(_, kind)| kind.keyed())
            .map(|(board, _)| board)
            .collect();
        // Which lanes have no part falling on them, drawn dimmed: a lane of drums has its own.
        let empty: Vec<bool> = match shown {
            Some(s) if boards.len() > 1 => self
                .lane_parts(s.played, Place::of(&s))
                .iter()
                .zip(kinds)
                .map(|(parts, kind)| *kind == LaneKind::Keys && parts.is_empty())
                .collect(),
            _ => vec![false; boards.len()],
        };
        // The keys wait mode waits for, on the wait lane's keys: drawn where its own number stands
        // among the lanes drawn, after the every lane when it shows.
        // With both hands, each wait lane's on its own keys.
        let every_drawn = usize::from(shown.is_some_and(|s| s.every));
        let waits: Vec<(Awaited, usize)> = shown
            .map(|s| s.awaited)
            .unwrap_or_default()
            .split()
            .into_iter()
            .flatten()
            .filter_map(|awaited| {
                let own = awaited.lane?;
                let at = numbers.iter().position(|&n| n == own)? + every_drawn;
                Some((awaited, at))
            })
            .collect();
        // Each wait lane's own keys, where the keys awaited are marked: a lane of drums lights its
        // pads instead.
        let wait_keys: Vec<(&Awaited, usize, &Keyboard)> = waits
            .iter()
            .filter(|&&(_, at)| kinds.get(at) == Some(&LaneKind::Keys))
            .filter_map(|(awaited, at)| Some((awaited, *at, boards.get(*at)?)))
            .collect();
        // The area showing every part, whatever is played, is washed a shade lighter than the
        // stage, so it reads as its own area and not as one more lane: the every lane, and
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
        let muted_tracks = shown.map_or([false; DrumTrack::ALL.len()], |s| s.muted_tracks);
        let solo_tracks = shown.map_or([false; DrumTrack::ALL.len()], |s| s.solo_tracks);
        let soft_colors = shown.is_some_and(|s| s.soft_colors);
        // What the foot of each non-keyed chord lane shows, in place of its keys (a fretted
        // instrument's neck or a stationary chord staff).
        let mut feet: Vec<Option<ChordFoot>> = Vec::new();

        if let Some(shown) = shown {
            // The tracks of every lane of drums; a box of the grid keeps the wash it was given.
            let fill = !matches!(inside, Inside::Box(_));
            for (strip, _) in stage.strips() {
                draw_track_guides(canvas, strip, (top, hit_y), fill)?;
            }
            for pair in boards.windows(2) {
                draw_lane_gap(canvas, &pair[0], &pair[1], top, height)?;
            }
            // A rule in the gap divides the every lane from the player's own: its frame and its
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
                drums: None,
                muted_tracks,
                names: shown.note_names,
                repeated_names: shown.repeated_names,
                chord_labels: &[],
                corner_clear: 0.0,
            };
            // A lane's drums fall in its own tracks when it is a lane of drums; on a lane of
            // keys they fall nowhere, and are [a row of pads](Screen::pads_strip) instead. A
            // lane with a "⋯" button keeps its top right clear for it.
            let more = more_button_room(text);
            let plain: Vec<Frame> = boards
                .iter()
                .enumerate()
                .map(|(lane, keyboard)| Frame {
                    keyboard,
                    drums: stage.drums(lane),
                    corner_clear: if cell.is_none() && shows_more(&shown, lane) {
                        more
                    } else {
                        0.0
                    },
                    ..frame
                })
                .collect();
            // The chords each lane of keys shows, and where their names will go. The names are
            // drawn over the notes, so the notes have to know: one under a name keeps its box and
            // loses its letter.
            let until = now_us + self.lookahead();
            let mut marks = self.roll_chord_marks(shown, plain.len(), (now_us, until));
            for (marks, kind) in marks.iter_mut().zip(kinds) {
                match kind {
                    LaneKind::Keys => {}
                    // A lane of chords names each chord on its card.
                    _ => marks.clear(),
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
                    if kind.keyed() {
                        roll_chords::draw_beats(canvas, frame, &shown.song.tempo_map)?;
                    }
                }
                // The drum tracks too, so a hit reads against the beat.
                for (strip, _) in stage.strips() {
                    let span = (strip.x, strip.x + strip.width());
                    roll_chords::draw_beats_across(canvas, &frame, &shown.song.tempo_map, span)?;
                }
            }
            // The chords' lines under the notes, their names over them.
            draw_roll_chords(canvas, (text, Layer::Lines), &frames, &marks, shown)?;
            // Each key still awaited glows up from the keys behind the notes, so the notes it
            // waits for stand out from the others crossing the line; a wrong key held, red.
            for &(awaited, _, board) in &wait_keys {
                awaited.draw_glow(canvas, board, (top, hit_y), held)?;
            }
            self.draw_notes(canvas, &frames, shown, kinds, &mut lits)?;
            feet = self.draw_chord_lanes(canvas, text, &frames, shown, kinds, &mut lits)?;
            draw_roll_chords(canvas, (text, Layer::Names), &frames, &marks, shown)?;
            if let Some(fit) = fit {
                for ((frame, change), kind) in frames.iter().zip(&fit.coming).zip(kinds) {
                    if let (Some(change), LaneKind::Keys) = (change, kind) {
                        draw_fit_change(canvas, frame, *change)?;
                    }
                }
            }
            draw_loop_marks(canvas, &frame, shown.loop_marks, room)?;
            if let (Some(view), Some(row)) = (shown.lyrics, self.lyrics_row(width)) {
                draw_lyrics(canvas, view, shown.song, now_us, row)?;
            }
        }

        // Both lines are drawn over the keys and the drum tracks alone, not across the room left
        // of them, between two lanes or right of the last: a line in the dark would belong to
        // no lane.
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
            canvas.set_draw_color(HIT_LINE_COLOR);
            for &(left, right) in &over_keys {
                for (x, w) in hit_line_dashes(left, right) {
                    canvas.fill_rect(FRect::new(x, line_y - 1.0, w, 2.0))?;
                }
            }
            canvas.set_blend_mode(BlendMode::None);
        }
        // The line notes reach.
        canvas.set_draw_color(Color::RGB(200, 200, 210));
        for &(left, right) in &over_keys {
            canvas.fill_rect(FRect::new(left, hit_y - 2.0, right - left, 2.0))?;
        }

        // The keys wait mode waits for, lit on each wait lane's keys.
        for (awaited, at) in &waits {
            if let (Some(board), Some(lit)) = (boards.get(*at), lits.get_mut(*at)) {
                awaited.light_keys(board, lit);
            }
        }
        for (lane, ((board, lit), kind)) in boards.iter().zip(&lits).zip(kinds).enumerate() {
            match feet.get(lane).and_then(Option::as_ref) {
                Some(ChordFoot::Neck(neck)) => {
                    let words = crate::words::messages(overlay.locale);
                    draw_neck(canvas, (text, words), board, (hit_y, keys_h), neck)?;
                }
                Some(ChordFoot::Staff(staff)) => {
                    draw_staff_foot(canvas, text, board, (hit_y, keys_h), staff)?;
                }
                Some(ChordFoot::Names(names)) => {
                    let words = crate::words::messages(overlay.locale);
                    let room = (hit_y, keys_h);
                    names_lane::draw_foot(canvas, (text, words), board.edges(), room, names)?;
                }
                None if kind.keyed() => {
                    self.draw_keyboard(canvas, board, hit_y, keys_h, lit, held)?;
                }
                None => {}
            }
        }
        // Each key awaited carries a mark of its own over its fill, which alone could be taken
        // for a note's color.
        for &(awaited, at, board) in &wait_keys {
            if let Some(lit) = lits.get(at) {
                awaited.draw_marks(canvas, board, (hit_y, keys_h), lit)?;
            }
        }
        // A lane the lyrics have to themselves: their two rows, from its top to the foot of the
        // stage, where its keys would be.
        if let Some(s) = shown
            && let Some(view) = s.lyrics
        {
            for (board, kind) in boards.iter().zip(kinds) {
                if *kind == LaneKind::Lyrics {
                    let (left, right) = board.edges();
                    let rect = FRect::new(left, top, right - left, height - top);
                    if let Some(page) = view.sheet {
                        // Under the lane's label, at its top left.
                        let label = text.small().line_height() * 1.8;
                        let rect = FRect::new(left, top + label, rect.w, (rect.h - label).max(1.0));
                        let chords = self.sheet_chords(&s, page.look);
                        let head = sheet::head(crate::words::messages(overlay.locale), &chords);
                        let mut state = self.sheet.borrow_mut();
                        let song = (s.song, &*chords, head.as_str());
                        let fonts = (page.font, page.size, text.small());
                        sheet::draw(canvas, fonts, song, now_us, rect, &mut state)?;
                        continue;
                    }
                    let held = self.lyrics_held(s.song, &view);
                    let view = LyricsView {
                        chords: held.as_ref().map(|held| held.as_slice()).or(view.chords),
                        ..view
                    };
                    lyrics::draw_lyrics_lane(canvas, view, s.song, now_us, rect)?;
                    if held.is_some() {
                        // What the names over the words are played with, at the lane's foot.
                        let small = text.small();
                        let at = capo_at(crate::words::messages(overlay.locale), view.capo);
                        let x = left + (right - left - small.width(&at)) / 2.0;
                        let y = height - small.line_height() - 6.0;
                        small.draw(canvas, &at, x, y, CAPO_INK)?;
                    }
                }
            }
        }
        // A staff lane: its staff from its top to the foot of the stage, where its keys would be.
        if let Some(s) = shown {
            self.draw_staff_lanes(
                canvas,
                text,
                s,
                (boards, kinds),
                (now_us, top, height, line_y),
            )?;
        }
        // What the player is holding, over the left and right ends of the keys: once, whatever
        // the lanes, since one pair of hands plays one instrument.
        if let Some(chords) = shown.and_then(|s| s.played_chords) {
            let left_plate = if let (Some(name), Some(board)) = (chords.left, drawn.first()) {
                played::draw(canvas, text, name, board.edges(), hit_y)?
            } else {
                None
            };
            if let (Some(name), Some(board)) = (chords.right, drawn.last()) {
                let (mut left, right) = board.edges();
                if drawn.len() == 1
                    && let Some(plate) = left_plate
                {
                    left = left.max(plate.x + plate.w + 3.0);
                }
                played::draw_right(canvas, text, name, (left, right), hit_y)?;
            }
        }
        // A box of the grid is labeled with its part, and is not named by a click.
        if let Some(label) = cell {
            if let Some(board) = boards.first() {
                let (_, icons, _, _) = draw_lane_number(
                    canvas,
                    text,
                    board.edges(),
                    label,
                    (false, false),
                    (top, height),
                )?;
                self.icon_spots.borrow_mut().extend(icons);
            }
        } else {
            self.draw_lane_labels(
                canvas,
                text,
                shown,
                overlay,
                (boards, kinds, &empty, &numbers, lanes_set),
                (top, height, hit_y),
            )?;
        }
        // On a row of lanes, and in a box of the grid, each lane is framed around everything
        // it holds, its keys included: the rows and the boxes break the one line of keys that told
        // the lanes apart across the whole screen, and a lane of one row meets a different one
        // on the row under it. A lane of drums is framed inside its edges, after its pads, as its
        // tracks take its whole width: outside them, the frame would fall off a box's edge.
        // A lane standing in a box of the layout that holds what the parts list's cursor is on
        // has that frame in the cursor's color, as a box of the grid does.
        let framed = matches!(inside, Inside::Row | Inside::Box(_));
        let frame = if self.box_cursor.get() {
            (CURSOR_FRAME_COLOR, LANE_FRAME)
        } else {
            (ROW_LANE_FRAME, ROW_LANE_FRAME_WIDTH)
        };
        if framed && !self.box_cursor.get() {
            for (board, _) in boards
                .iter()
                .zip(kinds)
                .filter(|(_, kind)| **kind != LaneKind::Drums)
            {
                draw_lane_frame(canvas, board, (top, height - 1.0), frame)?;
            }
        }
        // A lane whose keys the window squeezes too narrow to read says so, rather than a lane
        // being refused: the player widens the window or takes a lane away. The all-parts side
        // (both its lane and the boxes of its grid) skips the warning.
        for board in too_narrow_boards(boards, kinds, inside, shown.is_some_and(|s| s.every)) {
            draw_lane_notice(canvas, text, overlay.words(), board, top, &TOO_NARROW)?;
        }
        // A lane of chords with none to show says so, rather than standing empty: its parts may
        // play one note at a time, or the song may have no chart.
        if let Some(s) = shown {
            for (lane, (board, kind)) in boards.iter().zip(kinds).enumerate() {
                if *kind == LaneKind::Chords && self.lane_voicing(s, lane).is_none() {
                    draw_lane_notice(canvas, text, overlay.words(), board, top, &NO_CHORDS)?;
                }
            }
        }
        // Each set of tracks lights its pads from the hits of the lanes whose drums fall in it.
        for (strip, lanes) in stage.strips() {
            let mut lit = Lit::default();
            for &lane in &lanes {
                for (track, hit) in lit.tracks.iter_mut().zip(lits[lane].tracks) {
                    *track = track.or(hit);
                }
            }
            if let Some((awaited, _)) = waits.iter().find(|(_, at)| lanes.contains(at)) {
                awaited.light_pads(strip, &mut lit);
            }
            let pads = Pads {
                lit: &lit,
                held: held_drums,
                muted: muted_tracks,
                solo: solo_tracks,
                soft: soft_colors,
            };
            if matches!(inside, Inside::Box(_)) {
                // A box's pads are as short as its keys: drawn as the grid's row of pads is, a
                // drum's name where it reads and its picture where it does not.
                let row = FRect::new(strip.x, hit_y, strip.width(), keys_h);
                draw_pads_band(canvas, text, overlay.words(), strip, row, pads)?;
            } else {
                draw_pads(canvas, text, overlay.words(), strip, hit_y, keys_h, pads)?;
            }
        }
        if framed {
            // The cursor's lane is framed inside the box, every side in sight, where its keys
            // stretch to the box's edges and a frame outside them would fall off it.
            let cursor = self.box_cursor.get();
            for (board, _) in boards
                .iter()
                .zip(kinds)
                .filter(|(_, kind)| cursor || **kind == LaneKind::Drums)
            {
                let (left, right) = board.edges();
                let (left, right) = (left.max(0.0), right.min(width));
                let lane = FRect::new(left, top, right - left, height - top);
                draw_inner_frame(canvas, lane, frame.0, frame.1)?;
            }
        }
        Ok(())
    }

    /// Draws each lane's label over `boards` (of `kinds`, those `empty` shaded), the every
    /// lane's first when it shows, then the parts' own lanes, `numbers` each one's own number
    /// out of `lanes_set`; and frames the lane of the part under the parts list's cursor.
    /// Keeps where each own lane's label is, for a click to name it.
    fn draw_lane_labels(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        shown: Option<Shown>,
        overlay: &Overlay,
        (boards, kinds, empty, numbers, lanes_set): (&[Keyboard], &[LaneKind], &[bool], &[u8], u8),
        (top, height, hit_y): (f32, f32, f32),
    ) -> Result<(), sdl3::Error> {
        // Every lane is labeled, even alone: its number and its parts' pictures say what it
        // holds, and its label is where a click names it.
        let every = shown.is_some_and(|s| s.every);
        // The lanes there are, by letter, when they are lettered.
        let lettered = shown.and_then(|s| s.lanes_on);
        // Kept, not cleared: a row of lanes adds to the rows drawn before it. Every frame
        // clears them in `Screen::draw`.
        let mut labels = self.lane_labels.borrow_mut();
        let icons = self.lane_icons(&overlay.parts, usize::from(lanes_set));
        let every_icons = self.every_icons(&overlay.parts, lanes_set, lettered.is_some());
        let every_name = overlay.words().msg("screen-every-lane");
        let side = Self::note_side(text);
        // A lane the lyrics have to themselves shows their picture, which picks no part; so does a
        // standalone Chart chord lane with no parts on it.
        let lyrics_icon = [(
            LYRICS_ICON,
            PartKind::Lyrics,
            LYRICS_INK,
            Sound::Heard,
            None,
        )];
        let chart_icon = [(
            LYRICS_ICON,
            PartKind::Chords,
            LYRICS_INK,
            Sound::Heard,
            None,
        )];
        // The every lane first, numbered 0 and never named; then the parts' own lanes.
        let numbers = every
            .then_some(None)
            .into_iter()
            .chain(numbers.iter().map(|&n| Some(n)));
        let drawn = boards.iter().zip(empty).zip(numbers).zip(kinds).enumerate();
        for (lane, (((board, empty), number), kind)) in drawn {
            // The every lane beside the others is framed in its own color down to the line its
            // notes reach, so it is told from them at a glance: the keys stay unframed.
            if number.is_none() && boards.len() > 1 {
                let frame = (rgb(Self::EVERY_COLOR), EVERY_FRAME);
                draw_lane_frame(canvas, board, (top, hit_y - 2.0), frame)?;
            }
            // A lettered lane that is not there, the one lane left standing while there is none,
            // is no lane to label or name.
            if let (Some(on), Some(number)) = (lettered, number)
                && !on.get(usize::from(number)).copied().unwrap_or(false)
            {
                continue;
            }
            let label = match number {
                None => LaneLabel {
                    chip: Chip::Words("0".to_owned()),
                    name: &every_name,
                    typing: false,
                    color: Self::EVERY_COLOR,
                    icons: &every_icons,
                    side,
                    wait: None,
                },
                Some(number) => {
                    let part_icons = icons
                        .get(usize::from(number))
                        .map_or(&[][..], Vec::as_slice);
                    LaneLabel {
                        chip: Chip::of_lane(number, lettered.is_some()),
                        name: overlay
                            .lane_names
                            .get(usize::from(number))
                            .map_or("", String::as_str),
                        typing: overlay.lane_naming == Some(number),
                        color: Self::lane_color(number, Self::MAX_LANES),
                        icons: if *kind == LaneKind::Lyrics {
                            &lyrics_icon
                        } else if *kind == LaneKind::Chords && part_icons.is_empty() {
                            &chart_icon
                        } else {
                            part_icons
                        },
                        side,
                        wait: lettered
                            .and(overlay.lane_wait.get(usize::from(number)).copied())
                            .flatten(),
                    }
                }
            };
            // Where the lane's notes fall, down to the line they reach: a click anywhere in it
            // picks the next of its parts, as a click in a box of the grid does.
            if *kind != LaneKind::Lyrics {
                let (left, right) = board.edges();
                let parts = label.icons.iter().map(|&(part, ..)| part).collect();
                self.lane_spots.borrow_mut().push((
                    FRect::new(left, top, right - left, (hit_y - 2.0 - top).max(0.0)),
                    parts,
                ));
            }
            let more = shown.is_some_and(|s| shows_more(&s, lane));
            let (spot, icons, button, wait) = draw_lane_number(
                canvas,
                text,
                board.edges(),
                &label,
                (*empty, more),
                (top, height),
            )?;
            self.icon_spots
                .borrow_mut()
                .extend(icons.into_iter().filter(|&(_, part)| part != LYRICS_ICON));
            if let Some(number) = number {
                labels.push((spot, number));
                if let Some(button) = button {
                    self.lane_more.borrow_mut().push((button, number));
                }
                if let Some(wait) = wait {
                    self.lane_wait.borrow_mut().push((wait, number));
                }
                let (left, right) = board.edges();
                self.lane_areas.borrow_mut().push((
                    FRect::new(left, top, right - left, (height - top).max(0.0)),
                    number,
                ));
            }
        }
        drop(labels);
        // The lane of the part under the parts list's cursor, framed where its notes fall, down
        // to the line they reach: the keys stay unframed. With the cursor on the Lyrics or Chords
        // line, that lane is framed instead.
        let cursor_lane = shown.and_then(|s| {
            let lane = if overlay.lyrics_cursor {
                self.lyrics_alone(&s)?
            } else if let Some(chart_lane) = overlay.chart_cursor {
                s.lane_own.iter().position(|&n| n == chart_lane)?
            } else {
                self.cursor_lane(
                    overlay.parts_cursor,
                    s.played,
                    s.lane,
                    &kinds[usize::from(every)..],
                )?
            };
            Some(lane + usize::from(every))
        });
        if let Some(board) = cursor_lane.and_then(|r| boards.get(r)) {
            let frame = (CURSOR_FRAME_COLOR, LANE_FRAME);
            draw_lane_frame(canvas, board, (top, hit_y - 2.0), frame)?;
        }
        Ok(())
    }

    /// The drum track whose pad is at `(x, y)` in a frame `size` at `now_us`, when `shown` draws a
    /// pad there: [the screen's row of pads](Screen::pads_band), [the grid's own
    /// row](Screen::grid_pads_row), or a lane of drums.
    pub fn pad_hit(
        &self,
        text: &Text,
        size: (f32, f32),
        shown: Shown,
        now_us: u64,
        (x, y): (f32, f32),
    ) -> Option<DrumTrack> {
        let grid = self.grid_shows(&shown);
        let size = match self.pads_band(text, &shown, size, grid) {
            Some((strip, row)) => {
                if y >= row.y && y < row.y + row.h {
                    let slot = (x / strip.track_w) as usize;
                    return (slot < strip.slots()).then(|| strip.slot_track(slot));
                }
                (size.0, (row.y - Self::GRID_GAP).max(1.0))
            }
            None => size,
        };
        self.pad_hit_in(text, size, shown, now_us, (x, y))
    }

    /// [The pad hit](Screen::pad_hit) under the screen's own row of pads: in the grid and its
    /// boxes, in the rows of lanes, or on the stage itself.
    fn pad_hit_in(
        &self,
        text: &Text,
        size: (f32, f32),
        shown: Shown,
        now_us: u64,
        (x, y): (f32, f32),
    ) -> Option<DrumTrack> {
        if let Some(cells) = self.grid_cells(text, &shown, size) {
            // The drums are a row of pads across the foot of the grid.
            if let Some((strip, row)) = self.grid_pads_placed(text, &shown, size)
                && y >= row.y
                && y < row.y + row.h
                && x >= row.x
                && x < row.x + row.w
            {
                let slot = ((x - strip.x) / strip.track_w) as usize;
                return (slot < strip.slots()).then(|| strip.slot_track(slot));
            }
            let cell = cells.iter().find(|c| {
                x >= c.rect.x && x < c.rect.x + c.rect.w && y >= c.rect.y && y < c.rect.y + c.rect.h
            })?;
            let zeros = vec![0u8; shown.lane.len().max(self.views.len())];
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
            let hit = self.pad_hit_in(text, cell_size, cell_shown, now_us, at);
            self.box_lookahead_us.set(None);
            self.keys_h_set.set(None);
            return hit;
        }
        // The boxes of the layout: the pad is in the box the point falls on, in its own pixels.
        if let Some(boxes) = self.lane_boxes(&shown, size) {
            let &(_, number, rect) = boxes.iter().find(|(_, _, r)| crate::ui::inside(*r, x, y))?;
            let row = [Some(number)];
            let (played, lane) = Self::row_parts(&shown, &row);
            let box_shown = self.box_shown(&shown, &row, (&played, &lane));
            self.box_lookahead_us
                .set(self.box_lookahead(&shown, size, rect, self.keys_h(rect.h)));
            self.box_stretch.set(true);
            let at = (x - rect.x, y - rect.y);
            let hit = self.pad_hit_in(text, (rect.w, rect.h), box_shown, now_us, at);
            self.box_stretch.set(false);
            self.box_lookahead_us.set(None);
            return hit;
        }
        // Rows of lanes: the pad is in the row the point falls on, in that row's own pixels.
        if let Some(rows) = self.lane_rows(&shown) {
            let rects = self.row_rects(&shown.grid, rows.len(), size);
            let (row, rect) = rows
                .iter()
                .zip(&rects)
                .find(|(_, rect)| y >= rect.y && y < rect.y + rect.h)?;
            let (played, lane) = Self::row_parts(&shown, row);
            let row_shown = self.row_shown(&shown, row, (&played, &lane));
            self.box_lookahead_us
                .set(self.box_lookahead(&shown, size, *rect, self.keys_h(rect.h)));
            let hit = self.pad_hit_in(text, (rect.w, rect.h), row_shown, now_us, (x, y - rect.y));
            self.box_lookahead_us.set(None);
            return hit;
        }
        let hit_y = size.1 - self.keys_h(size.1);
        if y < hit_y || y >= size.1 {
            return None;
        }
        let (lane, numbers) = self.lanes_kept(&shown);
        let played = Self::kept_played(&shown, &numbers);
        let shown = self.kept_shown(shown, &played, &lane, &numbers);
        let stage = self.stage(shown, size, now_us);
        let (strip, _) = stage
            .strips()
            .find(|(strip, _)| x >= strip.x && x < strip.x + strip.width())?;
        let slot = ((x - strip.x) / strip.track_w) as usize;
        (slot < strip.slots()).then(|| strip.slot_track(slot))
    }

    /// Lays out the stage of `shown`, its lanes already [kept](Screen::lanes_kept), `size`
    /// pixels, at `now_us`: what each lane shows and where.
    fn stage(&self, shown: Shown, (room, height): (f32, f32), now_us: u64) -> Stage {
        let keys_h = self.keys_height(height);
        let kinds = self.lane_kinds(&shown);
        let fit = (shown.auto_fit && kinds.contains(&LaneKind::Keys))
            .then(|| self.fitted_at(&shown, now_us));
        // A lane of chords keeps the keys its chords take, still, whatever its parts play.
        let chords: Vec<Option<KeyRange>> = (0..kinds.len())
            .map(|lane| {
                (kinds[lane] == LaneKind::Chords).then(|| {
                    self.lane_voicing(shown, lane)
                        .map_or(Self::EMPTY_LANE, |v| v.range)
                })
            })
            .collect();
        let lay_out = |ranges: &[KeyRange]| {
            let ranges: Vec<KeyRange> = ranges
                .iter()
                .enumerate()
                .map(|(lane, &range)| chords.get(lane).copied().flatten().unwrap_or(range))
                .collect();
            // Equal boxes: every lane the width of a cell of the widest row, whatever its keys.
            if shown.grid.equal() {
                lay_out_boxes(&ranges, 0.0, room, usize::from(shown.grid.across()))
            } else if self.box_stretch.get() {
                lay_out_stretched(&ranges, &kinds, room, Self::stretched_white(keys_h))
            } else {
                lay_out_lanes(&ranges, &kinds, 0.0, room, Self::max_white(keys_h))
            }
        };
        let boards: Vec<Keyboard> = match &fit {
            // Each lane glides between its sections' keys; laid out at either end, as a lane's
            // place depends on the keys of the lanes left of it.
            Some(fit) => {
                let from: Vec<KeyRange> = fit.lanes.iter().map(|g| g.from).collect();
                let to: Vec<KeyRange> = fit.lanes.iter().map(|g| g.to).collect();
                lay_out(&from)
                    .iter()
                    .zip(&lay_out(&to))
                    .zip(&fit.lanes)
                    .map(|((a, b), glide)| Keyboard::blend(a, b, glide.progress))
                    .collect()
            }
            None => {
                lay_out(&self.lane_ranges(shown.played, Place::of(&shown), shown.of_row.is_none()))
            }
        };
        let every = usize::from(Place::of(&shown).every);
        let detailed = (0..kinds.len())
            .map(|lane| {
                lane.checked_sub(every)
                    .is_none_or(|own| Self::lane_drums(&shown, own).detailed())
            })
            .collect();
        Stage {
            kinds,
            boards,
            fit,
            detailed,
        }
    }

    /// How the lane of drums `lane` of `shown`, read as [`Screen::lane_type`] reads it, splits
    /// its hits.
    fn lane_simplify(shown: &Shown, lane: usize) -> LaneSimplify {
        let own = if shown.lane_own.is_empty() {
            Some(lane)
        } else {
            shown.lane_own.get(lane).map(|&n| usize::from(n))
        };
        own.and_then(|own| shown.lane_simplify.get(own).copied())
            .unwrap_or_default()
    }

    /// The note `i` of `shown`'s song as a lane that simplifies its notes draws it: the note
    /// drawn in its place (itself, or the note a restrike lengthens) with the end it is drawn to,
    /// and whether `i` itself is a restrike marked across it; `None` for a note folded away.
    fn simple_note(&self, shown: &Shown, i: usize) -> Option<(usize, Note, bool)> {
        let lengthened = |at: usize, end_us: u64| {
            let mut note = *shown.song.notes.get(at)?;
            note.end_us = end_us;
            Some(note)
        };
        match self.simple.get(i).copied() {
            None => shown.song.notes.get(i).map(|n| (i, *n, false)),
            Some(Fate::Kept(end)) => Some((i, lengthened(i, end)?, false)),
            Some(Fate::Restrike(head)) => match self.simple.get(head).copied() {
                Some(Fate::Kept(end)) => Some((head, lengthened(head, end)?, true)),
                _ => None,
            },
            Some(Fate::Folded) => None,
        }
    }

    fn lane_drums(shown: &Shown, lane: usize) -> LaneDrums {
        let own = if shown.lane_own.is_empty() {
            Some(lane)
        } else {
            shown.lane_own.get(lane).map(|&n| usize::from(n))
        };
        own.and_then(|own| shown.lane_drums.get(own).copied())
            .unwrap_or_default()
    }

    /// What each lane of `shown` shows, its lanes already [kept](Screen::lanes_kept), the
    /// every lane first when it shows: [drums](LaneKind::Drums) when the only parts falling on
    /// it are drum parts, [chords](LaneKind::Chords) on a lane set to show them, [a
    /// staff](LaneKind::Staff) on a lane of notes drawn as one with a melodic part on it,
    /// [keys](LaneKind::Keys) otherwise, an empty lane's included.
    fn lane_kinds(&self, shown: &Shown) -> Vec<LaneKind> {
        let place = Place::of(shown);
        let parts = self.views.len().min(self.drum_parts.len());
        let lyrics = self
            .lyrics_alone(shown)
            .map(|own| own + usize::from(place.every));
        (0..place.total())
            .map(|lane| {
                if Some(lane) == lyrics {
                    return LaneKind::Lyrics;
                }
                let falls = |part: usize| {
                    if place.every && lane == 0 {
                        return true;
                    }
                    place.lane(part) == lane && shown.played.get(part).copied().unwrap_or(false)
                };
                let on = (0..parts).filter(|&part| falls(part));
                let (mut melody, mut drums) = (false, false);
                for part in on {
                    melody |= self.part_keys[part].is_some();
                    drums |= self.drum_parts[part];
                }
                let own = lane.checked_sub(usize::from(place.every));
                if drums && !melody {
                    LaneKind::Drums
                } else if own.is_some_and(|own| Self::lane_type(shown, own).chords()) {
                    LaneKind::Chords
                } else if melody
                    && own.is_some_and(|own| {
                        Self::lane_instrument(shown, own).for_notes() == LaneInstrument::Staff
                    })
                {
                    LaneKind::Staff
                } else {
                    LaneKind::Keys
                }
            })
            .collect()
    }

    /// Whether lane `lane` (from 0) is hidden in `shown`.
    fn is_lane_hidden(shown: &Shown, lane: usize) -> bool {
        shown.lane_hidden.get(lane).copied().unwrap_or(false)
    }

    /// What the parts' lane `lane` of `shown` (from 0, the every lane left out) is set to show,
    /// by its [own number](Shown::lane_own).
    fn lane_type(shown: &Shown, lane: usize) -> LaneType {
        let own = if shown.lane_own.is_empty() {
            Some(lane)
        } else {
            shown.lane_own.get(lane).map(|&n| usize::from(n))
        };
        own.and_then(|own| shown.lane_types.get(own).copied())
            .unwrap_or_default()
    }

    /// Whether the lane of chords `lane` of `shown`, read as [`Screen::lane_type`] reads it,
    /// shows a slash chord's bass.
    fn lane_bass(shown: &Shown, lane: usize) -> bool {
        let own = if shown.lane_own.is_empty() {
            Some(lane)
        } else {
            shown.lane_own.get(lane).map(|&n| usize::from(n))
        };
        own.and_then(|own| shown.lane_bass.get(own).copied())
            .unwrap_or_default()
            .shows(shown.chord_bass)
    }

    /// What the lane of chords `lane` of `shown`, read as [`Screen::lane_type`] reads it, is
    /// drawn as.
    fn lane_instrument(shown: &Shown, lane: usize) -> LaneInstrument {
        let own = if shown.lane_own.is_empty() {
            Some(lane)
        } else {
            shown.lane_own.get(lane).map(|&n| usize::from(n))
        };
        own.and_then(|own| shown.lane_instruments.get(own).copied())
            .unwrap_or_default()
    }

    /// Which clef the staff chord lane `lane` of `shown`, read as [`Screen::lane_type`] reads it,
    /// uses.
    fn lane_clef(shown: &Shown, lane: usize) -> LaneClef {
        let own = if shown.lane_own.is_empty() {
            Some(lane)
        } else {
            shown.lane_own.get(lane).map(|&n| usize::from(n))
        };
        own.and_then(|own| shown.lane_clefs.get(own).copied())
            .unwrap_or_default()
    }

    /// The capo of the lane of chords `lane` of `shown`, read as [`Screen::lane_type`] reads it.
    fn lane_capo(shown: &Shown, lane: usize) -> LaneCapo {
        let own = if shown.lane_own.is_empty() {
            Some(lane)
        } else {
            shown.lane_own.get(lane).map(|&n| usize::from(n))
        };
        own.and_then(|own| shown.lane_capos.get(own).copied())
            .unwrap_or_default()
    }

    /// How `chord` is held on `instrument`, found once and kept; `None` on keys, or with no
    /// shape found.
    fn fingering(
        &self,
        chord: pm_song::Chord,
        instrument: LaneInstrument,
    ) -> Option<Rc<Fingering>> {
        let tuning = instrument.tuning()?;
        self.fingerings
            .borrow_mut()
            .entry((chord, instrument))
            .or_insert_with(|| fretted::finger(chord, tuning).map(Rc::new))
            .clone()
    }

    /// The chords lane `lane` of `shown` plays, among every lane drawn, the every lane first when
    /// it shows, when it is a lane of chords: the chords of the notes of the parts on it, or with
    /// none on it the song's, from its type: the chart, the chord part's, or every melodic part's
    /// together. `None` where there are none.
    fn lane_voicing(&self, shown: Shown, lane: usize) -> Option<Rc<Voicing>> {
        let own = lane.checked_sub(usize::from(shown.every))?;
        let kind = Self::lane_type(&shown, own);
        if kind == LaneType::Notes {
            return None;
        }
        let place = Place::of(&shown);
        let on: Vec<usize> = (0..self.part_keys.len())
            .filter(|&part| {
                self.part_keys[part].is_some()
                    && shown.played.get(part).copied().unwrap_or(false)
                    && place.lane(part) == lane
            })
            .collect();
        if !on.is_empty() {
            return self.parts_voicing(shown.song, on);
        }
        match kind {
            LaneType::Notes => None,
            LaneType::Chart => self.chart_voicing.clone(),
            LaneType::ChordPart => {
                let part = self.chord_part(shown.chord_part)?;
                self.parts_voicing(shown.song, vec![part])
            }
            // Every part with a melodic note, together: the song's harmony as a whole.
            LaneType::Detected => self.parts_voicing(shown.song, self.melodic_parts()),
        }
    }

    /// Every part of the song with a melodic note, by part number in order.
    fn melodic_parts(&self) -> Vec<usize> {
        (0..self.views.len())
            .filter(|&p| self.part_keys.get(p).is_some_and(Option::is_some))
            .collect()
    }

    /// The clef [`LaneClef::Auto`] picks for the staff lane of chords `own` of `shown`, read as
    /// [`Screen::lane_type`] reads it, `on` the parts falling on it: from those parts' notes; on
    /// a lane with none, from its chords' own source, the chord part's notes for
    /// [`LaneType::ChordPart`] and every melodic part's for [`LaneType::Detected`]; treble for
    /// the chart, or with no notes to go by.
    fn auto_clef(&self, shown: &Shown, own: usize, on: &[usize]) -> Clef {
        let from = if on.is_empty() {
            match Self::lane_type(shown, own) {
                LaneType::ChordPart => self.chord_part(shown.chord_part).into_iter().collect(),
                LaneType::Detected => self.melodic_parts(),
                LaneType::Notes | LaneType::Chart => Vec::new(),
            }
        } else {
            on.to_vec()
        };
        /// How many sets of parts are kept: a few staff lanes of chords, and a part or two moved.
        const KEPT: usize = 8;
        let key = (from, shown.transpose);
        let mut kept = self.chord_clefs.borrow_mut();
        if let Some(&(_, clef)) = kept.iter().find(|(k, _)| *k == key) {
            return clef;
        }
        let clef = staff_lane::auto_clef(shown.song, shown.parts, &key.0, key.1);
        if kept.len() >= KEPT {
            kept.remove(0);
        }
        kept.push((key, clef));
        clef
    }

    /// The notes of `parts` over the whole song, for [a staff lane](LaneKind::Staff) they are on:
    /// what its Auto clef picks, how far its staff reaches, and the key it is written in where
    /// the song sets none; worked out once for each set of parts.
    /// Those of guitars or basses alone are written an octave up on `octave`'s staff
    /// ([`staff_roll::octave_clef`]).
    fn staff_reach(&self, parts: &[usize], octave: Option<Clef>) -> Rc<Reach> {
        /// How many sets of parts are kept: a few staff lanes, and a part or two moved.
        const KEPT: usize = 8;
        let mut kept = self.staff_reaches.borrow_mut();
        let same = |(set, reach): &&(Vec<usize>, Rc<Reach>)| {
            set == parts && reach.octave == octave.is_some()
        };
        if let Some((_, reach)) = kept.iter().find(same) {
            return Rc::clone(reach);
        }
        let notes: Vec<(u64, u64, u8)> = parts
            .iter()
            .filter_map(|&part| self.part_notes.get(part))
            .flatten()
            .copied()
            .collect();
        let reach = Rc::new(match octave {
            Some(clef) => Reach::octave_up(notes, clef),
            None => Reach::of(&notes),
        });
        if kept.len() >= KEPT {
            kept.remove(0);
        }
        kept.push((parts.to_vec(), Rc::clone(&reach)));
        reach
    }

    /// Draws each [staff lane](LaneKind::Staff) of `kinds` across its board's edges, from `top`
    /// to the foot of the stage `height` tall, at `now_us`: its parts' melodic notes on a staff,
    /// laid out and drawn by [`staff_roll`], and its play line over them, drawn as the hit line
    /// is, at [`Shown::staff_line`] of its width. Its notes move as many pixels a second as the
    /// notes fall on the other lanes, from `top` to `line_y` in the stage's lookahead, so every
    /// lane moves at one speed.
    fn draw_staff_lanes(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        shown: Shown,
        (boards, kinds): (&[Keyboard], &[LaneKind]),
        (now_us, top, height, line_y): (u64, f32, f32, f32),
    ) -> Result<(), sdl3::Error> {
        if !kinds.contains(&LaneKind::Staff) {
            return Ok(());
        }
        let parts = self.lane_parts(shown.played, Place::of(&shown));
        let px_per_us = f64::from((line_y - top).max(1.0)) / self.lookahead().max(1) as f64;
        // The staff's line gap goes with the text, which says how large a pixel reads: no larger
        // than a line, so a narrow range draws no huge staff, and no smaller than half of one,
        // so a wide range keeps heads that read.
        let line_h = text.small().line_height();
        let least = (line_h * 0.45).max(StaffMetrics::MIN_LINE_GAP);
        let gaps = least..=(line_h * 1.1).max(least);
        let style = staff_roll::RollStyle::on(self.stage_color());
        for (lane, (board, kind)) in boards.iter().zip(kinds).enumerate() {
            if *kind != LaneKind::Staff {
                continue;
            }
            let Some(own) = lane.checked_sub(usize::from(shown.every)) else {
                continue;
            };
            let on = parts.get(lane).map_or(&[][..], Vec::as_slice);
            // Auto writes guitars and basses as their music is printed; a clef picked is a plain
            // one, which every note is written on as it sounds.
            let clef = Self::lane_clef(&shown, own);
            let octave = (clef == LaneClef::Auto)
                .then(|| {
                    let part = |&p: &usize| shown.parts.parts.get(p);
                    staff_roll::octave_clef(
                        (on.iter().filter_map(part))
                            .filter(|p| p.program.is_some())
                            .map(|p| p.program),
                    )
                })
                .flatten();
            let reach = self.staff_reach(on, octave);
            let staves = staff_roll::Staves::of(clef, reach.auto);
            let (left, right) = board.edges();
            let rect = FRect::new(left, top, right - left, (height - top).max(1.0));
            // Under the lane's label, at its top left.
            let label = line_h * 1.8;
            // The chords it names, in a row of their own under the label, as over lyrics: any
            // in reach of either edge, wherever the play line stands.
            let reach_us = (f64::from(rect.w) / px_per_us.max(1e-12)) as u64;
            let chords = self.staff_chord_marks(
                shown,
                (lane, boards.len()),
                (now_us.saturating_sub(reach_us), now_us + reach_us),
            );
            let chord_row = if chords.is_empty() { 0.0 } else { line_h * 1.1 };
            let inner = FRect::new(
                left,
                top + label + chord_row,
                rect.w,
                (rect.h - label - chord_row - line_h * 0.4).max(1.0),
            );
            let geometry = staff_roll::Geometry::fit(inner, staves, &reach, gaps.clone());
            let key = |t: u64| staff_roll::key_at(shown.song, shown.transpose, reach.unwritten, t);
            // The line stands clear of the clef and key signature, however narrow the lane, with
            // room before it for the keys held and their accidentals. Where that pushes it past
            // where it would stand, the time signature is drawn smaller first.
            let (key_now, meter) = (
                key(now_us),
                staff_roll::meter_at(&shown.song.tempo_map, now_us),
            );
            let clear = geometry.line_gap() * 4.0;
            let wanted = left + rect.w * shown.staff_line.share();
            let meter_scale = geometry.meter_scale(key_now, meter, wanted - clear - left);
            let start = left + geometry.start_width(key_now, meter, meter_scale);
            let play_x = wanted.max(start + clear).min(right);
            let roll = staff_roll::Roll {
                now_us,
                edges: (left, right),
                play_x,
                meter_scale,
                px_per_us,
                geometry: &geometry,
                octave: reach.octave,
                key: &key,
                tempo_map: &shown.song.tempo_map,
                beat_lines: shown.beat_lines,
                darken: shown.darken(),
                names: shown.staff_names,
                durations: shown.staff_durations,
                held: if reach.octave {
                    shown.held << 12
                } else {
                    shown.held
                },
                held_color: held_mark(style.back),
                loop_marks: shown.loop_marks,
            };
            // With durations, more either side ([`staff_roll::Roll::notes_wanted`]): a note's
            // written length can end where the next note starts, and a rest needs the silence
            // it is in.
            let (from, until) = roll.notes_wanted();
            // Blue, or in the notes' colors as the falling notes are colored.
            let color = |part: usize, key: u8| {
                if shown.staff_note_colors {
                    Coloring {
                        scheme: shown.scheme,
                        soft: shown.soft_colors,
                        part_color: self.part_colors.get(part).copied(),
                    }
                    .of(key)
                } else {
                    CHORD_KEY
                }
            };
            // Simplified, a strike again is the note it lengthens, written once, and a letter
            // doubled in its chord is left out.
            let simplify = Self::lane_simplify(&shown, own) == LaneSimplify::On;
            let mut heads: Vec<usize> = Vec::new();
            let mut notes: Vec<staff_roll::RollNote> = shown
                .song
                .notes_between(from, until.saturating_add(1))
                .filter_map(|(i, note)| {
                    let part =
                        usize::from(shown.parts.note_part.get(i).copied().unwrap_or(NO_PART));
                    if note.drums || !on.contains(&part) {
                        return None;
                    }
                    let note = if simplify {
                        let (head, drawn, _) = self.simple_note(&shown, i)?;
                        if heads.contains(&head) {
                            return None;
                        }
                        heads.push(head);
                        drawn
                    } else {
                        *note
                    };
                    let key =
                        (i16::from(note.key) + i16::from(shown.transpose)).clamp(0, 127) as u8;
                    Some(staff_roll::RollNote {
                        start_us: note.start_us,
                        end_us: note.end_us,
                        key: if reach.octave {
                            staff_roll::octave_up(key)
                        } else {
                            key
                        },
                        color: color(part, key),
                        part,
                        sounds: !silent(Some(part), shown),
                    })
                })
                .collect();
            // A note a strike in view brought back starts before the notes around it.
            notes.sort_by_key(|n| n.start_us);
            let layout = staff_roll::lay_out(&roll, &notes);
            staff_roll::draw(canvas, text, rect, (&roll, &layout), style)?;
            // A click on a note picks its part, as on a falling note.
            self.note_spots.borrow_mut().extend(
                layout
                    .spots
                    .iter()
                    .filter(|&&(_, part)| part < self.views.len())
                    .copied(),
            );
            // The play line, always shown, as the hit line is drawn across a lane of keys.
            canvas.set_blend_mode(BlendMode::Blend);
            canvas.set_draw_color(HIT_LINE_COLOR);
            for (y, h) in hit_line_dashes(rect.y, rect.y + rect.h) {
                canvas.fill_rect(FRect::new(play_x - 1.0, y, 2.0, h))?;
            }
            canvas.set_blend_mode(BlendMode::None);
            // The chords' names, over lyrics' colors: those over dimmer, as a line sung is.
            let small = text.small();
            let pad = line_h * 0.3;
            let y = top + label;
            let names = roll_chords::along_staff(
                &chords,
                |t| roll.x_of(t),
                |name| small.width(name),
                (left + pad, right - pad),
                small.width("  "),
            );
            for (x, i) in names {
                let (_, end, name) = &chords[i];
                let color = if *end <= now_us {
                    lyrics::CHORD_WAITING
                } else {
                    lyrics::CHORD
                };
                small.draw_scaled(canvas, name, x, y, color, 1.0)?;
            }
        }
        Ok(())
    }

    /// The chords of the notes of `parts` together, voiced, made once for each set of parts. Two
    /// parts or more are read as an arrangement is, every beat with a note named, since the
    /// harmony is in their notes together (a bass line under a tune); one part alone as the
    /// lanes read a part, so a tune played alone is left unnamed rather than guessed.
    fn parts_voicing(&self, song: &Song, parts: Vec<usize>) -> Option<Rc<Voicing>> {
        /// How many sets of parts are kept: a few lanes of chords, and a part or two moved.
        const KEPT: usize = 8;
        if parts.is_empty() {
            return None;
        }
        let mut kept = self.lane_voicings.borrow_mut();
        if let Some((_, voicing)) = kept.iter().find(|(set, _)| *set == parts) {
            return voicing.clone();
        }
        let detector = if parts.len() > 1 {
            pm_song::Detector::ARRANGEMENT
        } else {
            pm_song::Detector::PART
        };
        let spans: Vec<pm_song::ChordSpan> = detector
            .detect(song, |i, _| {
                self.note_part
                    .get(i)
                    .is_some_and(|&p| parts.contains(&usize::from(p)))
            })
            .into_iter()
            .map(|span| pm_song::ChordSpan {
                chord: span.chord.transposed(self.transpose),
                ..span
            })
            .collect();
        let voicing = chord_lane::voice(&spans).map(Rc::new);
        if kept.len() >= KEPT {
            kept.remove(0);
        }
        kept.push((parts, voicing.clone()));
        voicing
    }

    /// The key `song`, this screen's, starts in, as it sounds: its own, or the one its notes are
    /// most likely in; `None` with neither.
    #[must_use]
    pub fn key(&self, song: &Song) -> Option<pm_song::KeySignature> {
        self.key_at(song, 0)
    }

    /// The key `song` is in at `time_us`, as [`Screen::key`] gives it.
    fn key_at(&self, song: &Song, time_us: u64) -> Option<pm_song::KeySignature> {
        // A file that says C major alone most often says nothing, as on a staff lane.
        let written = staff_roll::key_written(&song.tempo_map.key_signatures);
        (song.key_at(time_us).filter(|_| written))
            .or(self.guessed_key)
            .map(|key| key.transposed(self.transpose))
    }

    /// The chords over the words on the lyrics' lane of `song`, drawn as `view` says behind its
    /// capo: each of its chords read and named as the shape held, in the key of the shapes. One
    /// that cannot be read is left out, and `N.C.` stays. Made once for the same chords and capo.
    fn lyrics_held(&self, song: &Song, view: &LyricsView) -> Option<Rc<Vec<ChordMark>>> {
        let marks = view.chords.filter(|_| view.capo.is_on())?;
        let mut kept = self.lyrics_held.borrow_mut();
        if let Some(kept) = &*kept
            && (kept.capo, kept.written) == (view.capo, view.written)
            && kept.of == marks
        {
            return Some(Rc::clone(&kept.held));
        }
        // The chart names the chords as the file writes them, whatever the transpose.
        let moved = if view.written { self.transpose } else { 0 };
        let held: Vec<ChordMark> = marks
            .iter()
            .filter_map(|mark| {
                let symbol = match pm_song::read_symbol(&mark.symbol, true)? {
                    pm_song::ChordSymbol::NoChord => "N.C.".to_owned(),
                    pm_song::ChordSymbol::Chord(chord) => {
                        let shape = view.capo.shape(chord.transposed(moved));
                        match self.key_at(song, mark.time_us) {
                            Some(key) => shape.spelled(key.transposed(view.capo.down())),
                            None => shape.to_string(),
                        }
                    }
                };
                Some(ChordMark {
                    time_us: mark.time_us,
                    symbol,
                })
            })
            .collect();
        let held = Rc::new(held);
        *kept = Some(HeldMarks {
            of: marks.to_vec(),
            capo: view.capo,
            written: view.written,
            held: Rc::clone(&held),
        });
        Some(held)
    }

    /// The chords a sheet of the lyrics writes, as `look` says, made once for each look: the
    /// song's chart, its chord part's, or those detected over the whole song, which stand in for
    /// a chart the song does not have. Spelled in the song's key, its own or estimated, and behind
    /// a capo as the shapes held, in theirs.
    fn sheet_chords(&self, shown: &Shown, look: SheetLook) -> Rc<SheetChords> {
        let song = shown.song;
        let part = (look.from == ChordsFrom::ChordPart)
            .then(|| self.chord_part(shown.chord_part))
            .flatten();
        let mut kept = self.sheet_chords.borrow_mut();
        if let Some(kept) = &*kept
            && (kept.look, kept.part) == (look, part)
        {
            return kept.chords.clone();
        }
        let sure = |spans: Vec<pm_song::ChordSpan>| -> Vec<(pm_song::ChordSpan, bool)> {
            spans.into_iter().map(|span| (span, false)).collect()
        };
        let chart = if look.from == ChordsFrom::Chart {
            chord_lane::chart_spans(song, self.transpose)
        } else {
            Vec::new()
        };
        let (from, chords, rating) = if !chart.is_empty() {
            (ChordsFrom::Chart, sure(chart), None)
        } else if look.from == ChordsFrom::ChordPart {
            let spans = part.map_or_else(Vec::new, |part| {
                pm_song::Detector::PART.detect(song, |i, _| {
                    self.note_part
                        .get(i)
                        .is_some_and(|&p| usize::from(p) == part)
                })
            });
            (ChordsFrom::ChordPart, sure(self.transposed(spans)), None)
        } else {
            let rated = pm_song::rate_chords(song);
            let guesses: Vec<bool> = rated.chords.iter().map(|c| c.doubtful()).collect();
            let spans = self.transposed(rated.chords.iter().map(|c| c.span).collect());
            let chords = spans.into_iter().zip(guesses).collect();
            (ChordsFrom::Detected, chords, rated.rating())
        };
        let spelled = |time_us| {
            let key = self.key_at(song, time_us);
            key.unwrap_or(pm_song::KeySignature {
                time_us: 0,
                fifths: 0,
                minor: false,
            })
            .transposed(look.capo.down())
        };
        let chords = chords.into_iter().map(|(span, guess)| {
            let chord = look.capo.shape(span.chord);
            (pm_song::ChordSpan { chord, ..span }, guess)
        });
        let written = staff_roll::key_written(&song.tempo_map.key_signatures);
        let (marks, guesses) = sheet::marks(chords, spelled, look.plain);
        let chords = Rc::new(SheetChords {
            guesses,
            marks,
            key: self.key(song),
            capo: look.capo,
            key_guessed: !written || song.key_at(0).is_none(),
            from,
            rating,
        });
        *kept = Some(KeptChords {
            look,
            part,
            chords: chords.clone(),
        });
        chords
    }

    /// `spans` transposed with the song.
    fn transposed(&self, spans: Vec<pm_song::ChordSpan>) -> Vec<pm_song::ChordSpan> {
        spans
            .into_iter()
            .map(|span| pm_song::ChordSpan {
                chord: span.chord.transposed(self.transpose),
                ..span
            })
            .collect()
    }

    /// Draws the chords of each lane of chords of `frames` (of `kinds`) as cards falling onto its
    /// keys: each chord a black and white strip of keys lined up with the lane's own, the chord's
    /// keys lit in [`CHORD_KEY`] and its name over it, its lower edge at the moment the chord
    /// starts. The keys light alike as each chord sounds, until the next, unless every part on
    /// the lane is silent. A lane drawn as [a fretted instrument's](LaneInstrument) lets its
    /// chords fall as rows of fret numbers across its strings instead
    /// ([`Screen::draw_fret_cards`]) and lights no keys: what its neck shows is given back, by
    /// lane, for [`draw_neck`] to draw where the keys would be.
    fn draw_chord_lanes(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        frames: &[Frame],
        shown: Shown,
        kinds: &[LaneKind],
        lits: &mut [Lit],
    ) -> Result<Vec<Option<ChordFoot>>, sdl3::Error> {
        let parts = self.lane_parts(shown.played, Place::of(&shown));
        let small = text.small();
        let name_h = small.line_height() + 2.0;
        let mut feet = vec![None; frames.len()];
        for (lane, frame) in frames.iter().enumerate() {
            if kinds.get(lane) != Some(&LaneKind::Chords) {
                continue;
            }
            let Some(voicing) = self.lane_voicing(shown, lane) else {
                continue;
            };
            // The last chord in the corner, from the lane's own chords: the switch is offered
            // only with chords on the lanes, so it counts only then, as on a lane of notes.
            let corner = (shown.last_chord && shown.roll_chords != RollChords::Off)
                .then(|| voicing.last_passed(frame.now_us, roll_chords::LINGER_US))
                .flatten();
            let on = parts.get(lane).map_or(&[][..], Vec::as_slice);
            let silent = !on.is_empty() && on.iter().all(|&p| silent(Some(p), shown));
            // Blue, or with the notes' colors as the notes are colored: by part, the lane's
            // first part's.
            let coloring = Coloring {
                scheme: shown.scheme,
                soft: shown.soft_colors,
                part_color: on.first().and_then(|&p| self.part_colors.get(p).copied()),
            };
            // A lane's own settings are by its own number, the every lane left out.
            let own = lane - usize::from(shown.every);
            let instrument = Self::lane_instrument(&shown, own);
            // Shapes are held on strings, and named by a lane of names, for whoever holds them.
            let capo = if instrument.tuning().is_some() || instrument == LaneInstrument::Names {
                Self::lane_capo(&shown, own)
            } else {
                LaneCapo::NONE
            };
            let corner = corner.map(|c| c.held_name(capo));
            let note_colors = if instrument == LaneInstrument::Staff {
                shown.staff_note_colors
            } else {
                shown.chord_note_colors
            };
            let bass = Self::lane_bass(&shown, own);
            let key_color = move |key: u8| {
                if note_colors {
                    coloring.of(key)
                } else {
                    CHORD_KEY
                }
            };
            if let Some(tuning) = instrument.tuning() {
                let now = voicing
                    .between(frame.now_us, frame.now_us)
                    .next()
                    .filter(|c| c.start_us <= frame.now_us);
                let fingering = now.and_then(|c| self.fingering(capo.shape(c.chord), instrument));
                let colors = fingering.as_ref().map_or_else(Vec::new, |f| {
                    f.sounding(tuning, capo).map(|n| n.map(key_color)).collect()
                });
                feet[lane] = Some(ChordFoot::Neck(Neck {
                    tuning,
                    name: now.map(|c| c.held_name(capo).into_owned()),
                    capo,
                    sounds: now.filter(|_| capo.is_on()).map(|c| c.name.clone()),
                    fingering,
                    colors,
                    sounding: now.is_some() && !silent,
                    names: shown.neck_names,
                }));
                self.draw_fret_cards(
                    canvas,
                    text,
                    frame,
                    (&voicing, instrument, tuning, capo),
                    &key_color,
                    (shown.darken(), silent),
                )?;
                if let Some(name) = &corner {
                    roll_chords::draw_last(canvas, text, frame, name)?;
                }
                continue;
            }
            if instrument == LaneInstrument::Names {
                // Each name in the chords' blue, or in its root's pitch color.
                let name_color = |chord: &chord_lane::Voiced| {
                    if shown.chord_name_colors {
                        crate::color::soften(
                            crate::color::pitch_class(chord.chord.root),
                            shown.soft_colors,
                        )
                    } else {
                        CHORD_KEY
                    }
                };
                let until = frame.now_us + frame.lookahead_us;
                let falling: Vec<(&chord_lane::Voiced, Cow<str>)> = voicing
                    .between(frame.now_us, until)
                    .map(|c| (c, c.held_name(capo)))
                    .collect();
                let cards: Vec<names_lane::Card> = falling
                    .iter()
                    .map(|(c, name)| names_lane::Card {
                        start_us: c.start_us,
                        end_us: c.end_us,
                        name,
                        color: name_color(c),
                    })
                    .collect();
                names_lane::draw_cards(canvas, text, frame, &cards, (shown.darken(), silent))?;
                let mut coming = voicing.between(frame.now_us, u64::MAX);
                let first = coming.next();
                let (now, next) = match first {
                    Some(c) if c.start_us <= frame.now_us => (Some(c), coming.next()),
                    other => (None, other),
                };
                feet[lane] = Some(ChordFoot::Names(names_lane::NameFoot {
                    now: now.map(|c| (c.held_name(capo).into_owned(), name_color(c))),
                    next: next.map(|c| (c.held_name(capo).into_owned(), name_color(c))),
                    capo,
                    sounds: now.filter(|_| capo.is_on()).map(|c| c.name.clone()),
                    sounding: now.is_some() && !silent,
                }));
                if let Some(name) = &corner {
                    roll_chords::draw_last(canvas, text, frame, name)?;
                }
                continue;
            }
            if instrument == LaneInstrument::Staff {
                let auto = self.auto_clef(&shown, own, on);
                let clef = Self::lane_clef(&shown, own).resolve(auto);
                let now = voicing
                    .between(frame.now_us, frame.now_us)
                    .next()
                    .filter(|c| c.start_us <= frame.now_us);
                let duration = now.map(|c| {
                    let us_per_q = f64::from(
                        shown
                            .song
                            .tempo_map
                            .tempo_at(c.start_us)
                            .us_per_quarter
                            .max(1),
                    );
                    Duration::from_beats(c.end_us.saturating_sub(c.start_us) as f64 / us_per_q)
                });
                let notes = now.map_or_else(Vec::new, |c| {
                    let keys = c.played(bass);
                    let spelled = staff_lane::spell_voiced(c.chord, &keys, clef);
                    spelled
                        .into_iter()
                        .zip(keys)
                        .map(|(pitch, key)| NoteHead {
                            label: shown.staff_names.then(|| pitch.label()),
                            pitch,
                            color: key_color(key),
                            hollow: false,
                            ring: None,
                        })
                        .collect()
                });
                feet[lane] = Some(ChordFoot::Staff(StaffFoot {
                    clef,
                    name: now.map(|c| c.name.clone()),
                    notes,
                    duration,
                    sounding: now.is_some() && !silent,
                    names: shown.staff_names,
                    note_colors: shown.staff_note_colors,
                }));
                self.draw_staff_cards(
                    canvas,
                    text,
                    frame,
                    (&voicing, &shown.song.tempo_map, clef, bass),
                    &key_color,
                    (
                        (shown.darken(), silent),
                        shown.staff_names,
                        shown.staff_note_colors,
                    ),
                )?;
                if let Some(name) = &corner {
                    roll_chords::draw_last(canvas, text, frame, name)?;
                }
                continue;
            }
            if !silent
                && let Some(chord) = voicing.between(frame.now_us, frame.now_us).next()
                && chord.start_us <= frame.now_us
            {
                for key in chord.played(bass) {
                    lits[lane][usize::from(key)] = Some(key_color(key));
                }
            }
            // A card slides in at the top and falls on into the keys, gone behind them once its
            // top edge has passed, as a note falls; its lower edge reaches the line as the chord
            // starts. Over it a bar up from each of its keys, as tall as the chord lasts, falls
            // with it as a note's box does, so it is in view while any of the chord is to come.
            let until = frame.now_us + frame.lookahead_us;
            let shown_cards: Vec<&chord_lane::Voiced> = voicing
                .between(frame.now_us, until)
                .filter(|c| c.start_us <= until)
                .collect();
            let bottoms: Vec<f32> = shown_cards
                .iter()
                .map(|c| frame.y_unclamped(c.start_us))
                .collect();
            let want = ((frame.hit_y - frame.top) * chord_lane::CARD_SHARE)
                .clamp(chord_lane::CARD_LEAST, chord_lane::CARD_MOST);
            let heights =
                chord_lane::card_heights(&bottoms, want, chord_lane::CARD_LEAST, name_h + 2.0);
            let (_, right) = frame.keyboard.edges();
            let mut names = Vec::new();
            for ((chord, &bottom), &h) in shown_cards.iter().zip(&bottoms).zip(&heights) {
                let top = bottom - h;
                let keys = chord.played(bass);
                // Once it has started it goes dark, as a note does, so the next card stands out.
                let dim = shown.darken().darkens(chord.start_us, frame.now_us);
                // While it is played, edged in white, as a falling note being played is.
                let span = (chord.start_us, chord.end_us);
                let lit = view::is_lit(span, frame.now_us, silent, shown.darken());
                let light =
                    view::struck_light(chord.start_us, frame.now_us, silent, shown.darken());
                let key_color = |key: u8| view::with_light(key_color(key), light);
                draw_chord_length(
                    canvas,
                    frame,
                    &key_color,
                    &keys,
                    (frame.y_unclamped(chord.end_us), top),
                    (dim, lit),
                )?;
                if top >= frame.hit_y || bottom <= frame.top {
                    continue;
                }
                let x = draw_chord_card(
                    canvas,
                    frame.keyboard,
                    (top, h),
                    (frame.top, frame.hit_y),
                    (&keys, &key_color),
                    (dim, frame.names, lit),
                )?;
                if top - name_h >= frame.top && top <= frame.hit_y {
                    names.push((x, top - name_h, chord.name.as_str()));
                }
            }
            draw_card_names(canvas, text, &names, right)?;
            if let Some(name) = &corner {
                roll_chords::draw_last(canvas, text, frame, name)?;
            }
        }
        Ok(feet)
    }

    /// Draws the chords of a lane drawn as a musical staff (`voicing`, on `clef`, with optional
    /// slash-chord `bass`) on `frame`: each chord falls as a framed mini-staff card with a clef
    /// and stacked noteheads, a single vertical duration ribbon rising from its top to the next
    /// chord, and its name above. The chord being played, unless its parts are all `silent`, is
    /// edged in white, its heads ringed, as a falling note being played is.
    fn draw_staff_cards(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        frame: &Frame,
        (voicing, tempo_map, clef, bass): (&Voicing, &pm_song::TempoMap, Clef, bool),
        key_color: &dyn Fn(u8) -> Rgb,
        ((darken, silent), staff_names, staff_note_colors): ((Darken, bool), bool, bool),
    ) -> Result<(), sdl3::Error> {
        let small = text.small();
        let tiny = text.tiny();
        let name_h = small.line_height() + 2.0;
        let (left, right) = frame.keyboard.edges();
        let lane_w = right - left;
        let card_w = (lane_w - 8.0).clamp(48.0, 240.0).min(lane_w);
        let card_left = left + (lane_w - card_w) * 0.5;

        let until = frame.now_us + frame.lookahead_us;
        let cards: Vec<&chord_lane::Voiced> = voicing
            .between(frame.now_us, until)
            .filter(|c| c.start_us <= until)
            .collect();
        let bottoms: Vec<f32> = cards
            .iter()
            .map(|c| frame.y_unclamped(c.start_us))
            .collect();
        let least = 36.0;
        let want = ((frame.hit_y - frame.top) * 0.14).clamp(44.0, 88.0);
        let heights = chord_lane::card_heights(&bottoms, want, least, name_h + 2.0);

        let mut pen = Shapes::default();
        let mut names = Vec::new();
        let mut labels: Vec<(StaffMetrics, ClusterLayout, FRect)> = Vec::new();

        for ((chord, &bottom), &h) in cards.iter().zip(&bottoms).zip(&heights) {
            let top = bottom - h;
            let dim = darken.darkens(chord.start_us, frame.now_us);
            let tone = |color: Rgb| if dim { shade(color, 0.5) } else { color };
            let span = (chord.start_us, chord.end_us);
            let lit = view::is_lit(span, frame.now_us, silent, darken);
            let light = view::struck_light(chord.start_us, frame.now_us, silent, darken);
            let key_color = |key: u8| view::with_light(key_color(key), light);
            let edge = |color: Rgb| if lit { view::LIT } else { tone(color) };
            let keys = chord.played(bass);
            let us_per_q = f64::from(tempo_map.tempo_at(chord.start_us).us_per_quarter.max(1));
            let duration =
                Duration::from_beats(chord.end_us.saturating_sub(chord.start_us) as f64 / us_per_q);

            // Subtle card-width hold band rising from the card's top to just under the next chord.
            let (y0, y1) = (
                (frame.y_unclamped(chord.end_us) + CHORD_GAP).max(frame.top),
                top.min(frame.hit_y),
            );
            if y1 - y0 >= 1.0 {
                let band_fill = tone((25, 29, 40));
                let band_edge = edge((54, 62, 82));
                pen.rect(FRect::new(card_left, y0, card_w, y1 - y0), band_fill);
                pen.rect(FRect::new(card_left, y0, card_w, 1.0), band_edge);
                pen.rect(FRect::new(card_left, y0, 1.0, y1 - y0), band_edge);
                pen.rect(
                    FRect::new(card_left + card_w - 1.0, y0, 1.0, y1 - y0),
                    band_edge,
                );
            }

            if top >= frame.hit_y || bottom <= frame.top {
                continue;
            }
            pen.framed(
                FRect::new(card_left, top, card_w, h),
                tone(FRET_CARD),
                edge((90, 100, 125)),
                1.0,
            );
            let spelled = staff_lane::spell_voiced(chord.chord, &keys, clef);
            let heads: Vec<NoteHead> = spelled
                .into_iter()
                .zip(&keys)
                .map(|(pitch, &key)| NoteHead {
                    label: staff_names.then(|| pitch.label()),
                    pitch,
                    color: tone(key_color(key)),
                    hollow: false,
                    ring: lit.then_some(view::LIT),
                })
                .collect();
            let mut step_min = heads
                .iter()
                .map(|n| n.pitch.staff_step(clef))
                .min()
                .unwrap_or(0);
            let mut step_max = heads
                .iter()
                .map(|n| n.pitch.staff_step(clef))
                .max()
                .unwrap_or(8);
            if duration.has_stem() {
                if step_min + step_max < 8 {
                    step_max += 3;
                } else {
                    step_min -= 3;
                }
            }
            let inner = FRect::new(card_left + 4.0, top + 2.0, card_w - 8.0, h - 4.0);
            let metrics = StaffMetrics::from_rect(inner, step_min, step_max);
            let style = StaffStyle {
                line_color: tone((105, 112, 130)),
                ledger_color: tone((135, 142, 160)),
                clef_color: tone((185, 192, 210)),
                accidental_color: None,
                stem_color: staff_note_colors.then(|| tone((185, 192, 210))),
            };
            pm_staff::draw_staff_lines(
                &mut pen,
                &metrics,
                inner.x,
                inner.x + inner.w,
                style.line_color,
            );
            let clef_w = metrics.clef_width();
            pm_staff::draw_clef(
                &mut pen,
                &metrics,
                clef,
                inner.x + clef_w * 0.52,
                style.clef_color,
            );
            let cluster_cx = (inner.x + clef_w + inner.x + inner.w) * 0.5;
            let cluster = ClusterLayout::layout_with_duration(
                &metrics,
                clef,
                cluster_cx,
                &heads,
                Some(duration),
            );
            pm_staff::draw_cluster(&mut pen, &metrics, &cluster, &style);
            if staff_names {
                labels.push((metrics, cluster, inner));
            }
            if top - name_h >= frame.top && top <= frame.hit_y {
                names.push((card_left, top - name_h, chord.name.as_str()));
            }
        }
        let previous = canvas.clip_rect();
        canvas.set_clip_rect(sdl3::rect::Rect::new(
            left.floor() as i32,
            frame.top.floor() as i32,
            lane_w.ceil().max(1.0) as u32,
            (frame.hit_y - frame.top).ceil().max(1.0) as u32,
        ));
        let drawn = pen.draw(canvas).and_then(|()| {
            for (metrics, cluster, bounds) in &labels {
                pm_staff::draw_cluster_labels(canvas, tiny, metrics, cluster, *bounds)?;
            }
            Ok(())
        });
        canvas.set_clip_rect(previous);
        drawn?;
        draw_card_names(canvas, text, &names, right)
    }

    /// Draws the chords of a lane drawn as a fretted instrument (`voicing`, held on
    /// `instrument`, tuned `tuning`) on `frame`: each chord a card across the strings, a dark
    /// row with each string's fret on it as a line of tab writes it (`x`, `0`, `3`), its name
    /// over it and its lower edge at the moment it starts, falling on behind the neck as a card
    /// of keys falls into the keys; and a thin bar up from each string it sounds for as long as
    /// it lasts, in `key_color` of the note the string sounds, hollow for an open string as its
    /// ring on the neck is. Darker once started, as `darken` says. The chord being played,
    /// unless its parts are all `silent`, is edged in white, its row and each string's bar, as a
    /// falling note being played is.
    /// A chord with no shape found is a card with no frets on it, its name over it.
    fn draw_fret_cards(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        frame: &Frame,
        (voicing, instrument, tuning, capo): (&Voicing, LaneInstrument, &Tuning, LaneCapo),
        key_color: &dyn Fn(u8) -> Rgb,
        (darken, silent): (Darken, bool),
    ) -> Result<(), sdl3::Error> {
        let small = text.small();
        let line_h = small.line_height();
        let name_h = line_h + 2.0;
        let (left, right) = frame.keyboard.edges();
        let xs = string_xs((left, right), tuning.strings.len());
        let gap = string_gap(&xs);
        let until = frame.now_us + frame.lookahead_us;
        let cards: Vec<&chord_lane::Voiced> = voicing
            .between(frame.now_us, until)
            .filter(|c| c.start_us <= until)
            .collect();
        let bottoms: Vec<f32> = cards
            .iter()
            .map(|c| frame.y_unclamped(c.start_us))
            .collect();
        // A row is a line of numbers: as tall as one, with a little room.
        let least = chord_lane::CARD_LEAST.max(line_h + 4.0);
        let want = (line_h + 8.0).max(least);
        let heights = chord_lane::card_heights(&bottoms, want, least, name_h + 2.0);
        let (row_left, row_right) = (xs[0] - gap / 2.0, xs[xs.len() - 1] + gap / 2.0);
        let mut pen = Shapes::default();
        let mut frets: Vec<(String, f32, f32, Rgb)> = Vec::new();
        let mut names = Vec::new();
        for ((chord, &bottom), &h) in cards.iter().zip(&bottoms).zip(&heights) {
            let top = bottom - h;
            let dim = darken.darkens(chord.start_us, frame.now_us);
            let tone = |color: Rgb| if dim { shade(color, 0.5) } else { color };
            let span = (chord.start_us, chord.end_us);
            let lit = view::is_lit(span, frame.now_us, silent, darken);
            let light = view::struck_light(chord.start_us, frame.now_us, silent, darken);
            let key_color = |key: u8| view::with_light(key_color(key), light);
            let fingering = self.fingering(capo.shape(chord.chord), instrument);
            let notes: Vec<Option<u8>> = fingering.as_ref().map_or_else(
                || vec![None; xs.len()],
                |f| f.sounding(tuning, capo).collect(),
            );
            // How long it lasts: a bar up each string it sounds, to just under the next chord.
            let (y0, y1) = (
                (frame.y_unclamped(chord.end_us) + CHORD_GAP).max(frame.top),
                top.min(frame.hit_y),
            );
            if y1 - y0 >= 1.0 {
                let w = (gap * 0.16).max(3.0);
                let open = |s: usize| {
                    fingering
                        .as_ref()
                        .is_some_and(|f| f.frets.get(s) == Some(&Some(0)))
                };
                for (s, (&x, note)) in xs.iter().zip(&notes).enumerate() {
                    if let Some(note) = note {
                        let bar = FRect::new(x - w / 2.0, y0, w, y1 - y0);
                        let color = tone(key_color(*note));
                        // An open string's bar is hollow, as its ring on the neck is.
                        if open(s) {
                            hollow_bar(&mut pen, bar, color);
                        } else {
                            pen.rect(bar, color);
                        }
                        if lit {
                            view::lit_edges(bar)
                                .into_iter()
                                .for_each(|e| pen.rect(e, view::LIT));
                        }
                    }
                }
            }
            if top >= frame.hit_y || bottom <= frame.top {
                continue;
            }
            let (y0, y1) = (top.max(frame.top), bottom.min(frame.hit_y));
            if y1 - y0 >= 1.0 {
                pen.framed(
                    FRect::new(row_left, y0, row_right - row_left, y1 - y0),
                    tone(FRET_CARD),
                    if lit { view::LIT } else { tone((90, 100, 125)) },
                    1.0,
                );
                // The strings through the row, as a line of tab draws them.
                for &x in &xs {
                    pen.rect(FRect::new(x - 0.5, y0, 1.0, y1 - y0), tone((70, 76, 94)));
                }
            }
            // Each string's fret, while the whole line of them is in the falling area.
            let ty = top + (h - line_h) / 2.0;
            if let Some(f) = &fingering
                && ty >= frame.top
                && ty + line_h <= frame.hit_y
            {
                for ((&x, fret), note) in xs.iter().zip(&f.frets).zip(&notes) {
                    let (label, color) = match (fret, note) {
                        (Some(fret), Some(note)) => (fret.to_string(), key_color(*note)),
                        _ => ("x".to_owned(), (130, 130, 140)),
                    };
                    let w = small.width(&label);
                    // A patch of the row behind the number, so the string breaks around it.
                    pen.rect(
                        FRect::new(x - w / 2.0 - 1.0, ty, w + 2.0, line_h),
                        tone(FRET_CARD),
                    );
                    frets.push((label, x - w / 2.0, ty, tone(color)));
                }
            }
            if top - name_h >= frame.top && top <= frame.hit_y {
                names.push((row_left, top - name_h, chord.held_name(capo)));
            }
        }
        pen.draw(canvas)?;
        for (label, x, y, color) in &frets {
            small.draw(canvas, label, *x, *y, rgb(*color))?;
        }
        let names: Vec<(f32, f32, &str)> = names.iter().map(|(x, y, n)| (*x, *y, &**n)).collect();
        draw_card_names(canvas, text, &names, right)
    }

    /// Which parts of `shown` stay played among the kept lanes `numbers`: any part whose own
    /// lane was hidden is left unplayed on the stage so its notes do not fall on another lane.
    fn kept_played(shown: &Shown, numbers: &[u8]) -> Vec<bool> {
        let place = Place::of(shown);
        shown
            .played
            .iter()
            .enumerate()
            .map(|(part, &played)| played && numbers.contains(&(place.own(part) as u8)))
            .collect()
    }

    /// The lanes of `shown` drawn, in order: those that [exist](Shown::lanes_on) and are not
    /// hidden, or, while the screen infers them, the occupied, non-hidden lanes (holding at least
    /// one played part, lyrics alone, or a song-chart chord lane); or the lanes [a
    /// row](Shown::of_row) holds where the stage is one. None at all while [the every
    /// lane](Shown::every) shows, so it takes the whole width; otherwise falls back to one empty
    /// lane (`0`) when no lane is drawn. Returns each part's lane index among the kept lanes, and
    /// each kept lane's own number (a letter's place, or a cell's, `0..16`).
    fn lanes_kept(&self, shown: &Shown) -> (Vec<u8>, Vec<u8>) {
        // All parts takes the whole stage on its own: no player lane is drawn alongside it.
        if shown.every {
            return (vec![0; shown.lane.len()], Vec::new());
        }
        let place = Place::of(shown);
        let mut occupied = match shown.lanes_on {
            // The app says which lanes there are: a lane of chords or lyrics with no part on it
            // among them.
            Some(on) => (0..place.count)
                .map(|own| on.get(own).copied().unwrap_or(false))
                .collect(),
            None => self.lanes_occupied(shown, place),
        };
        for (own, slot) in occupied.iter_mut().enumerate() {
            if Self::is_lane_hidden(shown, own) {
                *slot = false;
            }
        }
        let mut used: Vec<bool> = match shown.of_row {
            Some(row) => (0..place.count)
                .map(|lane| row.contains(&Some(lane as u8)) && !Self::is_lane_hidden(shown, lane))
                .collect(),
            None => occupied,
        };
        if !used.contains(&true) && !used.is_empty() && !Self::is_lane_hidden(shown, 0) {
            used[0] = true;
        }
        let numbers: Vec<u8> = (0..place.count)
            .filter(|&r| used[r])
            .map(|r| r as u8)
            .collect();
        let lane = (0..shown.lane.len())
            .map(|part| {
                // Past every kept lane, or on a dropped one: then the part has no melodic notes,
                // so any lane does; the first kept one at or before it.
                let own = place.own(part) as u8;
                numbers.iter().rposition(|&n| n <= own).unwrap_or(0) as u8
            })
            .collect();
        (lane, numbers)
    }

    /// Which of the lanes `place` counts hold something to draw, while the screen infers the
    /// lanes of `shown` ([`Shown::lanes_on`] is `None`): a part played, the lyrics alone, or the
    /// song's chart.
    fn lanes_occupied(&self, shown: &Shown, place: Place) -> Vec<bool> {
        let mut occupied = vec![false; place.count];
        for part in 0..self.views.len() {
            if shown.played.get(part).copied().unwrap_or(false) {
                let own = place.own(part);
                if own < occupied.len() {
                    occupied[own] = true;
                }
            }
        }
        if let Some(own) = self.lyrics_alone(shown)
            && own < occupied.len()
        {
            occupied[own] = true;
        }
        if self.chart_voicing.is_some() {
            for (own, slot) in occupied.iter_mut().enumerate() {
                if shown.lane_types.get(own).copied() == Some(LaneType::Chart) {
                    *slot = true;
                }
            }
        }
        occupied
    }

    /// `shown` with only its lanes [kept](Screen::lanes_kept): `played` with hidden lanes'
    /// parts cleared, `lane` each part's among them, and `numbers` each one's own number; the
    /// lyrics' lane too, when they have one to themselves. [`Shown::lanes_on`] stays by own
    /// number, as the per-lane settings are.
    fn kept_shown<'a>(
        &self,
        shown: Shown<'a>,
        played: &'a [bool],
        lane: &'a [u8],
        numbers: &'a [u8],
    ) -> Shown<'a> {
        let lyrics_lane = self.lyrics_alone(&shown).and_then(|own| {
            numbers
                .iter()
                .position(|&n| usize::from(n) == own)
                .map(|at| at as u8)
        });
        Shown {
            played,
            lane,
            lanes: numbers.len() as u8,
            lane_hidden: &[],
            lane_own: numbers,
            lyrics_lane,
            ..shown
        }
    }

    /// The lane drawn, among the parts' own lanes of `kinds`, that the part under the parts
    /// list's `cursor` falls on, with `lane` each part's lane among those drawn: framed, so the
    /// player sees which lane is the part's. None with one lane drawn, which needs no telling,
    /// none for a part not `played`, whose notes do not light its lane, and none for drums
    /// beside a melody, which fall in the strip beside the keys rather than on their lane.
    fn cursor_lane(
        &self,
        cursor: Option<usize>,
        played: &[bool],
        lane: &[u8],
        kinds: &[LaneKind],
    ) -> Option<usize> {
        let part = cursor?;
        let at = usize::from(lane.get(part).copied().unwrap_or(0));
        let melodic = self.part_keys.get(part).is_some_and(Option::is_some);
        let drums = self.drum_parts.get(part).copied().unwrap_or(false)
            && kinds.get(at) == Some(&LaneKind::Drums);
        (kinds.len() > 1 && (melodic || drums) && played.get(part).copied().unwrap_or(false))
            .then_some(at)
            .filter(|&r| r < kinds.len())
    }

    /// Whether `part`'s notes fall somewhere other than the lane its chip says, so the Parts
    /// panel strikes the chip: a part with drum notes alone falls in the drum strip beside the
    /// keys while a melodic part is played on its lane, and has the lane to itself only
    /// while none is. A part not played lights no lane and is never struck.
    #[must_use]
    pub fn off_lane(&self, parts: &[PartLine], part: usize) -> bool {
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
            .any(|(i, other)| other.played && melodic(i) && other.lane == line.lane)
    }

    /// Whether the lyrics put on `lane` do not have it to themselves, so they are drawn in the
    /// row above the notes instead and the Lyrics line's chip is struck: a part played falls
    /// there. See [`Screen::lyrics_alone`], which decides it while drawing.
    #[must_use]
    pub fn lyrics_off_lane(parts: &[PartLine], lane: u8) -> bool {
        parts.iter().any(|part| part.played && part.lane == lane)
    }

    /// The kind pictures over [the every lane](Shown::every): every melodic part of `parts`, in
    /// the list's order, each in its own part color, whatever colors the notes, and marked with
    /// its lane's color when it is on one of `lanes` lanes, and its letter where they are
    /// `lettered`.
    fn every_icons(&self, parts: &[PartLine], lanes: u8, lettered: bool) -> Vec<Icon> {
        parts
            .iter()
            .enumerate()
            .filter(|&(i, _)| self.part_keys.get(i).is_some_and(Option::is_some))
            .map(|(i, part)| {
                let ink = part.color.unwrap_or((200, 200, 212));
                let sound = Sound::of(part, parts);
                (i, part.kind, ink, sound, on_lane(part, lanes, lettered))
            })
            .collect()
    }

    /// The kind pictures over each of `lanes` lanes, beside its number: every melodic part
    /// of `parts` played on it, in the list's order, each in its own part color, whatever colors
    /// the notes. A drum part falls in the drum strip, on no lane, unless no melodic part is played on
    /// its lane, which is then a lane of drums and shows it; a part on a lane past the last
    /// is on the last, where its notes fall.
    fn lane_icons(&self, parts: &[PartLine], lanes: usize) -> Vec<Vec<Icon>> {
        let mut icons = vec![Vec::new(); lanes];
        let Some(last) = lanes.checked_sub(1) else {
            return icons;
        };
        let melodic = |i: usize| self.part_keys.get(i).is_some_and(Option::is_some);
        let drums = |i: usize| self.drum_parts.get(i).copied().unwrap_or(false);
        let at = |part: &PartLine| usize::from(part.lane).min(last);
        let ink = |part: &PartLine| part.icon_color;
        for (i, part) in parts
            .iter()
            .enumerate()
            .filter(|&(i, part)| melodic(i) && part.played)
        {
            icons[at(part)].push((i, part.kind, ink(part), Sound::of(part, parts), None));
        }
        // The lanes of drums, where no melodic part is played.
        let melody: Vec<bool> = icons.iter().map(|icons| !icons.is_empty()).collect();
        for (i, part) in parts
            .iter()
            .enumerate()
            .filter(|&(i, part)| drums(i) && part.played && !melody[at(part)])
        {
            icons[at(part)].push((i, part.kind, ink(part), Sound::of(part, parts), None));
        }
        icons
    }

    /// The parts whose keys each lane covers with `played` the parts played and `place` their
    /// lanes, as slots of `part_keys`, one list per lane: on each, its melodic parts played.
    /// A lane with no melodic part played on it has none, and so has every lane while no part
    /// is played. [The every lane](Shown::every), first when there is one, has every part's.
    fn lane_parts(&self, played: &[bool], place: Place) -> Vec<Vec<usize>> {
        let on = |part: usize| played.get(part).copied().unwrap_or(false);
        let melodic = |part: &usize| self.part_keys[*part].is_some();
        let slots = 0..self.part_keys.len();
        let parts = self.views.len();
        (0..place.total())
            .map(|lane| {
                if place.every && lane == 0 {
                    // The every lane: every part's melodic notes, but the notes in no part.
                    return slots
                        .clone()
                        .filter(melodic)
                        .filter(|&p| p < parts)
                        .collect();
                }
                slots
                    .clone()
                    .filter(melodic)
                    .filter(|&part| place.lane(part) == lane && on(part))
                    .collect()
            })
            .collect()
    }

    /// The lowest and highest key of `parts`, slots of `part_keys`.
    fn keys_of(&self, parts: &[usize]) -> Option<(u8, u8)> {
        parts
            .iter()
            .filter_map(|&part| self.part_keys[part])
            .reduce(|(lo, hi), (l, h)| (lo.min(l), hi.max(h)))
    }

    /// The keys of each lane over the whole song, each covering the keys of its
    /// [parts](Screen::lane_parts): with one lane, in whole octaves of at least three (the
    /// screen's range with no melodic note); with more, each C to C over only its own keys, and
    /// [`Screen::EMPTY_LANE`] for a lane with no melodic part.
    ///
    /// `alone` says whether that one lane is the screen. A lane standing by itself on [a row
    /// of lanes](Shown::of_row) is not: it has the rows above and below it to answer to, so with
    /// no melodic part on it, it takes the empty lane's octave rather than the whole song's
    /// keys, which would give an empty lane the widest keyboard on the screen.
    fn lane_ranges(&self, played: &[bool], place: Place, alone: bool) -> Vec<KeyRange> {
        let parts = self.lane_parts(played, place);
        if parts.len() <= 1 {
            let keys = parts.first().and_then(|parts| self.keys_of(parts));
            let empty = if alone { self.range } else { Self::EMPTY_LANE };
            return vec![keys.map_or(empty, |(lo, hi)| KeyRange::around(lo, hi))];
        }
        parts
            .iter()
            .map(|parts| {
                self.keys_of(parts)
                    .map_or(Self::EMPTY_LANE, |(lo, hi)| KeyRange::fitting(lo, hi))
            })
            .collect()
    }

    /// As [`Screen::lane_ranges`], at `now_us` with auto-fit on: each lane's keys are those of
    /// the [section](Sections) of the song it is in, made once for each choice of parts, gliding
    /// between sections; with the change of keys each lane has coming into view, if any.
    fn fitted_at(&self, shown: &Shown, now_us: u64) -> FitNow {
        let until = now_us + self.lookahead();
        self.with_fitted(shown, |lanes| FitNow {
            lanes: lanes.iter().map(|s| s.glide_at(now_us)).collect(),
            coming: lanes
                .iter()
                .map(|s| s.change_within(now_us, until))
                .collect(),
        })
    }

    /// Calls `f` with each lane's [sections](Sections) for `shown`, made once for each choice of
    /// parts.
    fn with_fitted<R>(&self, shown: &Shown, f: impl FnOnce(&[Sections]) -> R) -> R {
        let place = Place::of(shown);
        let key = (
            shown.played.to_vec(),
            shown.lane.to_vec(),
            shown.lanes,
            shown.every,
            shown.of_row.is_none(),
            self.lookahead(),
        );
        let mut fitted = self.fitted.borrow_mut();
        let at = fitted.iter().position(|f| f.key == key);
        let at = if let Some(at) = at {
            at
        } else {
            let alone = shown.of_row.is_none();
            let ranges = self.lane_ranges(shown.played, place, alone);
            let parts = self.lane_parts(shown.played, place);
            // A lane by itself on a row of lanes stands beside the other rows' lanes, so it
            // keeps to its own keys as a lane beside another does.
            let several = ranges.len() > 1 || !alone;
            let sections = |parts: &[usize], whole: KeyRange| {
                let notes = parts
                    .iter()
                    .flat_map(|&part| self.part_notes[part].iter().copied());
                // Beside other lanes, one with no note in view for a while (a long rest, or past
                // its last note) shrinks to the empty lane's octave, leaving the others its room;
                // alone, it keeps its keys.
                let (fit, idle): (fn(u8, u8) -> KeyRange, _) = if several {
                    (KeyRange::fitting, Self::EMPTY_LANE)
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
                lanes: parts
                    .iter()
                    .zip(ranges)
                    .map(|(parts, whole)| sections(parts, whole))
                    .collect(),
                key,
            });
            fitted.len() - 1
        };
        f(&fitted[at].lanes)
    }

    /// Draws the notes of the parts the player plays, each part on its lane, lighting the keys
    /// of that lane: a lane with no part played on it shows no notes, and with no part played
    /// at all no note falls anywhere. With [`Shown::drums_always`], the drum notes of the parts
    /// not played are drawn dimmed too, under the rest, as a guide. `kinds` is what each frame's
    /// lane shows.
    fn draw_notes(
        &self,
        canvas: &mut WindowCanvas,
        frames: &[Frame],
        shown: Shown,
        kinds: &[LaneKind],
        lits: &mut [Lit],
    ) -> Result<(), sdl3::Error> {
        // One lane per frame: a part on a lane past them falls on the last.
        let place = Place {
            count: frames.len().saturating_sub(usize::from(shown.every)).max(1),
            ..Place::of(&shown)
        };
        // A part's notes fall in one color, played or not, the part's own, as its number is drawn
        // in the Parts panel: a color that changed at every click read as another part.
        let look = crate::view::FALLING;
        let [every, by_part] = self.sort_notes(shown, kinds, frames[0].now_us, frames[0].past_us());
        // Each list with its look, and whether it falls on the every lane.
        let layers = [(&every, look, true), (&by_part, look, false)];
        let last = frames.len() - 1;
        for (layer, keys, part) in draw_order(layers.len(), self.views.len() + 1) {
            let (lists, look, on_every) = layers[layer];
            let (notes, starts) = (&lists.notes[part], &lists.starts[part]);
            if notes.is_empty() {
                continue;
            }
            // The last list, past the parts, is the notes in no part.
            let silent = silent((part < self.views.len()).then_some(part), shown);
            let view: &dyn PartView = self.views.get(part).map_or(&self.unassigned, |v| &**v);
            let paint = Paint {
                look,
                silent,
                coloring: Coloring {
                    // The every lane shows the whole song, so its notes are always colored by
                    // part; the scheme chosen colors only the lanes played.
                    scheme: if on_every { Scheme::Part } else { shown.scheme },
                    soft: shown.soft_colors,
                    part_color: (part < self.views.len())
                        .then(|| self.part_colors.get(part).copied())
                        .flatten(),
                },
                keys,
                strength: shown.note_strength,
                darken: shown.darken(),
                bends: shown.bends,
                bend_join: shown.bend_join,
                // The last list is the notes in no part, so it is never the part picked out.
                faded: match shown.spotlight {
                    Some((lit, strength)) if !lit.lights(part) => strength,
                    _ => 0.0,
                },
            };
            let lane = if on_every {
                0
            } else {
                place.lane(part).min(last)
            };
            view.draw(canvas, &frames[lane], notes, starts, paint, &mut lits[lane])?;
            draw_restrikes(canvas, &frames[lane], &lists.ticks[part], keys)?;
            // In the order drawn, so the last spot holding a point is the note on top there.
            if part < self.views.len() {
                self.note_spots
                    .borrow_mut()
                    .extend(pass_boxes(&frames[lane], notes, keys).map(|spot| (spot, part)));
            }
        }
        Ok(())
    }

    /// The chords each of `lanes` lanes shows between `from_us` and `until_us`, as
    /// `(start, end, name)`: the song's chart, the same on every lane, or on each the chords of
    /// the part drawn on it that names chords longest. A lane whose parts name none, and every
    /// lane with the setting off, gets an empty list.
    fn roll_chord_marks(
        &self,
        shown: Shown,
        lanes: usize,
        (from_us, until_us): (u64, u64),
    ) -> Vec<Vec<(u64, u64, String)>> {
        let mut out = match shown.roll_chords {
            RollChords::Off => Vec::new(),
            RollChords::Chart => {
                let in_view = chart_in_view(&shown.song.chord_marks, shown, (from_us, until_us));
                vec![in_view; lanes]
            }
            RollChords::Part => {
                let in_view: Vec<(u64, u64, String)> = self
                    .chord_part(shown.chord_part)
                    .and_then(|part| self.part_chords.get(part))
                    .map(|marks| {
                        roll_chords::in_view(marks, from_us, until_us)
                            .map(|(start, end, name)| (start, end, name.to_string()))
                            .collect()
                    })
                    .unwrap_or_default();
                vec![in_view; lanes]
            }
            RollChords::Detected | RollChords::Struck => {
                let marks = if shown.roll_chords == RollChords::Struck {
                    &self.part_chords_struck
                } else {
                    &self.part_chords
                };
                let place = Place::of(&shown);
                self.lane_parts(shown.played, place)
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
        out.resize(lanes, Vec::new());
        out
    }

    /// The chords staff lane `lane` (of `lanes`) names along its top between `from_us` and
    /// `until_us`, as `(start, end, name)`: its own, as the Stage's chord names give them for its
    /// parts ([`Screen::roll_chord_marks`]), or else those over the lyrics, while they are on.
    fn staff_chord_marks(
        &self,
        shown: Shown,
        (lane, lanes): (usize, usize),
        range: (u64, u64),
    ) -> Vec<(u64, u64, String)> {
        let mut own = self.roll_chord_marks(shown, lanes, range);
        let own = if lane < own.len() {
            own.swap_remove(lane)
        } else {
            Vec::new()
        };
        if !own.is_empty() {
            return own;
        }
        shown
            .lyric_chords
            .map(|marks| chart_in_view(marks, shown, range))
            .unwrap_or_default()
    }

    /// The notes falling at `now_us`, sorted for [`Screen::draw_notes`] into the notes of [the
    /// every lane](Shown::every) and the notes drawn on the parts' own lanes, each as one
    /// list per part and then one for notes in no part. While the every lane shows, it holds
    /// every part's melodic notes.
    ///
    /// A drum note falls only on a [lane of drums](LaneKind::Drums) of `kinds`, which has a
    /// track per drum sound across it; on a lane of keys the drums are [a row of
    /// pads](Screen::pads_strip) and no note falls, so none is listed.
    fn sort_notes(
        &self,
        shown: Shown,
        kinds: &[LaneKind],
        now_us: u64,
        past_us: u64,
    ) -> [Falling; 2] {
        let place = Place::of(&shown);
        let drum_lane = |part: usize| kinds.get(place.lane(part)) == Some(&LaneKind::Drums);
        // A lane of chords and a staff lane draw their own, and nothing falls on them.
        let chord_lane = |part: usize| {
            matches!(
                kinds.get(place.lane(part)),
                Some(LaneKind::Chords | LaneKind::Staff)
            )
        };
        let [mut every, mut by_part] = std::array::from_fn(|_| Falling::new(self.views.len() + 1));
        // The notes a simplified lane drew already this frame, lengthened: a restrike in view
        // draws its note once, even when the note itself ended out of view.
        let mut drawn_heads: Vec<usize> = Vec::new();
        let until = now_us + self.lookahead();
        // From a moment back, so a drum hit shorter than a frame still lights its pad, and a note
        // past the hit line falls on to the keys.
        let from = now_us.saturating_sub(DrumTracks::FLASH_US.max(past_us));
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
            // The every lane takes every part's notes; its drums only where it is a lane of
            // drums itself, as a lane of keys has no tracks for them.
            let on_every = shown.every
                && list < self.views.len()
                && (!note.drums || kinds.first() == Some(&LaneKind::Drums));
            if on_every {
                every.push(list, moved, starts);
            }
            if shown.every || !played || note.drums && !drum_lane(list) || chord_lane(list) {
                continue;
            }
            if !note.drums && Self::lane_simplify(&shown, place.own(list)) == LaneSimplify::On {
                let Some((head, mut drawn, restrike)) = self.simple_note(&shown, i) else {
                    continue;
                };
                if restrike {
                    by_part.tick(list, moved.key, note.start_us);
                }
                if drawn_heads.contains(&head) {
                    continue;
                }
                drawn_heads.push(head);
                drawn.key = moved.key;
                let starts = self.run_starts.get(head).copied().unwrap_or(true);
                by_part.push(list, drawn, starts);
                continue;
            }
            by_part.push(list, moved, starts);
        }
        [every, by_part]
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
        // The keys' names after every key, so the keys are one run of shapes for the renderer;
        // see [`DebugTexts`]. A white key's name sits below the black keys, which never cover it.
        let mut names = DebugTexts::default();
        let mut pen = Shapes::default();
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
                    (FRect::new(span.x, y, span.w, h * 0.62), view::BLACK_KEY)
                } else {
                    (FRect::new(span.x, y, span.w, h), view::WHITE_KEY)
                };
                pen.framed(rect, lit.unwrap_or(base), (60, 60, 66), 1.0);
                let label = match (lit, span.black) {
                    (Some(color), _) => text_on(color),
                    (None, true) => (150, 150, 158),
                    (None, false) => (110, 110, 118),
                };
                queue_label(&mut names, note_name(key), rect, rgb(label));
                // A C carries its octave above its name, in the octave's hue.
                if key % 12 == 0 {
                    queue_octave(&mut names, key, note_name(key), rect, lit.unwrap_or(base));
                }
                if held & (1u128 << key) != 0 {
                    held_mark_shapes(&mut pen, rect, lit.unwrap_or(base));
                }
            }
        }
        pen.draw(canvas)?;
        names.draw(canvas)
    }
}

/// Builds [`Lit`] for the input keyboard band: every key in `range` that is set in `held` lights
/// up in its pitch-class color (softened when `soft` is on).
fn input_lit(range: KeyRange, held: u128, soft: bool) -> Lit {
    let mut lit = Lit::default();
    for key in range.first..=range.last {
        if held & (1u128 << key) != 0 {
            lit.keys[usize::from(key)] = Some(soften(pitch_class(key), soft));
        }
    }
    lit
}

/// Cached combined timeline for the seek bar.
#[derive(Debug)]
struct SeekTimelineCache {
    included: Vec<bool>,
    bins: usize,
    heights: Vec<f32>,
}

/// How many stretches of the song a part's timeline marks in the Parts panel.
pub const TIMELINE_BINS: usize = 96;

/// The first and last of the [`TIMELINE_BINS`] stretches of a song `duration_us` long that a note
/// from `start_us` to `end_us` sounds in.
fn timeline_bins(start_us: u64, end_us: u64, duration_us: u64) -> (usize, usize) {
    timeline_bins_n(start_us, end_us, duration_us, TIMELINE_BINS)
}

/// The first and last of `bins` equal stretches of a song `duration_us` long that a note from
/// `start_us` to `end_us` sounds in.
fn timeline_bins_n(start_us: u64, end_us: u64, duration_us: u64, bins: usize) -> (usize, usize) {
    let bin = |t: u64| {
        let at = u128::from(t) * bins as u128 / u128::from(duration_us.max(1));
        (at as usize).min(bins - 1)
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

/// Which lane each part falls on, and how many there are.
#[derive(Debug, Clone, Copy)]
struct Place<'a> {
    /// Each part's own lane, by part number, from 0.
    lanes: &'a [u8],
    /// How many lanes of their own the parts have: at least one, unless [the every
    /// lane](Shown::every) is alone on the screen, when it is none.
    count: usize,
    /// Whether [the every lane](Shown::every) comes first, left of the parts' own lanes, which
    /// then start at 1 on the screen.
    every: bool,
}

impl<'a> Place<'a> {
    /// The lanes `shown` puts its parts on.
    fn of(shown: &Shown<'a>) -> Self {
        Self {
            lanes: shown.lane,
            // All parts takes the whole stage on its own, with no player lane beside it.
            // Without All parts there is always at least one lane (an empty one when no part is
            // played).
            count: if shown.every {
                0
            } else {
                usize::from(shown.lanes.max(1))
            },
            every: shown.every,
        }
    }

    /// The part's own lane, from 0, leaving out the every lane: the first for a part past
    /// the list, such as the notes in no part, and the last for one past the lanes.
    fn own(&self, part: usize) -> usize {
        self.lanes.get(part).map_or(0, |&lane| {
            usize::from(lane).min(self.count.saturating_sub(1))
        })
    }

    /// The lane `part` falls on as played, among every lane drawn: its [own](Place::own),
    /// after the every lane when there is one.
    fn lane(&self, part: usize) -> usize {
        self.own(part) + usize::from(self.every)
    }

    /// How many lanes are drawn: the parts' own, and the every lane when there is one.
    fn total(&self) -> usize {
        self.count + usize::from(self.every)
    }
}

/// The chords of `marks` (by time, a chart's or those over the lyrics) between `from_us` and
/// `until_us`, as `(start, end, name)`, with the one before the view too, as it may still sound
/// or be named again in it. Each lasts until the next, the last until `shown`'s song ends.
fn chart_in_view(
    marks: &[ChordMark],
    shown: Shown,
    (from_us, until_us): (u64, u64),
) -> Vec<(u64, u64, String)> {
    let first = marks
        .partition_point(|m| m.time_us < from_us)
        .saturating_sub(1);
    marks[first..]
        .iter()
        .enumerate()
        .take_while(|(_, m)| m.time_us <= until_us)
        .map(|(i, m)| {
            let end = marks
                .get(first + i + 1)
                .map_or(shown.song.duration_us, |n| n.time_us);
            (m.time_us, end, m.symbol.clone())
        })
        .collect()
}

/// Draws a simplified lane's restrikes, `(key, moment)`, on `frame`: a dark cut across the note
/// that lasts through each, where the key is struck again, so the strumming still reads; only on
/// the keys of this pass (`keys`), and only while the moment is in the falling area.
fn draw_restrikes(
    canvas: &mut WindowCanvas,
    frame: &Frame,
    ticks: &[(u8, u64)],
    keys: Keys,
) -> Result<(), sdl3::Error> {
    if ticks.is_empty() {
        return Ok(());
    }
    canvas.set_blend_mode(BlendMode::Blend);
    canvas.set_draw_color(Color::RGBA(0, 0, 0, 150));
    for &(key, time_us) in ticks {
        let Some(span) = frame.keyboard.span(key) else {
            continue;
        };
        let y = frame.y_of(time_us);
        if !keys.paints(span.black) || y < frame.top || y > frame.hit_y - 2.0 {
            continue;
        }
        canvas.fill_rect(FRect::new(
            span.x + 1.0,
            y - 1.0,
            (span.w - 2.0).max(1.0),
            2.0,
        ))?;
    }
    canvas.set_blend_mode(BlendMode::None);
    Ok(())
}

/// Draws `layer` of the chords of each lane of `frames`, its own `marks`: the lines under the
/// notes, the names over them. A lane with no chords to show draws nothing.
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

/// What a lane of the stage shows. A lane's kind follows from the parts falling on it; each
/// kind lays out and draws its own way, so a new kind is a new arm here and in [`Stage`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LaneKind {
    /// Keys, its parts' melodic notes falling onto them; its drums fall in the strip beside the
    /// keys. An empty lane is one of keys too.
    Keys,
    /// Drum tracks, a track per [`view::DrumSound`] across the lane: a lane where only drum
    /// parts fall.
    Drums,
    /// The lyrics in two rows, KaraokeMachine's way: the Lyrics line's lane, while no part
    /// played falls on it.
    Lyrics,
    /// Keys, with the song's chords falling onto them in place of its parts' notes: a lane
    /// [set to show chords](LaneType), unless only drums fall on it or the lyrics have it.
    Chords,
    /// A staff its parts' melodic notes move along, right to left past a play line
    /// ([`staff_roll`]): a lane of notes drawn as a staff with a melodic part on it. No keys.
    Staff,
}

impl LaneKind {
    /// Whether the lane has keys, of notes or of chords.
    fn keyed(self) -> bool {
        matches!(self, LaneKind::Keys | LaneKind::Chords)
    }
}

/// The stage laid out: what each lane shows and where.
struct Stage {
    /// Each lane's kind, left to right, [the every lane](Shown::every) first when it shows.
    kinds: Vec<LaneKind>,
    /// Each lane's place: its keys, for a lane of keys; for any other kind, keys laid out
    /// across the lane only so its edges are the lane's.
    boards: Vec<Keyboard>,
    /// Auto-fit's glide at the moment laid out, when it is on.
    fit: Option<FitNow>,
    /// Whether each lane, of drums, has a track per drum sound rather than one per drum
    /// ([`LaneDrums`]); the every lane always has.
    detailed: Vec<bool>,
}

impl Stage {
    /// The stage with no song: one lane of the screen's keys, `room` wide, `keys_h` tall.
    fn bare(range: KeyRange, room: f32, keys_h: f32) -> Self {
        let kinds = vec![LaneKind::Keys];
        let boards = lay_out_lanes(&[range], &kinds, 0.0, room, Screen::max_white(keys_h));
        Self {
            kinds,
            boards,
            fit: None,
            detailed: vec![true],
        }
    }

    /// Where `lane`'s drum notes fall: its own tracks, across it, for a lane of drums;
    /// nowhere on the stage otherwise, as the drums of a lane of keys are [a row of
    /// pads](Screen::pads_strip) and not falling notes.
    fn drums(&self, lane: usize) -> Option<DrumStrip> {
        match self.kinds.get(lane) {
            Some(LaneKind::Drums) => {
                let (left, right) = self.boards[lane].edges();
                let detailed = self.detailed.get(lane).copied().unwrap_or(true);
                let slots = if detailed {
                    view::DrumSound::ALL.len()
                } else {
                    DrumTrack::ALL.len()
                };
                Some(DrumStrip {
                    x: left,
                    track_w: (right - left) / slots as f32,
                    detailed,
                })
            }
            _ => None,
        }
    }

    /// Every set of drum tracks on the stage, with the lanes whose hits light its pads: each
    /// lane of drums, by itself.
    fn strips(&self) -> impl Iterator<Item = (DrumStrip, Vec<usize>)> + '_ {
        (0..self.kinds.len())
            .filter(move |&lane| self.kinds[lane] == LaneKind::Drums)
            .filter_map(|lane| Some((self.drums(lane)?, vec![lane])))
    }
}

/// Lays the lanes out in the `width` pixels from `left`, left to right in the order of `ranges`,
/// each of `kinds`, [`Screen::LANE_GAP`] apart. A lane of drums takes an even share of the
/// width, as many lanes as there are; the lanes of keys share what is left, every white key as
/// wide, no wider than `max_white`, and all are centered together when that leaves room. One
/// lane of keys alone is centered on its own. A lane that is not of keys gets keys across its
/// width only for its edges.
fn lay_out_lanes(
    ranges: &[KeyRange],
    kinds: &[LaneKind],
    left: f32,
    width: f32,
    max_white: f32,
) -> Vec<Keyboard> {
    let keys = |lane: usize| kinds.get(lane).is_none_or(|k| k.keyed());
    if let ([range], true) = (ranges, keys(0)) {
        return vec![Keyboard::centered(*range, left, width, max_white)];
    }
    let gaps = ranges.len().saturating_sub(1) as f32 * Screen::LANE_GAP;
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
        .map(|(lane, &range)| {
            let w = if keys(lane) {
                white * f32::from(range.white_keys())
            } else {
                share
            };
            let board = Keyboard::within(range, x, w);
            x += w + Screen::LANE_GAP;
            board
        })
        .collect()
}

/// Lays the lanes out in the `width` pixels from `left` as [equal boxes](Grid::equal): `cells`
/// of them would fill the width, [`Screen::LANE_GAP`] apart, and each lane takes one, its keys
/// fitted across it however many they are; lanes fewer than `cells`, as on a short row, are
/// centered together. More lanes than `cells` share the width as `cells` would.
fn lay_out_boxes(ranges: &[KeyRange], left: f32, width: f32, cells: usize) -> Vec<Keyboard> {
    let cells = cells.max(ranges.len()).max(1);
    let gaps = (cells - 1) as f32 * Screen::LANE_GAP;
    let cell = ((width - gaps) / cells as f32).max(1.0);
    let lanes = ranges.len() as f32;
    let used = cell * lanes + Screen::LANE_GAP * (lanes - 1.0).max(0.0);
    let mut x = left + ((width - used) / 2.0).max(0.0);
    ranges
        .iter()
        .map(|&range| {
            let board = Keyboard::within(range, x, cell);
            x += cell + Screen::LANE_GAP;
            board
        })
        .collect()
}

/// Lays the lanes out in the `width` pixels from 0 stretched: each takes an
/// even share of the width, [`Screen::LANE_GAP`] apart, and a lane of keys fills its share with
/// its own range, its white keys no wider than `max_white` and centered in the share when that
/// binds. A lane that is not of keys gets keys across its share only for its edges.
fn lay_out_stretched(
    ranges: &[KeyRange],
    kinds: &[LaneKind],
    width: f32,
    max_white: f32,
) -> Vec<Keyboard> {
    lay_out_boxes(ranges, 0.0, width, ranges.len())
        .into_iter()
        .enumerate()
        .map(|(lane, cell)| {
            if kinds.get(lane).is_none_or(|k| k.keyed()) {
                let (left, right) = cell.edges();
                Keyboard::centered(ranges[lane], left, right - left, max_white)
            } else {
                cell
            }
        })
        .collect()
}

/// How opaque the stage's color is laid over each box while arranging, out of 255: the notes
/// still show, faint, so a lane is told by what falls in it as well as by its letter.
const ARRANGE_DIM: u8 = 190;

/// How opaque the dragged lane's color lights where it would land, out of 255.
const ARRANGE_LIT: u8 = 110;

/// The largest a box's letter is drawn while arranging, in points.
const ARRANGE_BADGE_MOST: f32 = 96.0;

/// The side of the dragged lane's badge at the pointer, in points.
const ARRANGE_GHOST: f32 = 44.0;

/// The share of a box, along the edge a lane is dropped on, lit as where it would dock: about
/// the half it would take, drawn smaller so the box itself still shows.
const ARRANGE_STRIP: f32 = 0.25;

/// The part of `rect` lit for a lane dropped on it at `drop`: the strip along that edge, or the
/// whole box for its middle, where the two lanes swap.
fn target_strip(rect: FRect, drop: crate::layout::Drop) -> FRect {
    use crate::layout::{Drop, Edge};
    let (w, h) = (rect.w * ARRANGE_STRIP, rect.h * ARRANGE_STRIP);
    match drop {
        Drop::Middle => rect,
        Drop::Edge(Edge::Left) => FRect::new(rect.x, rect.y, w, rect.h),
        Drop::Edge(Edge::Right) => FRect::new(rect.x + rect.w - w, rect.y, w, rect.h),
        Drop::Edge(Edge::Top) => FRect::new(rect.x, rect.y, rect.w, h),
        Drop::Edge(Edge::Bottom) => FRect::new(rect.x, rect.y + rect.h - h, rect.w, h),
    }
}

/// How tall Arrange's bar's buttons are: a finger's on a touch screen, a line and some room with
/// a mouse.
fn arrange_button_h(text: &Text, scale: crate::ui::Scale) -> f32 {
    match scale.mode {
        crate::ui::Mode::Mouse => (text.small().line_height() + scale.pt(12.0)).max(scale.pt(28.0)),
        crate::ui::Mode::Touch | crate::ui::Mode::Tv => scale.target(),
    }
}

/// Lays out Arrange's bar `width` wide with its top left at `(x, y)`, in `locale`: the hint at
/// its left, *Shapes* and *Done* at its right, [`Screen::arrange_bar_height`] tall. The Stage's,
/// and a remote's over its empty boxes.
#[must_use]
pub fn arrange_bar(
    text: &Text,
    (scale, locale): (crate::ui::Scale, sm_locale::Locale),
    (x, y): (f32, f32),
    width: f32,
) -> (FRect, crate::ui::Layer<ArrangeHit>) {
    use crate::ui::{Align, Layer, Size, Style, THEME, button_width, theme};
    let s = scale;
    let words = crate::words::messages(locale);
    let bar = FRect::new(x, y, width, Screen::arrange_bar_height(text, s));
    let mut layer: Layer<ArrangeHit> = Layer::new(s, THEME);
    layer.fill(bar, theme::PANEL, 0.0);
    let pad = s.pt(6.0);
    let h = arrange_button_h(text, s);
    let y = bar.y + (bar.h - h) / 2.0;
    let done = words.msg("screen-arrange-done");
    let shapes = words.msg("screen-arrange-shapes");
    let done_w = button_width(text, s, &done, None);
    let shapes_w = button_width(text, s, &shapes, None);
    let mut right = bar.x + bar.w - pad;
    right -= done_w;
    layer.button(
        FRect::new(right, y, done_w, h),
        (&done, None),
        Style::Chip,
        true,
        ArrangeHit::Done,
    );
    right -= pad + shapes_w;
    layer.button(
        FRect::new(right, y, shapes_w, h),
        (&shapes, None),
        Style::Chip,
        false,
        ArrangeHit::Shapes,
    );
    let room = right - pad - (bar.x + 2.0 * pad);
    let hint = fit_name(
        text.small(),
        &words.msg("screen-arrange-hint"),
        room.max(0.0),
    );
    if !hint.is_empty() {
        layer.label(
            FRect::new(bar.x + 2.0 * pad, bar.y, room, bar.h),
            &hint,
            Size::Small,
            theme::DIM,
            Align::Left,
        );
    }
    (bar, layer)
}

/// Draws Arrange over the lanes' `boxes` (each lane's letter, its name and its box), on a stage
/// of color `stage`: each box dimmed, with its letter large and its name in its middle, and the
/// box a lane dragged would land in lit, its edge strip or the whole of it. The Stage's, and a
/// remote's over its empty boxes; [`draw_arrange_ghost`] draws the badge at the pointer after.
///
/// # Errors
///
/// When SDL fails to draw.
pub fn draw_arrange_boxes(
    canvas: &mut WindowCanvas,
    text: &Text,
    (scale, stage): (crate::ui::Scale, Rgb),
    arrange: Arrange,
    boxes: &[(Letter, &str, FRect)],
) -> Result<(), sdl3::Error> {
    use crate::ui::{Align, Layer, Size, THEME, theme};
    let s = scale;
    let (r, g, b) = stage;
    canvas.set_blend_mode(BlendMode::Blend);
    canvas.set_draw_color(Color::RGBA(r, g, b, ARRANGE_DIM));
    for &(_, _, rect) in boxes {
        canvas.fill_rect(rect)?;
    }
    if let (Some((dragged, _)), Some((onto, drop))) = (arrange.dragging, arrange.target)
        && let Some(&(_, _, rect)) = boxes.iter().find(|&&(l, _, _)| l == onto)
    {
        let (r, g, b) = dragged.color();
        let lit = target_strip(rect, drop);
        canvas.set_draw_color(Color::RGBA(r, g, b, ARRANGE_LIT));
        canvas.fill_rect(lit)?;
        draw_inner_frame(canvas, lit, Color::RGB(r, g, b), s.pt(2.0).round())?;
    }
    canvas.set_blend_mode(BlendMode::None);
    let mut layer: Layer<ArrangeHit> = Layer::new(s, THEME);
    let line = text.small().line_height();
    for &(letter, name, rect) in boxes {
        let side = (rect.w.min(rect.h) * 0.4)
            .min(s.pt(ARRANGE_BADGE_MOST))
            .min(rect.h - 2.0 * line)
            .max(0.0);
        let name = fit_name(text.small(), name, rect.w - s.pt(8.0));
        let name_h = if name.is_empty() { 0.0 } else { line };
        let top = rect.y + (rect.h - side - name_h) / 2.0;
        let cx = rect.x + rect.w / 2.0;
        if side > 0.0 {
            crate::list_popup::badge(
                &mut layer,
                FRect::new(cx - side / 2.0, top, side, side),
                letter,
            );
        }
        if !name.is_empty() {
            layer.label(
                FRect::new(rect.x, top + side, rect.w, line),
                &name,
                Size::Small,
                theme::INK,
                Align::Center,
            );
        }
    }
    layer.draw(canvas, text, None)
}

/// Draws the badge of the lane Arrange drags at the pointer, as `arrange` says; nothing while
/// none is dragged.
///
/// # Errors
///
/// When SDL fails to draw.
pub fn draw_arrange_ghost(
    canvas: &mut WindowCanvas,
    text: &Text,
    scale: crate::ui::Scale,
    arrange: Arrange,
) -> Result<(), sdl3::Error> {
    draw_ghost(canvas, text, scale, arrange)
}

/// Draws the badge of the lane `arrange` drags, centered on the pointer, over everything.
fn draw_ghost(
    canvas: &mut WindowCanvas,
    text: &Text,
    scale: crate::ui::Scale,
    arrange: Arrange,
) -> Result<(), sdl3::Error> {
    let Some((letter, (x, y))) = arrange.dragging else {
        return Ok(());
    };
    let side = scale.pt(ARRANGE_GHOST);
    let mut layer: crate::ui::Layer<ArrangeHit> = crate::ui::Layer::new(scale, crate::ui::THEME);
    crate::list_popup::badge(
        &mut layer,
        FRect::new(x - side / 2.0, y - side / 2.0, side, side),
        letter,
    );
    layer.draw(canvas, text, None)
}

/// Where a stage is drawn: the whole of it, a box of [the grid](Shown::every_grid), or [a row of
/// lanes](Shown::grid). Neither of the last two keeps a lyrics row of its own.
#[derive(Clone, Copy)]
enum Inside<'a> {
    /// The whole stage: its own lyrics row, and a label over each of its lanes.
    Stage,
    /// A box of the grid, labeled with its part over its one lane.
    Box(&'a LaneLabel<'a>),
    /// A row of lanes, each with its own label, under the lyrics row drawn over the rows.
    Row,
}

/// How [the grid](Shown::every_grid) is laid out: the boxes' groups (a kind of instrument and
/// its part, or the drums' parts), how many stand across a row, how wide one is drawn, how wide the grid is, and
/// where its left edge stands in the stage.
struct GridLayout {
    groups: Vec<(PartKind, Vec<bool>)>,
    across: usize,
    box_w: f32,
    width: f32,
    left: f32,
}

/// A box of [the grid](Shown::every_grid): where it lies in the stage, its kind of instrument,
/// and its parts, by part number: one, or every part of drums.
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
        // No part is of these, so no box of the all-parts grid is either.
        PartKind::Lyrics => "parts-lyrics",
        PartKind::Chords => "parts-chords",
    }
}

/// What a place left empty in the last row of [the grid](Shown::every_grid) costs against a box's
/// shape: a full grid is worth boxes a little off the shape.
const GRID_EMPTY_COST: f32 = 0.2;

/// What width left over costs [the grid](Shown::every_grid) standing alone, as a share of the
/// room: a whole stage of it is worth boxes well off the shape. Beside the lanes played the
/// width a box does not take is theirs, so it costs the grid nothing; alone it is black.
const GRID_SPARE_COST: f32 = 1.5;

/// How many boxes [the grid](Shown::every_grid) stands across `area` for `count` of them, `gap`
/// pixels apart: as many as make a box's width against its height nearest to `shape`, counting
/// the places a short last row would leave empty against it, and, where the grid stands `alone`,
/// the width left over. `widest` is how wide a box of a given height is drawn, which is no wider
/// than its own keys need, so the shape is judged on the box as it is drawn rather than on the
/// room it was given. An arrangement whose boxes are shorter than `min_h`
/// ([`Screen::grid_box_min_h`]) comes after every one that keeps them, whatever its shape.
fn grid_across(
    count: usize,
    area: FRect,
    (gap, shape, min_h, alone): (f32, f32, f32, bool),
    widest: impl Fn(f32) -> f32,
) -> usize {
    let off = |across: usize| {
        let rows = count.div_ceil(across);
        let (slot, h) = grid_box_size(across, rows, area, gap);
        let w = slot.min(widest(h));
        let used = w * across as f32 + gap * (across - 1) as f32;
        let spare = if alone {
            GRID_SPARE_COST * (area.w - used).max(0.0) / area.w.max(1.0)
        } else {
            0.0
        };
        let cost =
            (w / h / shape).ln().abs() + GRID_EMPTY_COST * (across * rows - count) as f32 + spare;
        (h < min_h, cost)
    };
    (1..=count.max(1))
        .min_by(|&a, &b| {
            let (a, b) = (off(a), off(b));
            a.0.cmp(&b.0).then_with(|| a.1.total_cmp(&b.1))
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

/// A part's picture in a lane's label: the part's number, its kind, its ink, how it sounds, and
/// the mark in its corner, if any: in All parts, the lane the part is on.
type Icon = (usize, PartKind, Rgb, Sound, Option<Corner>);

/// How a part sounds as switched in the Parts panel, as its picture in a lane's label shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sound {
    /// Heard: the picture as it is.
    Heard,
    /// Soloed: framed in the Solo color, as a soloed drum's pad is.
    Soloed,
    /// Muted: dimmed and crossed out in the Mute button's red.
    Muted,
    /// Left out of another part's solo: dimmed.
    LeftOut,
}

impl Sound {
    /// How `part` sounds, out of `parts`: muted wins over soloed, as the player has it.
    fn of(part: &PartLine, parts: &[PartLine]) -> Self {
        if part.muted {
            Sound::Muted
        } else if part.solo {
            Sound::Soloed
        } else if parts.iter().any(|p| p.solo) {
            Sound::LeftOut
        } else {
            Sound::Heard
        }
    }
}

/// The Solo color: the frame of a soloed drum's pad and of a soloed part's picture.
const SOLO_COLOR: Color = Color::RGB(110, 190, 250);

/// The mark in the corner of a part's picture in All parts: a small square in the color of the
/// lane the part is on, and that lane's letter in it where the lanes are lettered and the square
/// is [big enough](CORNER_LETTER_MIN).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Corner {
    color: Rgb,
    letter: Option<Letter>,
}

/// The mark of a picture in All parts: the lane `part` is on, out of `lanes`, while it is played,
/// with its letter where the lanes are `lettered`; `None` for a part on no lane.
fn on_lane(part: &PartLine, lanes: u8, lettered: bool) -> Option<Corner> {
    part.played.then(|| {
        let at = part.lane.min(lanes.max(1) - 1);
        Corner {
            color: Screen::lane_color(at, lanes),
            letter: lettered
                .then(|| Letter::from_index(usize::from(at)))
                .flatten(),
        }
    })
}

/// The least side of [the corner square](Corner), in pixels, that its letter is drawn in: under
/// it the letter would not read, and the color alone says the lane.
const CORNER_LETTER_MIN: f32 = 9.0;

/// Where the corner square of a part's picture at `spot` goes, at its lower right: a little under
/// half the picture across, and never under 4 pixels.
fn corner_square(spot: FRect) -> FRect {
    let m = (spot.w * 0.45).round().max(4.0);
    FRect::new(spot.x + spot.w - m + 1.0, spot.y + spot.h - m + 1.0, m, m)
}

/// The letter a corner square `at` carries for `corner`: its lane's, where it has one and the
/// square is at least [`CORNER_LETTER_MIN`] across.
fn corner_letter(corner: Corner, at: FRect) -> Option<Letter> {
    corner.letter.filter(|_| at.w >= CORNER_LETTER_MIN)
}

/// The number the lyrics' picture in a lane's label carries in place of a part's: no part's.
const LYRICS_ICON: usize = usize::MAX;

/// The ink of the lyrics' picture in a lane's label: the amber the words are wiped in.
const LYRICS_INK: Rgb = (255, 193, 7);

/// The color of the frame around the lane, or the box of the grid, of the part under the parts
/// list's cursor.
/// The hit line's color: [`NOW`], a green of its own, since the stage is full of pale things (the
/// line at the keys, the note names, the edge of a hit that sounds) and a white line read as one
/// of them. The timelines' mark is drawn in it too, faintly ([`crate::parts::mark_color`]).
const HIT_LINE_COLOR: Color = {
    use crate::ui::theme::NOW;
    Color::RGBA(NOW.0, NOW.1, NOW.2, 245)
};

/// The hit line's dash and the gap after it, in pixels: dashed, it is told apart from the solid
/// line at the keys even where a lane is too narrow for its color to read.
const HIT_LINE_DASH: (f32, f32) = (14.0, 9.0);

/// The dashes of the hit line across a lane from `left` to `right`, each `(x, width)`. A dash
/// that would run past the right edge is cut to it, so the line never leaves the lane it
/// belongs to.
fn hit_line_dashes(left: f32, right: f32) -> impl Iterator<Item = (f32, f32)> {
    let (dash, gap) = HIT_LINE_DASH;
    let mut x = left;
    std::iter::from_fn(move || {
        if x >= right {
            return None;
        }
        let at = x;
        x += dash + gap;
        Some((at, dash.min(right - at)))
    })
}

const CURSOR_FRAME_COLOR: Color = Color::RGB(150, 150, 235);

/// What labels a lane at its top left: its letter's badge, or its number, from 1, on a chip in
/// its color; its name, in its color; and the kind pictures of the parts on it, `side` pixels
/// square, after the chip.
struct LaneLabel<'a> {
    /// What its chip says.
    chip: Chip,
    /// The name the player gave it; empty for none.
    name: &'a str,
    /// Whether its name is being typed: drawn with a caret, even empty.
    typing: bool,
    color: Rgb,
    icons: &'a [Icon],
    side: f32,
    /// Its hourglass after the chip: lit on the wait lane, dim on another that can wait; `None`
    /// for none ([`Overlay::lane_wait`]).
    wait: Option<bool>,
}

/// What a [lane's label](LaneLabel) starts with.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Chip {
    /// Words on a chip in the lane's color: a numbered lane's number, the every lane's, or the
    /// grid's box of drums.
    Words(String),
    /// A lettered lane's letter, on its badge: never bare text, since A to F are also notes.
    Letter(Letter),
    /// Words in the lane's color with no chip behind them, outlined in dark so they read over
    /// the notes, and the label's band [faint](FAINT_BAND): the name of a box of the grid's part,
    /// which can be long, and would hide the notes falling under it on a chip.
    Over(String),
}

impl Chip {
    /// The chip of the player's lane `number`, from 0: its letter's badge where the lanes are
    /// `lettered`, else its number from 1.
    fn of_lane(number: u8, lettered: bool) -> Self {
        match Letter::from_index(usize::from(number)).filter(|_| lettered) {
            Some(letter) => Chip::Letter(letter),
            None => Chip::Words((u32::from(number) + 1).to_string()),
        }
    }
}

/// Draws `letter`'s badge filling `rect`: a rounded square in [its color](Letter::color), the
/// letter in [`Letter::INK`] in its middle, in `font`. The look of the panels' badges, drawn on
/// the canvas.
pub(crate) fn draw_badge(
    canvas: &mut WindowCanvas,
    font: &Text,
    rect: FRect,
    letter: Letter,
) -> Result<(), sdl3::Error> {
    let mut pen = Shapes::default();
    pen.rounded(rect, (rect.h.min(rect.w) * 0.25).round(), letter.color());
    pen.draw(canvas)?;
    draw_centered(canvas, font, &letter.to_string(), rect, Letter::INK)
}

/// Draws `words` in `font` in the middle of `rect`, in `ink`, shrunk where `rect` is shorter
/// than a line: a line of a loaded font stands taller than its capitals, so it may be a quarter
/// taller than `rect` before it is shrunk; the debug font's capitals fill its line.
fn draw_centered(
    canvas: &mut WindowCanvas,
    font: &Text,
    words: &str,
    rect: FRect,
    ink: Rgb,
) -> Result<(), sdl3::Error> {
    let line = font.line_height().max(1.0);
    let room = if font.turns() { 1.25 } else { 1.0 };
    let scale = (rect.h * room / line).min(1.0);
    let (w, h) = (font.width(words) * scale, line * scale);
    font.draw_scaled(
        canvas,
        words,
        rect.x + (rect.w - w) / 2.0,
        rect.y + (rect.h - h) / 2.0,
        rgb(ink),
        scale,
    )
}

/// Where a lane spot is drawn, a lane's label and a part's pictures in it, its "⋯" button, and
/// its dim hourglass, which a click makes the wait lane.
type LabelSpots = (FRect, Vec<(FRect, usize)>, Option<FRect>, Option<FRect>);

/// Draws `label` at the top left of a lane's falling area (`top` down to `bottom`) between its
/// `left` and `right` edges, a keyboard's or a box's;
/// a lane with no melodic part played on it, `empty`, is shaded too. With `more`, a "⋯" button
/// stands at the top right, where the lane is wide enough for it beside the chip, and the label
/// stops short of it. A name too long for the lane's width is cut short with an ellipsis, and the
/// pictures that do not fit after it are left out. Returns where the label is, chip and band,
/// where each part's picture is, with the part's number, and where the button is, a little larger
/// than drawn so a finger finds it.
fn draw_lane_number(
    canvas: &mut WindowCanvas,
    text: &Text,
    (left, right): (f32, f32),
    label: &LaneLabel,
    (empty, more): (bool, bool),
    (top, bottom): (f32, f32),
) -> Result<LabelSpots, sdl3::Error> {
    if empty {
        canvas.set_blend_mode(BlendMode::Blend);
        canvas.set_draw_color(Color::RGBA(12, 12, 16, 150));
        canvas.fill_rect(FRect::new(left, top, right - left, bottom - top))?;
        canvas.set_blend_mode(BlendMode::None);
    }
    let small = text.small();
    let pad = LABEL_PAD;
    let chip_h = small.line_height() + pad;
    let chip = match &label.chip {
        Chip::Words(words) => {
            let chip = FRect::new(
                left + pad,
                top + pad,
                small.width(words) + 2.0 * pad,
                chip_h,
            );
            canvas.set_draw_color(rgb(label.color));
            canvas.fill_rect(chip)?;
            small.draw(
                canvas,
                words,
                chip.x + pad,
                chip.y + pad / 2.0,
                Color::RGB(24, 22, 28),
            )?;
            chip
        }
        Chip::Letter(letter) => {
            let side = chip_h.max(small.width(&letter.to_string()) + pad);
            let badge = FRect::new(left + pad, top + pad, side, chip_h);
            draw_badge(canvas, small, badge, *letter)?;
            badge
        }
        Chip::Over(words) => {
            let chip = FRect::new(
                left + pad,
                top + pad,
                small.width(words) + 2.0 * pad,
                chip_h,
            );
            canvas.set_blend_mode(BlendMode::Blend);
            canvas.set_draw_color(Color::RGBA(12, 12, 16, FAINT_BAND));
            canvas.fill_rect(chip)?;
            canvas.set_blend_mode(BlendMode::None);
            draw_outlined(
                canvas,
                small,
                words,
                (chip.x + pad, chip.y + pad / 2.0),
                rgb(label.color),
            )?;
            chip
        }
    };
    // While wait mode is on, the hourglass of a lane that can wait, after its badge on a dark
    // square as tall: lit in the lane's color on the lane waited on, dim on the others, where a
    // click makes it the wait lane. The label goes on after it.
    let mut wait_spot = None;
    let chip = match label.wait {
        Some(lit) => {
            let mark = FRect::new(chip.x + chip.w + pad / 2.0, chip.y, chip.h, chip.h);
            canvas.set_blend_mode(BlendMode::Blend);
            canvas.set_draw_color(Color::RGBA(12, 12, 16, MORE_BUTTON_ALPHA));
            canvas.fill_rect(mark)?;
            canvas.set_blend_mode(BlendMode::None);
            let mut pen = Shapes::default();
            let ink = if lit { label.color } else { WAIT_DIM };
            crate::ui::Glyph::Hourglass.draw(&mut pen, mark, ink);
            pen.draw(canvas)?;
            if !lit {
                wait_spot = Some(FRect::new(
                    mark.x - pad / 2.0,
                    mark.y - pad,
                    mark.w + pad,
                    mark.h + 2.0 * pad,
                ));
            }
            FRect::new(chip.x, chip.y, mark.x + mark.w - chip.x, chip.h)
        }
        None => chip,
    };
    let faint = matches!(label.chip, Chip::Over(_));
    let placed = more.then(|| more_button(chip, right)).flatten();
    if let Some((drawn, _)) = placed {
        draw_more_button(canvas, drawn)?;
    }
    let button = placed.map(|(_, spot)| spot);
    // The name, then the parts' pictures, on a dark band after the chip, as tall, so they read
    // over the notes, and short of the button.
    let end = placed.map_or(right, |(drawn, _)| drawn.x);
    let room = end - pad - (chip.x + chip.w);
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
        return Ok((chip, Vec::new(), button, wait_spot));
    }
    let icons_w = if shown == 0 { 0.0 } else { shown as f32 * step };
    let band = FRect::new(chip.x + chip.w, chip.y, name_w + pad + icons_w, chip.h);
    canvas.set_blend_mode(BlendMode::Blend);
    let alpha = if faint { FAINT_BAND } else { 190 };
    canvas.set_draw_color(Color::RGBA(12, 12, 16, alpha));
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
    for (n, &(part, kind, ink, sound, mark)) in label.icons[..shown].iter().enumerate() {
        let x = band.x + name_w + pad + n as f32 * step;
        let spot = FRect::new(x, y, label.side, label.side);
        let ink = match sound {
            Sound::Heard | Sound::Soloed => ink,
            Sound::Muted | Sound::LeftOut => shade(ink, 0.45),
        };
        pictures::kind(canvas, spot, kind, ink)?;
        draw_sound(canvas, spot, sound)?;
        // A part on a lane: a small square in the lane's color at the picture's lower right,
        // edged in the band's dark so it reads over the picture, with the lane's letter in it
        // where it fits.
        if let Some(mark) = mark {
            let at = corner_square(spot);
            canvas.set_draw_color(Color::RGB(12, 12, 16));
            canvas.fill_rect(at)?;
            let inner = FRect::new(at.x + 1.0, at.y + 1.0, at.w - 2.0, at.h - 2.0);
            canvas.set_draw_color(rgb(mark.color));
            canvas.fill_rect(inner)?;
            if let Some(letter) = corner_letter(mark, at) {
                draw_centered(canvas, text.tiny(), &letter.to_string(), inner, Letter::INK)?;
            }
        }
        // The whole height of the band, and half the room either side, so a click need not be
        // on the picture's few pixels.
        spots.push((
            FRect::new(x - pad / 2.0, chip.y, label.side + pad, chip.h),
            part,
        ));
    }
    Ok((
        FRect::new(chip.x, chip.y, chip.w + band.w, chip.h),
        spots,
        button,
        wait_spot,
    ))
}

/// A lane's box on a stage that draws no notes, as a remote shows another app's Stage: its
/// label as [the Stage's own](Screen::draw) over a lane, and nothing under it.
#[derive(Debug, Clone, Copy)]
pub struct LaneBox<'a> {
    /// Its letter, on its badge; `None` for All parts, labeled as the Stage labels its lane of
    /// every part.
    pub letter: Option<Letter>,
    /// What it is called: its name, else its one part's name or its parts' family.
    pub name: &'a str,
    /// Whether that name is being typed: drawn with a caret, even empty.
    pub typing: bool,
    /// What it shows: a lane of the lyrics, or of the song's chords with no part on it, bears
    /// that picture in place of its parts'.
    pub shows: crate::lane::LaneShows,
    /// The song's parts, by number, for how each part's picture is marked (muted, soloed).
    pub parts: &'a [PartLine],
    /// The parts whose pictures follow its name, by number, in order.
    pub pictured: &'a [usize],
    /// Its hourglass after the badge, while wait mode is on and it can wait: lit on the wait
    /// lane. `None` draws none.
    pub wait: Option<bool>,
    /// Whether it has the "⋯" button that opens its menu at its top right.
    pub more: bool,
}

/// Where [`draw_lane_box`] drew what a press on a box finds, in the canvas's pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct LaneBoxSpots {
    /// The label: the badge, the name and the pictures.
    pub label: FRect,
    /// Each part's picture, with the part's number.
    pub pictures: Vec<(FRect, usize)>,
    /// The "⋯" button, a little larger than drawn; `None` where the box had no room for it.
    pub more: Option<FRect>,
    /// The dim hourglass a press makes the wait lane; `None` on the wait lane, or with none.
    pub wait: Option<FRect>,
}

/// Draws `lane`'s box filling `rect`: the stage's color, empty, with the lane's label at its top
/// left drawn by the one function that labels the Stage's own lanes, so the two read the same.
///
/// # Errors
///
/// When SDL fails to draw.
pub fn draw_lane_box(
    canvas: &mut WindowCanvas,
    text: &Text,
    lane: &LaneBox,
    rect: FRect,
) -> Result<LaneBoxSpots, sdl3::Error> {
    use crate::lane::LaneShows;
    canvas.set_draw_color(rgb(crate::ui::theme::STAGE));
    canvas.fill_rect(rect)?;
    let icons: Vec<Icon> = match lane.shows {
        LaneShows::Lyrics => vec![(
            LYRICS_ICON,
            PartKind::Lyrics,
            LYRICS_INK,
            Sound::Heard,
            None,
        )],
        LaneShows::Chords if lane.pictured.is_empty() => {
            vec![(
                LYRICS_ICON,
                PartKind::Chords,
                LYRICS_INK,
                Sound::Heard,
                None,
            )]
        }
        _ => (lane.pictured.iter())
            .filter_map(|&part| {
                let line = lane.parts.get(part)?;
                let sound = Sound::of(line, lane.parts);
                Some((part, line.kind, line.icon_color, sound, None))
            })
            .collect(),
    };
    let (chip, color) = match lane.letter {
        Some(letter) => (
            Chip::Letter(letter),
            Screen::lane_color(letter.index() as u8, Screen::MAX_LANES),
        ),
        None => (Chip::Words("0".to_owned()), Screen::EVERY_COLOR),
    };
    let label = LaneLabel {
        chip,
        name: lane.name,
        typing: lane.typing,
        color,
        icons: &icons,
        side: Screen::note_side(text),
        wait: lane.wait,
    };
    let (label, pictures, more, wait) = draw_lane_number(
        canvas,
        text,
        (rect.x, rect.x + rect.w),
        &label,
        (false, lane.more),
        (rect.y, rect.y + rect.h),
    )?;
    Ok(LaneBoxSpots {
        label,
        pictures: pictures
            .into_iter()
            .filter(|&(_, part)| part != LYRICS_ICON)
            .collect(),
        more,
        wait,
    })
}

/// Whether the lane drawn `lane`th, from 0, has a "⋯" button, in a stage not a box of the grid:
/// a lane of the player's has its menu at a tap on it, but All parts, drawn first when it shows,
/// has no menu, and nothing has one while arranging, where the boxes are moved and not opened.
fn shows_more(shown: &Shown, lane: usize) -> bool {
    shown.arrange.is_none() && !(shown.every && lane == 0)
}

/// How much of a lane's top right its "⋯" button takes, in pixels from the lane's right edge, as
/// [`more_button`] places it: the square, as tall as a label's chip in `text`'s small size, and
/// its inset from the edge.
fn more_button_room(text: &Text) -> f32 {
    let chip_h = text.small().line_height() + LABEL_PAD;
    chip_h + LABEL_PAD
}

/// Where a lane's "⋯" button goes, beside its label's `chip`, in a lane whose right edge is
/// `right`: a square as tall as the chip, [`LABEL_PAD`] in from the top right corner, as the chip
/// is from the top left. Returns the square drawn, and the spot a click finds it in, reaching
/// half the square further left and down so a finger need not land on its few pixels, and up and
/// right to the lane's corner. `None` where the lane is too narrow for it beside the chip.
fn more_button(chip: FRect, right: f32) -> Option<(FRect, FRect)> {
    let pad = LABEL_PAD;
    let side = chip.h;
    let drawn = FRect::new(right - pad - side, chip.y, side, side);
    if drawn.x < chip.x + chip.w + pad {
        return None;
    }
    let reach = side / 2.0;
    let spot = FRect::new(
        drawn.x - reach,
        chip.y - pad,
        side + reach + pad,
        side + reach + pad,
    );
    Some((drawn, spot))
}

/// Draws a lane's "⋯" button filling `rect`: three dots in a light gray on a dark square the notes
/// show through, so it reads over them without hiding them.
/// The ink of a lane's dim hourglass, on a lane that can wait but is not waited on.
const WAIT_DIM: Rgb = (120, 120, 130);

fn draw_more_button(canvas: &mut WindowCanvas, rect: FRect) -> Result<(), sdl3::Error> {
    canvas.set_blend_mode(BlendMode::Blend);
    canvas.set_draw_color(Color::RGBA(12, 12, 16, MORE_BUTTON_ALPHA));
    canvas.fill_rect(rect)?;
    canvas.set_blend_mode(BlendMode::None);
    let mut pen = Shapes::default();
    crate::ui::Glyph::More.draw(&mut pen, rect, MORE_BUTTON_INK);
    pen.draw(canvas)
}

/// Marks a part's picture at `spot` with how it `sound`s, as the Parts panel switches it: a muted
/// part's crossed out in the Mute button's red, edged in the band's dark so it reads over the
/// picture; a soloed part's framed in [`SOLO_COLOR`].
fn draw_sound(canvas: &mut WindowCanvas, spot: FRect, sound: Sound) -> Result<(), sdl3::Error> {
    match sound {
        Sound::Heard | Sound::LeftOut => Ok(()),
        Sound::Muted => {
            let inset = (spot.w * 0.08).round();
            let (l, r) = (spot.x + inset, spot.x + spot.w - inset);
            let (t, b) = (spot.y + inset, spot.y + spot.h - inset);
            let width = (spot.w * 0.12).max(1.5);
            let mut pen = Shapes::default();
            for (color, w) in [((12, 12, 16), width + 2.0), (crate::ui::theme::OFF, width)] {
                pen.stroke(&[FPoint::new(l, t), FPoint::new(r, b)], false, w, color);
                pen.stroke(&[FPoint::new(r, t), FPoint::new(l, b)], false, w, color);
            }
            pen.draw(canvas)
        }
        Sound::Soloed => {
            canvas.set_draw_color(SOLO_COLOR);
            for out in [1.0, 2.0] {
                let side = spot.w + 2.0 * out;
                let frame = FRect::new(spot.x - out, spot.y - out, side, spot.h + 2.0 * out);
                outline_rect(canvas, frame)?;
            }
            Ok(())
        }
    }
}

/// The room a lane's label keeps around its chip, its name and its pictures, in pixels.
const LABEL_PAD: f32 = 4.0;

/// How opaque a lane's "⋯" button's square is, out of 255: less than the label's band, so the
/// notes falling under it still show.
const MORE_BUTTON_ALPHA: u8 = 140;

/// The color of the dots of a lane's "⋯" button.
const MORE_BUTTON_INK: Rgb = (215, 215, 222);

/// How dark the band behind [words over the notes](Chip::Over) is, out of 255: enough to set
/// the words and the pictures off from the notes, little enough that the notes show through it.
/// A lane's own band, behind a short name the player gave it, is 190.
const FAINT_BAND: u8 = 100;

/// Draws `words` in `font` with their top left at `(x, y)` in `ink`, outlined a pixel wide in
/// the dark of a label's band, so they read over notes of any color with little or nothing
/// behind them.
fn draw_outlined(
    canvas: &mut WindowCanvas,
    font: &Text,
    words: &str,
    (x, y): (f32, f32),
    ink: Color,
) -> Result<(), sdl3::Error> {
    let dark = Color::RGB(12, 12, 16);
    for (dx, dy) in [
        (-1.0, -1.0),
        (0.0, -1.0),
        (1.0, -1.0),
        (-1.0, 0.0),
        (1.0, 0.0),
        (-1.0, 1.0),
        (0.0, 1.0),
        (1.0, 1.0),
    ] {
        font.draw(canvas, words, x + dx, y + dy, dark)?;
    }
    font.draw(canvas, words, x, y, ink)
}

/// `name` as it fits in `width` pixels of `font`: whole when it does, else as many of its first
/// characters as fit with an ellipsis after them; empty when not even the ellipsis does.
pub(crate) fn fit_name(font: &Text, name: &str, width: f32) -> String {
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

/// The room between two lanes: darker than the falling area, from its top to the bottom of
/// the keys, so the lanes read apart.
/// The narrowest a white key gets before its lane says it is too narrow, in pixels: below it the
/// keys' names and the notes over them no longer read.
const NARROW_WHITE: f32 = 12.0;

/// What a lane too narrow says, longest first, as message ids: the first that fits its width is
/// drawn, and a `!` when none does.
const TOO_NARROW: [&str; 2] = ["screen-too-narrow-long", "screen-too-narrow-short"];

/// Whether `board`'s white keys are narrower than [`NARROW_WHITE`].
fn too_narrow(board: &Keyboard) -> bool {
    board.white_width() < NARROW_WHITE
}

/// The lanes in `boards` (of `kinds`) that get the "too narrow" warning: key lanes narrower
/// than [`NARROW_WHITE`], leaving out the all-parts side (its lane when `every` is on, and every
/// box of its grid).
fn too_narrow_boards<'a>(
    boards: &'a [Keyboard],
    kinds: &[LaneKind],
    inside: Inside<'_>,
    every: bool,
) -> Vec<&'a Keyboard> {
    if matches!(inside, Inside::Box(_)) {
        return Vec::new();
    }
    let skip = usize::from(every);
    boards
        .iter()
        .zip(kinds)
        .skip(skip)
        .filter(|(board, kind)| kind.keyed() && too_narrow(board))
        .map(|(board, _)| board)
        .collect()
}

/// How each chord is held on each fretted instrument; `None` for a chord with no shape found.
type Fingerings = HashMap<(pm_song::Chord, LaneInstrument), Option<Rc<Fingering>>>;

/// The color a chord's keys are lit in, on its card and on the keys: one color for every key,
/// as a chord diagram marks them, apart from the notes' colors.
const CHORD_KEY: Rgb = crate::color_guide::CHORD_BLUE;

/// Draws a chord's card on `keyboard`'s keys from `top`, `h` tall: a black and white strip of
/// [the keys around the chord](chord_lane::card_keys), each over its key on the keyboard, the
/// black keys over the white as on a keyboard, those of `keys` lit in `key_color`; the whole
/// card darker when `dim`; only what lies between `ceiling` and `floor`, so it slides in at the
/// top of the falling area and out at the keys; with `names`, each pressed key carries its
/// note's letter, as a falling note does, but larger where the card's keys leave room
/// ([`card_letter_scale`]). Where the strip starts, from the left, for the chord's name.
fn draw_chord_card(
    canvas: &mut WindowCanvas,
    keyboard: &Keyboard,
    (top, h): (f32, f32),
    (ceiling, floor): (f32, f32),
    (keys, key_color): (&[u8], &dyn Fn(u8) -> Rgb),
    (dim, names, lit): (bool, bool, bool),
) -> Result<f32, sdl3::Error> {
    let shown = keyboard.range();
    let (first, last) = chord_lane::card_keys(keys);
    let range = KeyRange {
        first: first.max(shown.first),
        last: last.min(shown.last),
    };
    let left = keyboard.span(range.first).map_or(0.0, |span| span.x);
    let tone = |color: Rgb| if dim { shade(color, 0.5) } else { color };
    let mut pen = Shapes::default();
    let mut letters = DebugTexts::default();
    let letter_scale = if names {
        card_letter_scale(keyboard, range, keys, h)
    } else {
        2.0
    };
    for black_pass in [false, true] {
        for key in range.first..=range.last {
            let Some(span) = keyboard.span(key) else {
                continue;
            };
            if span.black != black_pass {
                continue;
            }
            let (rect, base) = if span.black {
                (
                    FRect::new(span.x, top, span.w, h * CARD_BLACK),
                    (20, 20, 24),
                )
            } else {
                (FRect::new(span.x, top, span.w, h), (235, 235, 230))
            };
            let (y0, y1) = (rect.y.max(ceiling), (rect.y + rect.h).min(floor));
            if y1 - y0 < 1.0 {
                continue;
            }
            let rect = FRect::new(rect.x, y0, rect.w, y1 - y0);
            let pressed = keys.contains(&key);
            let fill = tone(if pressed { key_color(key) } else { base });
            // A pressed key of the chord being played is edged as a falling note being played
            // is: in white, twice over where there is room.
            if pressed && lit {
                let lines = if rect.w > 4.0 && rect.h > 4.0 {
                    2.0
                } else {
                    1.0
                };
                pen.framed(rect, fill, view::lit_edge(fill, fill), lines);
            } else {
                pen.framed(rect, fill, tone((60, 60, 66)), 1.0);
            }
            if names && pressed {
                // A white key's letter sits low, below the black keys, which never cover it.
                let color = rgb(text_on(fill));
                queue_label_up_to(&mut letters, note_name(key), rect, color, letter_scale);
            }
        }
    }
    pen.draw(canvas)?;
    letters.draw(canvas)?;
    Ok(left)
}

/// How far down a chord card's black keys reach, as a share of the card's height.
const CARD_BLACK: f32 = 0.6;

/// The largest text scale a chord card's letters take, where its keys leave room for it: a
/// falling note's largest.
const CARD_LETTERS_LARGEST: f32 = view::NOTE_LETTERS_LARGEST;

/// The text scale of the letters on a chord card `h` tall, one for every pressed key of `keys`
/// in `range` so they read as one chord: the largest, up to [`CARD_LETTERS_LARGEST`], at which
/// each pressed key's letter fits it whole, a white key's under the black keys; never under a
/// falling note's least, 2, a key with no room for that keeping its own smaller letter.
fn card_letter_scale(keyboard: &Keyboard, range: KeyRange, keys: &[u8], h: f32) -> f32 {
    keys.iter()
        .filter(|&&key| (range.first..=range.last).contains(&key))
        .filter_map(|&key| keyboard.span(key).map(|span| (key, span)))
        .map(|(key, span)| {
            let room = if span.black {
                CARD_BLACK
            } else {
                1.0 - CARD_BLACK
            };
            label_fit_up_to(note_name(key), span.w, h * room, CARD_LETTERS_LARGEST)
                .map_or(2.0, |fit| fit.scale.max(2.0))
        })
        .fold(CARD_LETTERS_LARGEST, f32::min)
}

/// The room left between a chord's bars and the next chord, in pixels.
const CHORD_GAP: f32 = 4.0;

/// Draws the `names` of a lane's chord cards, each at its place on a dark plate cut at the
/// lane's `right` edge, after every card so a card never covers the name of the one below it.
fn draw_card_names(
    canvas: &mut WindowCanvas,
    text: &Text,
    names: &[(f32, f32, &str)],
    right: f32,
) -> Result<(), sdl3::Error> {
    let small = text.small();
    let name_h = small.line_height() + 2.0;
    canvas.set_blend_mode(BlendMode::Blend);
    for &(x, y, name) in names {
        let w = small.width(name) + 6.0;
        canvas.set_draw_color(Color::RGBA(12, 14, 22, 190));
        canvas.fill_rect(FRect::new(x, y, w.min(right - x), name_h))?;
    }
    canvas.set_blend_mode(BlendMode::None);
    for &(x, y, name) in names {
        small.draw(canvas, name, x + 3.0, y + 1.0, Color::RGB(150, 205, 245))?;
    }
    Ok(())
}

/// A fret card's row: dark, so the fret numbers read in their colors.
const FRET_CARD: Rgb = (28, 32, 44);
/// The widest a fretted lane's strings are apart, in pixels: on a wide lane they keep together
/// in its middle, as a neck does, rather than spread across it.
const STRING_GAP_MOST: f32 = 46.0;
/// How many frets a neck shows, as a chord box does.
const NECK_FRETS: u8 = 4;

/// Where each of `strings` strings lies across a lane from `left` to `right`: evenly apart, at
/// most [`STRING_GAP_MOST`], around the lane's middle.
fn string_xs((left, right): (f32, f32), strings: usize) -> Vec<f32> {
    let gap = ((right - left) / (strings as f32 + 1.0)).min(STRING_GAP_MOST);
    let first = (left + right) / 2.0 - gap * (strings as f32 - 1.0) / 2.0;
    (0..strings).map(|s| first + gap * s as f32).collect()
}

/// How far apart the strings at `xs` are.
fn string_gap(xs: &[f32]) -> f32 {
    match xs {
        [a, b, ..] => b - a,
        _ => STRING_GAP_MOST,
    }
}

/// What sits at the foot of a non-keyed chord lane, in place of its keyboard.
#[derive(Debug, Clone)]
enum ChordFoot {
    /// A fretted instrument's stationary chord-box neck.
    Neck(Neck),
    /// A stationary musical staff showing the currently sounding chord.
    Staff(StaffFoot),
    /// The chord sounding named large, and the next small beside it.
    Names(names_lane::NameFoot),
}

/// What the stationary staff at the foot of a staff chord lane shows.
#[derive(Debug, Clone)]
struct StaffFoot {
    /// Resolved clef for the lane.
    clef: Clef,
    /// The chord sounding's name; `None` before the first chord.
    name: Option<String>,
    /// The sounding chord's noteheads, empty before the first chord.
    notes: Vec<NoteHead>,
    /// Written duration of the sounding chord, if any.
    duration: Option<Duration>,
    /// Whether the chord sounds: on a lane whose parts are all silent, its notes are dimmed.
    sounding: bool,
    /// Whether each notehead carries its note's letter beside it ([`Shown::staff_names`]).
    names: bool,
    /// Whether noteheads are colored by pitch/part/octave (so stems stay neutral gray).
    note_colors: bool,
}

/// The chords over the lyrics named as the shapes held behind a capo, kept until they change.
#[derive(Debug)]
struct HeldMarks {
    /// The chords they were made from.
    of: Vec<ChordMark>,
    capo: LaneCapo,
    /// Whether those are the chart's ([`LyricsView::written`]).
    written: bool,
    held: Rc<Vec<ChordMark>>,
}

/// A capo across a neck.
const CAPO: Rgb = (215, 160, 90);
/// What is said of a capo beside the names of the shapes held.
pub(crate) const CAPO_INK: Color = Color::RGB(215, 175, 120);

/// Where a lane's `capo` is, in words: "Capo 3".
pub(crate) fn capo_at(words: &Catalog, capo: LaneCapo) -> String {
    words
        .msg_with("lanes-capo-at", &[("fret", capo.name().into())])
        .into_owned()
}

/// What a shape held behind a capo sounds as, in words: "sounds F".
pub(crate) fn capo_sounds(words: &Catalog, chord: &str) -> String {
    words
        .msg_with("lanes-capo-sounds", &[("chord", chord.to_owned().into())])
        .into_owned()
}

/// What the neck of a lane drawn as a fretted instrument shows: the chord sounding's shape.
#[derive(Debug, Clone)]
struct Neck {
    /// The instrument's strings.
    tuning: &'static Tuning,
    /// The chord sounding's name, behind a capo its shape's; `None` before the first chord.
    name: Option<String>,
    /// The lane's capo, drawn in the nut's place.
    capo: LaneCapo,
    /// Behind a capo, the name of what the shape sounds as.
    sounds: Option<String>,
    /// How the chord sounding is held; `None` before the first chord, or with no shape found.
    fingering: Option<Rc<Fingering>>,
    /// The color each string is lit in, by the note it sounds; `None` for a string left out.
    colors: Vec<Option<Rgb>>,
    /// Whether the chord sounds: on a lane whose parts are all silent, its shape is dimmed.
    sounding: bool,
    /// Whether each dot and ring carries its note's letter ([`Shown::neck_names`]).
    names: bool,
}

/// Draws a lane's neck where its keys would be, from `y`, `h` tall, across `keyboard`'s edges:
/// [`NECK_FRETS`] frets of the strings falling above, as a chord box draws them, the nut at the
/// top where the shape fits there and the first fret's number beside it where not; the chord
/// sounding's frets dotted in their strings' colors, a string left out marked `x` over the nut
/// and an open one with a ring; with [`Neck::names`], each dot and ring carries its note's letter
/// where it has room, the rings grown to a dot's size for it; the chord's name left of the
/// frets, where there is room. Behind a [capo](Neck::capo) the frets are counted from it: it is
/// drawn in the nut's place, its fret said beside it, and what the shape sounds as right of the
/// frets.
fn draw_neck(
    canvas: &mut WindowCanvas,
    (text, words): (&Text, &Catalog),
    keyboard: &Keyboard,
    (y, h): (f32, f32),
    neck: &Neck,
) -> Result<(), sdl3::Error> {
    const BACK: Rgb = (18, 18, 24);
    let small = text.small();
    let (left, right) = keyboard.edges();
    let xs = string_xs((left, right), neck.tuning.strings.len());
    let gap = string_gap(&xs);
    let mut pen = Shapes::default();
    pen.rect(FRect::new(left, y, right - left, h), BACK);
    let marks_h = neck_marks_h(h, gap, small.line_height(), neck.names);
    let nut_y = y + marks_h + 3.0;
    let fret_h = neck_fret_h(h, marks_h);
    let board_h = fret_h * f32::from(NECK_FRETS);
    let (board_left, board_w) = (xs[0] - gap * 0.3, xs[xs.len() - 1] - xs[0] + gap * 0.6);
    pen.rect(
        FRect::new(board_left, nut_y, board_w, board_h),
        (62, 46, 34),
    );
    let first = neck
        .fingering
        .as_ref()
        .map_or(1, |f| f.first_fret(NECK_FRETS));
    for fret in 0..=NECK_FRETS {
        let fy = nut_y + fret_h * f32::from(fret);
        let (thick, color) = if fret == 0 && first == 1 {
            if neck.capo.is_on() {
                // Drawn last, over the strings it holds down.
                continue;
            }
            (4.0, (230, 225, 210))
        } else {
            (2.0, (150, 150, 160))
        };
        pen.rect(
            FRect::new(board_left, fy - thick / 2.0, board_w, thick),
            color,
        );
    }
    for &x in &xs {
        pen.rect(FRect::new(x - 0.75, nut_y, 1.5, board_h), (205, 200, 190));
    }
    if neck.capo.is_on() && first == 1 {
        let bar = FRect::new(board_left - 3.0, nut_y - 4.0, board_w + 6.0, 8.0);
        pen.rounded(bar, 4.0, CAPO);
    }
    let mut crosses: Vec<f32> = Vec::new();
    let mut letters = DebugTexts::default();
    if let Some(fingering) = &neck.fingering {
        let notes: Vec<Option<u8>> = fingering.notes(neck.tuning).collect();
        let r = neck_dot_r(gap, fret_h);
        let letter = |s: usize| {
            notes
                .get(s)
                .copied()
                .flatten()
                .filter(|_| neck.names)
                .map(note_name)
        };
        let tone = |color: Rgb| {
            if neck.sounding {
                color
            } else {
                shade(color, 0.5)
            }
        };
        for (s, (&x, fret)) in xs.iter().zip(&fingering.frets).enumerate() {
            let color = tone(neck.colors.get(s).copied().flatten().unwrap_or(CHORD_KEY));
            match fret {
                None => crosses.push(x),
                Some(0) => {
                    // With names, a ring nearly as big as a dot, its letter inside in its own
                    // color.
                    let ring = if neck.names {
                        (r * OPEN_RING).min(marks_h / 2.0 - 1.0)
                    } else {
                        (marks_h * 0.4).min(r)
                    };
                    let (cy, inner) = (y + 1.0 + marks_h / 2.0, (ring - 1.5).max(0.5));
                    pen.circle((x, cy), ring, color);
                    pen.circle((x, cy), inner, BACK);
                    if let Some(name) = letter(s) {
                        let place = dot_label(name, (x, cy), inner);
                        queue_label(&mut letters, name, place, rgb(color));
                    }
                }
                Some(fret) => {
                    let row = fret.saturating_sub(first);
                    if row < NECK_FRETS {
                        let cy = nut_y + fret_h * (f32::from(row) + 0.5);
                        pen.circle((x, cy), r, color);
                        if let Some(name) = letter(s) {
                            let ink = rgb(text_on(color));
                            queue_label(&mut letters, name, dot_label(name, (x, cy), r), ink);
                        }
                    }
                }
            }
        }
    }
    pen.draw(canvas)?;
    letters.draw(canvas)?;
    let w = small.width("x");
    // In the middle of the row over the nut, level with the rings, when the row is taller.
    let cross_y = y + 1.0 + ((marks_h - small.line_height()) / 2.0).max(0.0);
    for x in crosses {
        small.draw(canvas, "x", x - w / 2.0, cross_y, Color::RGB(150, 150, 160))?;
    }
    if first > 1 {
        let label = format!("{first}fr");
        let w = small.width(&label);
        let x = (board_left - w - 4.0).max(left + 2.0);
        let ly = nut_y + (fret_h - small.line_height()) / 2.0;
        small.draw(canvas, &label, x, ly, Color::RGB(200, 200, 210))?;
    }
    // The capo's fret beside it, in words where there is room, else its number alone.
    if neck.capo.is_on() {
        let said = [capo_at(words, neck.capo), neck.capo.name().to_owned()];
        let room = board_left - 7.0 - (left + 2.0);
        if let Some(said) = said.iter().find(|s| small.width(s) <= room) {
            let x = board_left - 7.0 - small.width(said);
            let cy = (nut_y - small.line_height() + 2.0).max(y);
            small.draw(canvas, said, x, cy, CAPO_INK)?;
        }
    }
    // The chord's name, under the first fret's number, at the lane's left.
    if let Some(name) = &neck.name {
        let w = small.width(name);
        let ny = nut_y + fret_h * 2.0;
        if let Some(sounds) = &neck.sounds {
            // What it sounds as, level with the name in the room right of the frets: in words, or
            // in short on a narrow lane.
            let said = [
                capo_sounds(words, sounds),
                format!("= {sounds}"),
                sounds.clone(),
            ];
            let x = board_left + board_w + 7.0;
            if let Some(said) = said.iter().find(|s| x + small.width(s) <= right - 2.0)
                && ny + small.line_height() <= y + h
            {
                small.draw(canvas, said, x, ny, CAPO_INK)?;
            }
        }
        if left + 6.0 + w <= board_left - 4.0 && ny + small.line_height() <= y + h {
            small.draw(canvas, name, left + 6.0, ny, Color::RGB(150, 205, 245))?;
        }
    }
    Ok(())
}

/// Draws a staff chord lane's stationary foot staff where its keys would be, from `y`, `h` tall,
/// across `keyboard`'s edges: five lines, clef, the currently sounding chord's noteheads (dimmed
/// when silent), optional note letters, and the chord's name left of the staff where there is room.
fn draw_staff_foot(
    canvas: &mut WindowCanvas,
    text: &Text,
    keyboard: &Keyboard,
    (y, h): (f32, f32),
    staff: &StaffFoot,
) -> Result<(), sdl3::Error> {
    const BACK: Rgb = (18, 18, 24);
    let small = text.small();
    let (left, right) = keyboard.edges();
    let lane_w = right - left;
    let mut pen = Shapes::default();
    pen.rect(FRect::new(left, y, lane_w, h), BACK);

    let pad_y = (h * 0.08).clamp(4.0, 12.0);
    let staff_w = (lane_w - 16.0).clamp(60.0, 320.0).min(lane_w);
    let staff_left = left + (lane_w - staff_w) * 0.5;
    let inner = FRect::new(staff_left, y + pad_y, staff_w, (h - 2.0 * pad_y).max(12.0));

    let step_min = staff
        .notes
        .iter()
        .map(|n| n.pitch.staff_step(staff.clef))
        .min()
        .unwrap_or(0);
    let step_max = staff
        .notes
        .iter()
        .map(|n| n.pitch.staff_step(staff.clef))
        .max()
        .unwrap_or(8);
    let metrics = StaffMetrics::from_rect(inner, step_min, step_max);
    let style = StaffStyle {
        line_color: (115, 122, 140),
        ledger_color: (155, 162, 180),
        clef_color: (205, 210, 224),
        accidental_color: None,
        stem_color: staff.note_colors.then_some((205, 210, 224)),
    };

    pm_staff::draw_staff_lines(
        &mut pen,
        &metrics,
        inner.x,
        inner.x + inner.w,
        style.line_color,
    );
    let clef_w = metrics.clef_width();
    pm_staff::draw_clef(
        &mut pen,
        &metrics,
        staff.clef,
        inner.x + clef_w * 0.52,
        style.clef_color,
    );

    let notes: Vec<NoteHead> = staff
        .notes
        .iter()
        .map(|n| NoteHead {
            color: if staff.sounding {
                n.color
            } else {
                shade(n.color, 0.5)
            },
            ..n.clone()
        })
        .collect();
    let cluster_cx = (inner.x + clef_w + inner.x + inner.w) * 0.5;
    let cluster = ClusterLayout::layout_with_duration(
        &metrics,
        staff.clef,
        cluster_cx,
        &notes,
        staff.duration,
    );
    pm_staff::draw_cluster(&mut pen, &metrics, &cluster, &style);
    pen.draw(canvas)?;

    if staff.names && !notes.is_empty() {
        pm_staff::draw_cluster_labels(canvas, small, &metrics, &cluster, inner)?;
    }
    if let Some(name) = &staff.name {
        let w = small.width(name);
        let ny = y + (h - small.line_height()) * 0.5;
        if left + 6.0 + w <= staff_left - 6.0 && ny + small.line_height() <= y + h {
            small.draw(canvas, name, left + 6.0, ny, Color::RGB(150, 205, 245))?;
        }
    }
    Ok(())
}

/// How thick the edge of an open string's hollow bar is, in pixels: as thick as the rim of its
/// ring on the neck.
const HOLLOW_EDGE: f32 = 1.5;

/// Draws `bar` in `color` as an open string's: its [`hollow_edges`], or filled when it is too
/// narrow to show a hollow.
fn hollow_bar(pen: &mut Shapes, bar: FRect, color: Rgb) {
    match hollow_edges(bar) {
        Some(edges) => edges.into_iter().for_each(|edge| pen.rect(edge, color)),
        None => pen.rect(bar, color),
    }
}

/// The four edges of `bar`, [`HOLLOW_EDGE`] thick, sides full height and ends between them, so
/// nothing is drawn twice; `None` when the bar is too narrow or short for a hollow to show.
fn hollow_edges(bar: FRect) -> Option<[FRect; 4]> {
    let e = HOLLOW_EDGE;
    if bar.w <= 3.0 * e || bar.h <= 3.0 * e {
        return None;
    }
    let inner_w = bar.w - 2.0 * e;
    Some([
        FRect::new(bar.x, bar.y, e, bar.h),
        FRect::new(bar.x + bar.w - e, bar.y, e, bar.h),
        FRect::new(bar.x + e, bar.y, inner_w, e),
        FRect::new(bar.x + e, bar.y + bar.h - e, inner_w, e),
    ])
}

/// How tall the row over a neck's nut is, for the `x` and the rings, on a neck `h` tall whose
/// strings are `gap` apart, with text lines `line_h` tall: as tall as a line, at most; with
/// `names`, tall enough for an open string's ring ([`OPEN_RING`] of a fretted dot) to hold its
/// letter, but never more than [`NECK_MARKS_MOST`] of the neck.
fn neck_marks_h(h: f32, gap: f32, line_h: f32, names: bool) -> f32 {
    let plain = (h * 0.22).clamp(8.0, line_h);
    if !names {
        return plain;
    }
    let ring = 2.0 * OPEN_RING * neck_dot_r(gap, neck_fret_h(h, plain)) + 2.0;
    plain.max(ring.min(h * NECK_MARKS_MOST))
}

/// An open string's ring, with note names, against a fretted dot: a little smaller, so the
/// dots stay what the eye goes to, but big enough for a letter inside its rim.
const OPEN_RING: f32 = 0.85;

/// The most of a neck's height the row over its nut takes, so the frets keep the rest.
const NECK_MARKS_MOST: f32 = 0.3;

/// How tall each fret of a neck `h` tall is, below a row `marks_h` tall over its nut.
fn neck_fret_h(h: f32, marks_h: f32) -> f32 {
    ((h - marks_h - 7.0) / f32::from(NECK_FRETS)).max(1.0)
}

/// The radius of a fretted dot, on strings `gap` apart and frets `fret_h` tall.
fn neck_dot_r(gap: f32, fret_h: f32) -> f32 {
    (gap * 0.3).min(fret_h * 0.38).max(2.0)
}

/// The box to give [`queue_label`] for `text` on a dot centered at `center`, `r` in radius: the
/// square inside the circle, moved so the letters [`queue_label`] sets at its foot sit at the
/// dot's middle. A dot too small for them gets the square as it is, which drops them.
fn dot_label(text: &str, (cx, cy): (f32, f32), r: f32) -> FRect {
    let side = r * std::f32::consts::SQRT_2;
    let square = FRect::new(cx - side / 2.0, cy - side / 2.0, side, side);
    let Some(letters) = label_box(text, square) else {
        return square;
    };
    let middle = letters.y + letters.h / 2.0;
    FRect::new(square.x, square.y + cy - middle, side, side)
}

/// How long a chord lasts, on a lane of chords: a thin bar in its `key_color` up from each of
/// its `keys`, from `top`, the card's top edge, to `end_y`, where the chord ends, cut to the
/// falling area: the diagram is the foot of a held note per key. Darker when `dim`; edged in
/// white when `lit`, while the chord is played.
fn draw_chord_length(
    canvas: &mut WindowCanvas,
    frame: &Frame,
    key_color: &dyn Fn(u8) -> Rgb,
    keys: &[u8],
    (end_y, top): (f32, f32),
    (dim, lit): (bool, bool),
) -> Result<(), sdl3::Error> {
    // A gap under the next chord, so one chord's bars do not run into the next one's card.
    let (y0, y1) = ((end_y + CHORD_GAP).max(frame.top), top.min(frame.hit_y));
    if y1 - y0 < 1.0 {
        return Ok(());
    }
    let mut pen = Shapes::default();
    for &key in keys {
        let Some(span) = frame.keyboard.span(key) else {
            continue;
        };
        let color = if dim {
            shade(key_color(key), 0.5)
        } else {
            key_color(key)
        };
        let w = (span.w * 0.45).max(2.0);
        let bar = FRect::new(span.x + (span.w - w) / 2.0, y0, w, y1 - y0);
        pen.rect(bar, color);
        if lit {
            view::lit_edges(bar)
                .into_iter()
                .for_each(|e| pen.rect(e, view::LIT));
        }
    }
    pen.draw(canvas)
}

/// What a lane of chords with no chords to show says, longest first.
const NO_CHORDS: [&str; 2] = ["screen-no-chords-long", "screen-no-chords-short"];

/// Warns across the top of a lane, under its number: an amber band with the longest of
/// `messages` that fits, such as [`TOO_NARROW`].
fn draw_lane_notice(
    canvas: &mut WindowCanvas,
    text: &Text,
    words: &Catalog,
    board: &Keyboard,
    top: f32,
    messages: &[&str],
) -> Result<(), sdl3::Error> {
    let (left, right) = board.edges();
    let small = text.small();
    let pad = 4.0;
    let width = right - left;
    let Some(message) = messages
        .iter()
        .map(|id| words.msg(id).into_owned())
        .chain(["!".to_owned()])
        .find(|m| small.width(m) + 2.0 * pad <= width)
    else {
        return Ok(());
    };
    // Below the lane's number chip, which is a line and two pads tall from `top + pad`.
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

/// How thick the frame around the cursor part's lane is, in pixels: it sits in the gap beside
/// the lane, [`Screen::LANE_GAP`] wide, so it covers no key.
const LANE_FRAME: f32 = 3.0;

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
        outline_rect(
            canvas,
            FRect::new(rect.x + i, rect.y + i, rect.w - 2.0 * i, rect.h - 2.0 * i),
        )?;
    }
    Ok(())
}

/// The color of the frame around a lane of [a row of lanes](Shown::grid): quiet, as
/// it is drawn around every lane, but brighter than the line between two lanes.
const ROW_LANE_FRAME: Color = Color::RGB(124, 124, 142);

/// How thick that frame is, in pixels.
const ROW_LANE_FRAME_WIDTH: f32 = 2.0;

/// How thick the frame around [the every lane](Shown::every) is beside the others, in pixels:
/// thinner than the cursor's, and in the every lane's own color.
const EVERY_FRAME: f32 = 2.0;

/// Behind the notes of the area showing every part: [the every lane](Shown::every), and each
/// box of [the grid](Shown::every_grid). A shade lighter than the stage, enough to read as its
/// own area without lifting the notes off it, and warmed toward the accent as
/// [`Screen::EVERY_STAGE`] is, where the Stage's lanes are a cool dark: All parts never passes for
/// the Stage.
const EVERY_BACK: Rgb = (37, 34, 27);

/// Frames `board`'s lane, from `top` down to `bottom`, the line its notes reach, just outside its
/// edges, `thickness` pixels in `color`: the lane of the part under the parts list's cursor, or
/// the every lane.
fn draw_lane_frame(
    canvas: &mut WindowCanvas,
    board: &Keyboard,
    (top, bottom): (f32, f32),
    (color, thickness): (Color, f32),
) -> Result<(), sdl3::Error> {
    let (left, right) = board.edges();
    canvas.set_draw_color(color);
    for i in 0..thickness as i32 {
        let i = i as f32 + 1.0;
        outline_rect(
            canvas,
            FRect::new(
                left - i,
                top + i - 1.0,
                right - left + 2.0 * i,
                bottom - top - 2.0 * (i - 1.0),
            ),
        )?;
    }
    Ok(())
}

fn draw_lane_gap(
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

/// How much of the falling area's height the glow over a key awaited rises.
const AWAITED_GLOW_SHARE: f32 = 0.3;

/// The glow's alpha at the keys, at the pulse's low and its high.
const AWAITED_GLOW_ALPHA: (f32, f32) = (110.0, 210.0);

/// The bands the glow fades in.
const AWAITED_GLOW_BANDS: usize = 40;

/// How far toward white the glow over the keys still awaited goes once some of the chord is
/// struck.
const AWAITED_GLOW_LIGHTER: f32 = 0.5;

/// The glow over a key held that is a wrong note, while the song waits.
const WRONG_GLOW: Rgb = (235, 60, 50);

/// Draws a glow in `color` rising from each of `keys` on `keyboard`, `tall` up from `hit_y`, its
/// alpha `peak` at the keys and fading away up the stage. The canvas blends.
fn glow(
    canvas: &mut WindowCanvas,
    keyboard: &Keyboard,
    (keys, (r, g, b), peak): (u128, Rgb, f32),
    (tall, hit_y): (f32, f32),
) -> Result<(), sdl3::Error> {
    if keys == 0 {
        return Ok(());
    }
    let band = tall / AWAITED_GLOW_BANDS as f32;
    let range = keyboard.range();
    for key in range.first..=range.last {
        if keys & (1u128 << key) == 0 {
            continue;
        }
        let Some(span) = keyboard.span(key) else {
            continue;
        };
        let pad = (span.w * 0.4).max(3.0);
        for i in 0..AWAITED_GLOW_BANDS {
            // Strongest at the keys, fading away up the stage.
            let fade = 1.0 - i as f32 / AWAITED_GLOW_BANDS as f32;
            let alpha = (peak * fade * fade).round() as u8;
            canvas.set_draw_color(Color::RGBA(r, g, b, alpha));
            let y = hit_y - band * (i + 1) as f32;
            canvas.fill_rect(FRect::new(span.x - pad, y, span.w + 2.0 * pad, band))?;
        }
    }
    Ok(())
}

/// Where the mark of a key awaited goes on the key `span`, of keys standing `h` tall from `y`: its
/// center and radius, and the key's unlit fill. On a white key it stands above the key's name, where
/// a held key's bar is, in the part of the key no black key covers (on keys too short for that,
/// in the middle of that part, over the name); on a black key, in its upper half, above its name.
fn awaited_spot(span: KeySpan, (y, h): (f32, f32)) -> ((f32, f32, f32), Rgb) {
    let cx = span.x + span.w / 2.0;
    if span.black {
        let tall = h * 0.62;
        let radius = (span.w * 0.38).min(tall * 0.2).max(2.0);
        ((cx, y + tall * 0.3, radius), view::BLACK_KEY)
    } else {
        let open = (y + h * 0.62, h * 0.38);
        let radius = (span.w * 0.3).min(h * 0.12).max(2.0);
        let room = open.1 - HELD_LABEL_ROOM;
        let spot = if room >= 2.0 * radius + 4.0 {
            (cx, open.0 + room / 2.0, radius)
        } else {
            (cx, open.0 + open.1 / 2.0, radius.min(open.1 * 0.4))
        };
        (spot, view::WHITE_KEY)
    }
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
    let mut pen = Shapes::default();
    held_mark_shapes(&mut pen, key, fill);
    pen.draw(canvas)
}

/// Adds to `pen` what [`draw_held`] draws.
fn held_mark_shapes(pen: &mut Shapes, key: FRect, fill: Rgb) {
    let mark = held_mark(fill);
    let edge = (key.w * 0.12).clamp(2.0, 4.0);
    let inner = FRect::new(key.x + 1.0, key.y + 1.0, key.w - 2.0, key.h - 2.0);
    for i in 0..edge as i32 {
        let i = i as f32;
        pen.outline(
            FRect::new(
                inner.x + i,
                inner.y + i,
                inner.w - 2.0 * i,
                inner.h - 2.0 * i,
            ),
            mark,
        );
    }
    // Above the key's name, which stays readable.
    let bar_h = (key.h * 0.07).clamp(5.0, 12.0);
    let bar = FRect::new(
        inner.x + edge + 1.0,
        inner.y + inner.h - edge - HELD_LABEL_ROOM - bar_h,
        (inner.w - 2.0 * edge - 2.0).max(1.0),
        bar_h,
    );
    pen.rect(bar, mark);
}

/// Faint lines between the drum tracks, over the falling area.
fn draw_track_guides(
    canvas: &mut WindowCanvas,
    strip: DrumStrip,
    (top, hit_y): (f32, f32),
    fill: bool,
) -> Result<(), sdl3::Error> {
    if fill {
        canvas.set_draw_color(Color::RGB(24, 24, 32));
        canvas.fill_rect(FRect::new(strip.x, top, strip.width(), hit_y - top))?;
    }
    canvas.set_draw_color(Color::RGB(44, 44, 56));
    for slot in 1..strip.slots() {
        // Brighter between two drums than between two sounds of one.
        let between_drums = strip.slot_track(slot) != strip.slot_track(slot - 1);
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

/// Draws the rule dividing [the every lane](Shown::every) from the player's own lanes, down
/// the gap between `every`'s keys and `beside`'s. A gap too narrow for the rule is left as it is.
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
/// lane's, and the grid's.
const DIVIDER_COLOR: Color = Color::RGB(140, 140, 160);

/// How thick the drum strip's divider rule is, in pixels.
const DIVIDER_W: f32 = 2.0;

/// Whether `part` is silent as switched: muted, or not soloed while another part is. `None`, the
/// notes in no part, is never muted and is silent during any solo, as the player has it.
fn silent(part: Option<usize>, shown: Shown) -> bool {
    let on = |of: &[bool]| part.and_then(|p| of.get(p).copied()).unwrap_or(false);
    on(shown.muted) || shown.solo.contains(&true) && !on(shown.solo)
}

/// What the drum pads show: the tracks lit by a hit, the drum keys held on a MIDI instrument, the
/// tracks silent and the tracks soloed.
struct Pads<'a> {
    lit: &'a Lit,
    held: u128,
    muted: [bool; DrumTrack::ALL.len()],
    solo: [bool; DrumTrack::ALL.len()],
    /// Whether the tracks' colors are softened, as their hits are.
    soft: bool,
}

/// [The grid's row of drum pads](Screen::pads_strip) across `row`: a band one line of text tall, a
/// pad per drum, each in a dark shade of its own color until a hit lights it. A pad says which
/// drum it is by its name, where the name reads across it at [`PAD_NAME`] of its size or
/// better, and by the drum's picture where it does not. A silenced drum's pad is darker still,
/// and a soloed one is framed in the parts list's Solo color.
fn draw_pads_band(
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
    let scale = shrink_to_fit(widest, strip.track_w - 8.0);
    let named = scale >= PAD_NAME;
    // The drum keys held on a MIDI instrument's drum channel.
    let mut held_slots = [false; view::DrumSound::ALL.len()];
    for key in (0..128u8).filter(|key| pads.held & (1u128 << key) != 0) {
        held_slots[strip.slot_of_key(key)] = true;
    }
    for (slot, held) in held_slots.into_iter().enumerate().take(strip.slots()) {
        let track = strip.slot_track(slot);
        let rect = FRect::new(strip.slot_x(slot), row.y, strip.track_w, row.h);
        let muted = pads.muted[track as usize];
        let color = crate::color::soften(strip.slot_color(slot), pads.soft);
        // Unlit, the pad is its drum's own color held right down, so the row still reads as the
        // kit laid out in order; a hit lights it in the color the tracks use.
        let fill = pads.lit.tracks[slot].unwrap_or(shade(color, if muted { 0.12 } else { 0.22 }));
        canvas.set_draw_color(rgb(fill));
        canvas.fill_rect(rect)?;
        canvas.set_draw_color(Color::RGB(20, 20, 26));
        outline_rect(canvas, rect)?;
        let ink = match (pads.lit.tracks[slot], muted) {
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
            pictures::draw(canvas, room, track, ink, fill)?;
        }
        if held {
            draw_held(canvas, rect, fill)?;
        }
        if pads.solo[track as usize] {
            canvas.set_draw_color(SOLO_COLOR);
            for inset in [1.0, 2.0] {
                let w = rect.w - 2.0 * inset;
                let frame = FRect::new(rect.x + inset, rect.y + inset, w, rect.h - 2.0 * inset);
                outline_rect(canvas, frame)?;
            }
        }
    }
    Ok(())
}

/// The least of its size a name may be drawn at in [the grid's row of drum pads](Screen::pads_strip)
/// before the pads show the drums' pictures instead.
const PAD_NAME: f32 = 0.8;

/// The drum tracks' pads under the line notes reach, each labeled with its drum and lit in the
/// color of a hit; a silent track's pad is dark, its stripe and picture dimmed, and a soloed one is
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
    // The tracks of the drum keys held on a MIDI instrument's drum channel.
    let mut held_slots = [false; view::DrumSound::ALL.len()];
    for key in (0..128u8).filter(|key| pads.held & (1u128 << key) != 0) {
        held_slots[strip.slot_of_key(key)] = true;
    }
    for (slot, held) in held_slots.into_iter().enumerate().take(strip.slots()) {
        let track = strip.slot_track(slot);
        let rect = FRect::new(strip.slot_x(slot), y, strip.track_w, h);
        let muted = pads.muted[track as usize];
        let lit = pads.lit.tracks[slot];
        let fill = lit.unwrap_or(if muted { (26, 26, 32) } else { (48, 48, 58) });
        let color = crate::color::soften(strip.slot_color(slot), pads.soft);
        let stripe = if muted { shade(color, 0.35) } else { color };
        canvas.set_draw_color(rgb(fill));
        canvas.fill_rect(rect)?;
        canvas.set_draw_color(Color::RGB(20, 20, 26));
        outline_rect(canvas, rect)?;
        // A stripe of the track's color along the top, so an unlit pad still says which it is.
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
            // Turned to read upward, centered across the track, ending above the pad's foot.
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
        // The drum's picture between the stripe and the name: in the track's color on an unlit
        // pad, lighter than the hit's color on a lit one.
        let (picture, ink) = match lit {
            Some(fill) => (tint(fill, 0.55), shade(fill, 0.3)),
            None => (stripe, (20, 20, 26)),
        };
        let room = FRect::new(rect.x + 4.0, y + 8.0, rect.w - 8.0, label_y - y - 12.0);
        pictures::draw(canvas, room, track, picture, ink)?;
        if held {
            draw_held(canvas, rect, fill)?;
        }
        if pads.solo[track as usize] {
            canvas.set_draw_color(SOLO_COLOR);
            for inset in [1.0, 2.0, 3.0] {
                let w = rect.w - 2.0 * inset;
                let frame = FRect::new(rect.x + inset, rect.y + inset, w, rect.h - 2.0 * inset);
                outline_rect(canvas, frame)?;
            }
        }
    }
    Ok(())
}

/// The scale the pads' names are drawn turned sideways at, when `strip`'s tracks would shrink the
/// widest of them below [`SIDEWAYS_BELOW`] its size across and the font can turn; `None` draws
/// them across. Turned, every name takes one scale, so the longest fits in at most half a pad
/// `pad_h` high and a line fits across the track.
fn sideways_labels(small: &Text, words: &Catalog, strip: DrumStrip, pad_h: f32) -> Option<f32> {
    let track_w = strip.track_w;
    let widest = (0..strip.slots())
        .map(|slot| small.width(&strip.slot_name(slot, words)))
        .fold(0.0, f32::max);
    let across = shrink_to_fit(widest, track_w - 4.0);
    if across >= SIDEWAYS_BELOW || !small.turns() {
        return None;
    }
    let along = shrink_to_fit(widest, pad_h * 0.5);
    let thick = shrink_to_fit(small.line_height(), track_w - 4.0);
    Some(along.min(thick))
}

/// How far a pad's name may shrink across its track before it is turned sideways instead.
const SIDEWAYS_BELOW: f32 = 0.8;

/// How much lines `widest` pixels wide are shrunk to fit `room`: never grown.
fn shrink_to_fit(widest: f32, room: f32) -> f32 {
    if widest > room && widest > 0.0 {
        (room / widest).max(0.1)
    } else {
        1.0
    }
}

/// Auto-fit's next change of keys on a lane, falling with the notes toward the keyboard: a line
/// across the lane at the moment it comes, the keys it drops shaded from the top down to it, and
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

/// The ends of `frame`'s lane that `change` moves, as [`draw_fit_change`] marks them: the way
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

/// The color of the loop's A and B marks, on the falling notes and on a staff lane.
pub(crate) const LOOP_MARK: Rgb = (255, 220, 120);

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
        let (r, g, b) = LOOP_MARK;
        canvas.set_draw_color(Color::RGB(r, g, b));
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
    /// Where a simplified lane's notes are struck again: each list's `(key, moment)`, marked
    /// across the note that lasts through them.
    ticks: Vec<Vec<(u8, u64)>>,
}

impl Falling {
    /// `lists` empty lists.
    fn new(lists: usize) -> Self {
        Self {
            notes: vec![Vec::new(); lists],
            starts: vec![Vec::new(); lists],
            ticks: vec![Vec::new(); lists],
        }
    }

    /// Adds `note`, which starts a run or not by `starts`, to the list `list`.
    fn push(&mut self, list: usize, note: Note, starts: bool) {
        self.notes[list].push(note);
        self.starts[list].push(starts);
    }

    /// Marks key `key` struck again at `time_us` in the list `list`.
    fn tick(&mut self, list: usize, key: u8, time_us: u64) {
        self.ticks[list].push((key, time_us));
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
        /// [`Screen::sort_notes`] with the kinds of `shown`'s lanes.
        fn sort_notes_of(&self, shown: Shown, now_us: u64) -> [Falling; 2] {
            let kinds = self.lane_kinds(&shown);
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
            muted_tracks: [false; DrumTrack::ALL.len()],
            names: true,
            repeated_names: true,
            chord_labels: &[],
            corner_clear: 0.0,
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
            bend: pm_song::Bend::NONE,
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
    fn the_hit_lines_dashes_stay_inside_the_lane() {
        let dashes: Vec<(f32, f32)> = hit_line_dashes(100.0, 155.0).collect();
        let (dash, gap) = HIT_LINE_DASH;
        assert_eq!(dashes[0], (100.0, dash));
        assert_eq!(dashes[1].0, 100.0 + dash + gap, "a gap between two dashes");
        for &(x, w) in &dashes {
            assert!(x >= 100.0 && x + w <= 155.0, "{x} + {w} leaves the lane");
        }
        assert!(
            dashes.last().unwrap().1 < dash,
            "the last dash is cut to the right edge"
        );
        assert_eq!(
            hit_line_dashes(100.0, 100.0).count(),
            0,
            "a lane of no width has no line"
        );
    }

    #[test]
    fn the_hit_line_leaves_the_boxes_of_the_grid_alone() {
        let screen = Screen::default();
        // A 3 s lookahead and 650 of fall: the 250 ms gap is 50 of it.
        let fall = (0.0, 650.0);
        assert_eq!(screen.line_y(true, Inside::Stage, fall), 600.0);
        assert_eq!(screen.line_y(true, Inside::Row, fall), 600.0);
        assert_eq!(screen.line_y(false, Inside::Stage, fall), 650.0);
        let label = LaneLabel {
            chip: Chip::Words("Keys".to_string()),
            name: "",
            typing: false,
            color: Screen::EVERY_COLOR,
            icons: &[],
            side: 10.0,
            wait: None,
        };
        assert_eq!(
            screen.line_y(true, Inside::Box(&label), fall),
            650.0,
            "a box of the grid keeps its notes falling to its keys"
        );
    }

    #[test]
    fn a_lane_is_found_where_it_was_drawn_after_its_box_moves() {
        let screen = Screen::default();
        // Lane A on the left half, from its label to the foot of its keys; then a box's stage,
        // drawn in its own pixels, puts lane C there and is moved to where the box stands.
        screen
            .lane_areas
            .borrow_mut()
            .push((FRect::new(0.0, 0.0, 100.0, 300.0), 0));
        let kept = screen.spots_kept();
        screen
            .lane_areas
            .borrow_mut()
            .push((FRect::new(0.0, 0.0, 100.0, 300.0), 2));
        screen.move_spots(kept, (100.0, 0.0));
        assert_eq!(screen.lane_area_hit(50.0, 290.0), Some(0), "over A's keys");
        assert_eq!(
            screen.lane_area_hit(150.0, 10.0),
            Some(2),
            "C, where its box went"
        );
        assert_eq!(screen.lane_area_hit(250.0, 10.0), None, "off every lane");
    }

    #[test]
    fn a_lane_s_more_button_stands_at_its_top_right_beside_the_chip() {
        let chip = FRect::new(4.0, 4.0, 20.0, 18.0);
        let (drawn, spot) = more_button(chip, 200.0).expect("room for it");
        assert_eq!(
            drawn,
            FRect::new(178.0, 4.0, 18.0, 18.0),
            "as tall as the chip"
        );
        assert!(
            spot.x < drawn.x && spot.y < drawn.y,
            "it reaches past what is drawn"
        );
        assert_eq!(spot.x + spot.w, 200.0, "to the lane's right edge");
        assert!(
            more_button(chip, 40.0).is_none(),
            "a lane too narrow for it beside the chip has none"
        );
    }

    #[test]
    fn a_lane_s_corner_is_kept_clear_as_far_as_its_more_button_reaches() {
        let text = Text::debug();
        let chip_h = text.small().line_height() + LABEL_PAD;
        let chip = FRect::new(LABEL_PAD, LABEL_PAD, 20.0, chip_h);
        let (drawn, _) = more_button(chip, 300.0).expect("room for it");
        assert_eq!(
            300.0 - more_button_room(&text),
            drawn.x,
            "the room kept is the button and its inset"
        );
    }

    #[test]
    fn a_lane_s_more_button_is_found_where_its_box_moved() {
        let screen = Screen::default();
        screen
            .lane_more
            .borrow_mut()
            .push((FRect::new(80.0, 0.0, 20.0, 20.0), 0));
        let kept = screen.spots_kept();
        screen
            .lane_more
            .borrow_mut()
            .push((FRect::new(80.0, 0.0, 20.0, 20.0), 2));
        screen.move_spots(kept, (100.0, 50.0));
        assert_eq!(screen.lane_more_hit(90.0, 10.0), Some(0), "A's");
        assert_eq!(
            screen.lane_more_hit(190.0, 60.0),
            Some(2),
            "C's, in its box"
        );
        assert_eq!(screen.lane_more_hit(50.0, 10.0), None, "off every button");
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
            muted_tracks: [false; DrumTrack::ALL.len()],
            names: true,
            repeated_names: true,
            chord_labels: &[],
            corner_clear: 0.0,
        };
        let note = |key, start_us, end_us| Note {
            start_us,
            end_us,
            key,
            velocity: 100,
            channel: 0,
            track: 0,
            drums: false,
            bend: pm_song::Bend::NONE,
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
        assert_eq!(screen.lane_note_hit(x, y), Some(1), "the C");
        // Where the C# covers the C, it is on top.
        let (x, y) = (c_sharp.x + 1.0, middle(c_sharp).1);
        assert!(x >= c.x && x < c.x + c.w, "the keys overlap there");
        assert_eq!(screen.lane_note_hit(x, y), Some(0), "the C#");
        assert_eq!(screen.lane_note_hit(x, 450.0), None, "under the notes");
        // A finger near a note picks it; one on it still picks the note it is on.
        let near = |x, y| screen.lane_note_hit_near(x, y, 12.0);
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
            screen.lane_note_hit_near(c.x - 6.0, y, 0.0),
            None,
            "a pointer takes no slop",
        );
    }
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
    fn a_drum_part_beside_a_melody_and_the_lyrics_on_a_taken_lane_miss_their_lane() {
        let song = Song {
            notes: vec![note(60, 0), note(36, DRUM_CHANNEL)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let drums = usize::from(parts.note_part[1]);
        let melody = usize::from(parts.note_part[0]);
        let line = |played: bool, lane: u8| PartLine {
            name: String::new(),
            key: None,
            played,
            muted: false,
            solo: false,
            lane,
            off_lane: false,
            color: None,
            icon_color: (200, 200, 212),
            sounding: None,
            sings: false,
            chords: false,
            kind: PartKind::Keys,
        };
        // Both played on the first lane: the drums fall in the strip, not on the lane.
        let mut lines = vec![line(true, 0); 2];
        assert!(screen.off_lane(&lines, drums), "the drums miss it");
        assert!(!screen.off_lane(&lines, melody), "the melody has it");
        // The drums alone on the second: the lane is theirs.
        lines[drums].lane = 1;
        assert!(!screen.off_lane(&lines, drums));
        // Not played: no lane to miss.
        lines[drums] = line(false, 0);
        assert!(!screen.off_lane(&lines, drums));
        // The lyrics: theirs while no part played falls there.
        let lines = vec![line(true, 0), line(false, 1)];
        assert!(Screen::lyrics_off_lane(&lines, 0), "a part played has it");
        assert!(!Screen::lyrics_off_lane(&lines, 1), "nobody plays there");
        let none = vec![line(false, 0), line(false, 1)];
        assert!(
            !Screen::lyrics_off_lane(&none, 1),
            "with no part played every lane is theirs for the taking"
        );
    }

    #[test]
    fn the_row_of_drum_pads_is_the_screens_own_when_asked_for_and_the_grids_otherwise() {
        // A melody and the drums, each on a lane of its own, or both on the first.
        let song = Song {
            notes: vec![note(60, 0), note(36, DRUM_CHANNEL)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let melody = usize::from(parts.note_part[0]);
        let drums = usize::from(parts.note_part[1]);
        let mut on = [false; 2];
        on[melody] = true;
        on[drums] = true;
        let (text, size) = (Text::debug(), (1280.0, 700.0));
        let band = |drums_always: bool, every: bool, grid: bool| {
            let shown = Shown {
                drums_always,
                every,
                ..kept_shown(&song, &parts, &on, &[0u8; 2], 2, false)
            };
            screen.pads_band(&text, &shown, size, grid)
        };
        assert!(band(false, false, false).is_none(), "the lanes alone");
        assert!(
            band(false, false, true).is_none(),
            "the grid keeps a row of its own"
        );
        assert!(
            band(false, true, false).is_some(),
            "the every lane stands for the whole song"
        );
        // Asked for, the band is the screen's own, across the whole width and under everything.
        for grid in [false, true] {
            let (strip, row) = band(true, true, grid).expect("the screen's own band");
            assert_eq!((row.x, row.w), (0.0, size.0), "across the width");
            assert!(row.y + row.h <= size.1 && row.y > size.1 / 2.0, "{row:?}");
            assert_eq!(strip.width(), size.0);
        }
        // With one, the grid draws none: the drums are not shown twice.
        let asked = Shown {
            drums_always: true,
            every: true,
            ..kept_shown(&song, &parts, &on, &[0u8; 2], 2, false)
        };
        assert!(
            screen.grid_pads_row(&text, &asked, size).is_none(),
            "the grid's own row gives way to the screen's"
        );
        // Asked for, the band still gives way to a lane of drums on the Stage, which has pads
        // of its own; drums sharing a lane with the melody have none, and keep the band.
        let mut apart = [0u8; 2];
        apart[drums] = 1;
        let own_lane = Shown {
            drums_always: true,
            ..kept_shown(&song, &parts, &on, &apart, 2, false)
        };
        let shared = Shown {
            drums_always: true,
            ..kept_shown(&song, &parts, &on, &[0, 0], 2, false)
        };
        assert!(screen.drum_lane_shows(&own_lane));
        assert!(
            screen.pads_band(&text, &own_lane, size, false).is_none(),
            "a lane of drums shows them"
        );
        assert!(
            screen.pads_band(&text, &shared, size, false).is_some(),
            "drums beside the melody fall nowhere but the band"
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
                    lane: 0,
                    off_lane: false,
                    color: None,
                    icon_color: (200, 200, 212),
                    sounding: None,
                    sings: false,
                    chords: false,
                    kind: PartKind::Keys,
                })
                .collect(),
            ..Overlay::default()
        }
    }

    #[test]
    fn a_screen_short_to_the_eye_has_shorter_keys() {
        // A desktop window, tall in points: the keys take their full share.
        assert!((Screen::keys_h_at(900.0, 1.0) - 162.0).abs() < 0.01);
        // An iPad in landscape: about 640 points of stage at twice the scale, as many pixels as
        // a tall desktop window, but its keys take a smaller share.
        let ipad = Screen::keys_h_at(1280.0, 2.0);
        assert!(ipad < 1280.0 * 0.14, "{ipad}");
        assert!(ipad > 1280.0 * Screen::KEYS_SHARE_SHORT - 0.01, "{ipad}");
        // Shorter still in points, the smallest share.
        assert!((Screen::keys_h_at(1100.0, 2.0) - 1100.0 * Screen::KEYS_SHARE_SHORT).abs() < 0.01);
        // The same pixels at a scale of one are a tall screen.
        assert!(Screen::keys_h_at(1280.0, 1.0) > ipad);
        // Taller in points, never shorter keys.
        let mut last = 0.0;
        for points in (300..1200).step_by(25) {
            let keys = Screen::keys_h_at(points as f32 * 2.0, 2.0);
            assert!(keys >= last, "{points} points: {keys} under {last}");
            last = keys;
        }
    }

    #[test]
    fn a_box_of_the_grid_keeps_shorter_keys_than_a_stage_so_more_of_it_is_falling_notes() {
        for height in [120.0, 200.0, 400.0, 700.0, 1200.0] {
            let keys = Screen::grid_keys_h(height);
            assert!(
                keys < Screen::keys_h_at(height, 1.0),
                "a box {height} tall: {keys} against a stage's {}",
                Screen::keys_h_at(height, 1.0)
            );
            assert!(
                height - keys > height - Screen::keys_h_at(height, 1.0),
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
    fn a_chord_cards_letters_grow_with_the_room_its_keys_leave() {
        // An octave from middle C, its white keys `white` wide.
        let octave = KeyRange {
            first: 60,
            last: 71,
        };
        let board = |white: f32| Keyboard::new(octave, white * 7.0);
        let scale = |white, keys: &[u8], h| card_letter_scale(&board(white), octave, keys, h);
        let c_major = [60, 64, 67];
        // A falling note's size while the room under the black keys is just enough for it.
        assert_eq!(scale(40.0, &c_major, 50.0), 2.0);
        // Larger as the card is taller, up to twice that.
        assert_eq!(scale(40.0, &c_major, 80.0), 3.0);
        assert_eq!(scale(40.0, &c_major, 100.0), 4.0);
        assert_eq!(scale(40.0, &c_major, 400.0), CARD_LETTERS_LARGEST);
        // Narrow keys keep them small, however tall the card.
        assert_eq!(scale(20.0, &c_major, 400.0), 2.0);
        // A sharp on a narrow black key holds the whole chord to its size, so the letters
        // match; with room on the black keys too, all are larger.
        let sharps = [61, 65, 68];
        assert_eq!(scale(40.0, &sharps, 100.0), 2.0);
        assert_eq!(scale(60.0, &sharps, 100.0), 4.0);
        // A card too short for any letter under its black keys keeps a falling note's size.
        assert_eq!(scale(40.0, &c_major, 20.0), 2.0);
    }

    #[test]
    fn a_lane_is_too_narrow_below_its_white_key_floor() {
        let whites = f32::from(KeyRange::PIANO.white_keys());
        let lane = |white: f32| Keyboard::new(KeyRange::PIANO, whites * white);
        assert!(too_narrow(&lane(NARROW_WHITE - 1.0)));
        assert!(!too_narrow(&lane(NARROW_WHITE)));
        assert!(!too_narrow(&lane(NARROW_WHITE * 2.0)));

        let narrow = lane(NARROW_WHITE - 1.0);
        let wide = lane(NARROW_WHITE * 2.0);
        let boards = [narrow.clone(), narrow.clone()];
        let kinds = [LaneKind::Keys, LaneKind::Keys];
        assert_eq!(
            too_narrow_boards(&boards, &kinds, Inside::Stage, false).len(),
            2
        );
        assert_eq!(
            too_narrow_boards(&boards, &kinds, Inside::Stage, true).len(),
            1,
            "the all-parts lane skips the warning"
        );
        let label = LaneLabel {
            chip: Chip::Words(String::new()),
            name: "",
            typing: false,
            color: (0, 0, 0),
            icons: &[],
            side: 0.0,
            wait: None,
        };
        assert!(
            too_narrow_boards(&[narrow], &[LaneKind::Keys], Inside::Box(&label), false).is_empty(),
            "a box of the all-parts grid skips the warning"
        );
        assert!(
            too_narrow_boards(&[wide], &[LaneKind::Keys], Inside::Stage, false).is_empty(),
            "a wide lane is not warned"
        );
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
    fn a_click_on_a_drum_pad_finds_its_track() {
        let song = Song {
            notes: vec![pm_song::Note {
                start_us: 0,
                end_us: 100_000,
                key: 36,
                velocity: 100,
                channel: DRUM_CHANNEL,
                track: 0,
                drums: true,
                bend: pm_song::Bend::NONE,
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
            lane: &[],
            lanes: 1,
            lane_hidden: &[],
            lane_types: &[],
            lane_bass: &[],
            lane_instruments: &[],
            lane_clefs: &[],
            lane_capos: &[],
            lane_drums: &[],
            lane_simplify: &[],
            lane_own: &[],
            lanes_on: None,
            note_names: true,
            repeated_names: true,
            neck_names: false,
            staff_names: false,
            staff_durations: true,
            muted: &off,
            solo: &off,
            loop_marks: [None; 2],
            transpose: 0,
            lyrics: None,
            roll_chords: RollChords::Off,
            lyric_chords: None,
            beat_lines: false,
            hit_line: false,
            staff_line: StaffLine::Quarter,
            every_grid: false,
            grid_only: None,
            grid_speed: false,
            grid_drums: false,
            grid: Grid::default(),
            of_row: None,
            last_chord: false,
            chord_part: None,
            chord_name_colors: false,
            played_chords: None,
            scheme: Scheme::default(),
            soft_colors: false,
            note_strength: false,
            dim_sounding: false,
            bends: true,
            bend_join: false,
            chord_note_colors: false,
            staff_note_colors: false,
            chord_bass: true,
            held: 0,
            held_drums: 0,
            awaited: Awaited::default(),
            input_keys: None,
            drums_always: false,
            auto_fit: false,
            every: false,
            muted_tracks: [false; DrumTrack::ALL.len()],
            solo_tracks: [false; DrumTrack::ALL.len()],
            spotlight: None,
            layout: None,
            arrange: None,
            lyrics_lane: None,
        };
        let size = (1280.0, 720.0);
        let stage = screen.stage(shown, size, 0);
        assert_eq!(stage.kinds, [LaneKind::Drums]);
        let strip = stage.drums(0).expect("drum tracks");
        let pad_y = size.1 - 10.0;
        let hit = |x, y| screen.pad_hit(&text, size, shown, 0, (x, y));
        // The drums alone: a track per drum across the width (the default), and a pad finds its
        // drum.
        assert!(!strip.detailed && strip.width() == size.0, "{strip:?}");
        for slot in 0..strip.slots() {
            let x = strip.slot_x(slot) + strip.track_w / 2.0;
            assert_eq!(hit(x, pad_y), Some(strip.slot_track(slot)));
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
            lane: &[],
            lanes: 1,
            lane_hidden: &[],
            lane_types: &[],
            lane_bass: &[],
            lane_instruments: &[],
            lane_clefs: &[],
            lane_capos: &[],
            lane_drums: &[],
            lane_simplify: &[],
            lane_own: &[],
            lanes_on: None,
            note_names: true,
            repeated_names: true,
            neck_names: false,
            staff_names: false,
            staff_durations: true,
            muted,
            solo,
            loop_marks: [None; 2],
            transpose: 0,
            lyrics: None,
            roll_chords: RollChords::Off,
            lyric_chords: None,
            beat_lines: false,
            hit_line: false,
            staff_line: StaffLine::Quarter,
            every_grid: false,
            grid_only: None,
            grid_speed: false,
            grid_drums: false,
            grid: Grid::default(),
            of_row: None,
            last_chord: false,
            chord_part: None,
            chord_name_colors: false,
            played_chords: None,
            scheme: Scheme::default(),
            soft_colors: false,
            note_strength: false,
            dim_sounding: false,
            bends: true,
            bend_join: false,
            chord_note_colors: false,
            staff_note_colors: false,
            chord_bass: true,
            held: 0,
            held_drums: 0,
            awaited: Awaited::default(),
            input_keys: None,
            drums_always: false,
            auto_fit: false,
            every: false,
            muted_tracks: [false; DrumTrack::ALL.len()],
            solo_tracks: [false; DrumTrack::ALL.len()],
            spotlight: None,
            layout: None,
            arrange: None,
            lyrics_lane: None,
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
            bend: pm_song::Bend::NONE,
        }
    }

    #[test]
    fn a_part_on_another_lane_takes_only_the_keys_it_plays() {
        // A bass on channel 0 low down, and a busy part on channel 1 in one octave.
        let song = Song {
            notes: vec![note(36, 0), note(48, 0), note(64, 1), note(69, 1)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let one = Place {
            lanes: &[],
            count: 1,
            every: false,
        };
        assert_eq!(
            screen.lane_ranges(&[true, true], one, true),
            [KeyRange::around(36, 69)],
            "one lane for the whole song"
        );
        let two = |lanes| Place {
            lanes,
            count: 2,
            every: false,
        };
        assert_eq!(
            screen.lane_ranges(&[true, true], two(&[0, 1]), true),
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
            "each lane only the keys of its own parts"
        );
        assert_eq!(
            screen.lane_ranges(&[true, true], two(&[1, 1]), true),
            [Screen::EMPTY_LANE, KeyRange::fitting(36, 69)],
            "all on the second: the first is empty, an octave"
        );
        let three = Place {
            lanes: &[2, 0],
            count: 3,
            every: false,
        };
        assert_eq!(
            screen.lane_ranges(&[true, true], three, true),
            [
                KeyRange::fitting(64, 69),
                Screen::EMPTY_LANE,
                KeyRange::fitting(36, 48)
            ],
            "three lanes, the middle one empty"
        );
        // Transposed, a lane follows the keys the notes sound on.
        let screen = Screen::for_song(&song, &parts, 5);
        assert_eq!(
            screen.lane_ranges(&[true, true], two(&[0, 1]), true)[1],
            KeyRange {
                first: 60,
                last: 84
            }
        );
    }

    #[test]
    fn the_every_lane_shows_every_part_left_of_the_parts_own_lanes() {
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
        let mut lane = vec![0; parts.parts.len()];
        lane[usize::from(parts.note_part[0])] = 1;
        let off = vec![false; parts.parts.len()];
        let shown = Shown {
            song: &song,
            parts: &parts,
            played: &played,
            lane: &lane,
            lanes: 2,
            lane_hidden: &[],
            lane_types: &[],
            lane_bass: &[],
            lane_instruments: &[],
            lane_clefs: &[],
            lane_capos: &[],
            lane_drums: &[],
            lane_simplify: &[],
            lane_own: &[],
            lanes_on: None,
            every: true,
            note_names: false,
            repeated_names: true,
            neck_names: false,
            staff_names: false,
            staff_durations: true,
            muted: &off,
            solo: &off,
            loop_marks: [None; 2],
            transpose: 0,
            lyrics: None,
            roll_chords: RollChords::Off,
            lyric_chords: None,
            beat_lines: false,
            hit_line: false,
            staff_line: StaffLine::Quarter,
            every_grid: false,
            grid_only: None,
            grid_speed: false,
            grid_drums: false,
            grid: Grid::of(2, 0),
            of_row: None,
            last_chord: false,
            chord_part: None,
            chord_name_colors: false,
            played_chords: None,
            scheme: Scheme::default(),
            soft_colors: false,
            note_strength: false,
            dim_sounding: false,
            bends: true,
            bend_join: false,
            chord_note_colors: false,
            staff_note_colors: false,
            chord_bass: true,
            held: 0,
            held_drums: 0,
            awaited: Awaited::default(),
            input_keys: None,
            drums_always: false,
            auto_fit: false,
            muted_tracks: [false; DrumTrack::ALL.len()],
            solo_tracks: [false; DrumTrack::ALL.len()],
            spotlight: None,
            layout: None,
            arrange: None,
            lyrics_lane: None,
        };
        // All parts takes the stage on its own, fitted to every melodic part's keys.
        assert_eq!(
            screen.lane_ranges(&played, Place::of(&shown), true),
            [KeyRange::fitting(36, 69)]
        );
        let [every, by_part] = screen.sort_notes_of(shown, 0);
        let count = |f: &Falling| f.notes.iter().map(Vec::len).sum::<usize>();
        assert_eq!(
            count(&every),
            4,
            "every melodic note on the every lane; the drums have a row of pads"
        );
        assert_eq!(count(&by_part), 0, "no player lanes beside All parts");
        assert!(by_part.notes[drums].is_empty(), "the drums fall once");
        // The every lane stands for the whole song, so the drums have a row of pads.
        assert!(
            screen
                .pads_band(&Text::debug(), &shown, (1280.0, 700.0), false)
                .is_some()
        );
        let without = Shown {
            every: false,
            ..shown
        };
        assert!(
            screen
                .pads_band(&Text::debug(), &without, (1280.0, 700.0), false)
                .is_none()
        );
        let [every, _] = screen.sort_notes_of(without, 0);
        assert_eq!(count(&every), 0, "no every lane");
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
            lanes: &[],
            count: 1,
            every: false,
        };
        let two = Place {
            lanes: &[0, 1],
            count: 2,
            every: false,
        };
        assert_eq!(
            screen.lane_ranges(&[false, false], one, true),
            [KeyRange::around(28, 76)],
            "no part played keeps the song's keys"
        );
        assert_eq!(
            screen.lane_ranges(&[false, true], one, true),
            [KeyRange::around(64, 76)],
            "the melody's keys only"
        );
        assert_eq!(
            screen.lane_ranges(&[true, true], one, true),
            [KeyRange::around(28, 76)],
            "both parts' keys"
        );
        // With two lanes, each fits the parts played on it; one with none played on it is empty.
        assert_eq!(
            screen.lane_ranges(&[false, true], two, true),
            [Screen::EMPTY_LANE, KeyRange::fitting(64, 76)],
        );
        assert_eq!(
            screen.lane_ranges(&[true, true], two, true),
            [KeyRange::fitting(28, 40), KeyRange::fitting(64, 76)],
        );
        assert_eq!(
            screen.lane_ranges(&[false, false], two, true),
            [Screen::EMPTY_LANE, Screen::EMPTY_LANE],
            "no part played leaves both lanes empty"
        );
        // A lane by itself on a row of lanes is not the screen: with nothing played on it, it
        // takes the empty lane's octave, not the song's keys, which would make the one lane
        // with no part the widest keyboard on the screen.
        assert_eq!(
            screen.lane_ranges(&[false, false], one, false),
            [Screen::EMPTY_LANE],
            "a row's lone lane with no part is empty, not the whole song"
        );
        assert_eq!(
            screen.lane_ranges(&[false, true], one, false),
            [KeyRange::around(64, 76)],
            "with a part on it, a row's lone lane keeps its own keys"
        );
        // A part played with no melodic notes leaves the lane with the song's keys.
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
            screen.lane_ranges(&played, one, true),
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
            lane: &[],
            lanes: 1,
            lane_hidden: &[],
            lane_types: &[],
            lane_bass: &[],
            lane_instruments: &[],
            lane_clefs: &[],
            lane_capos: &[],
            lane_drums: &[],
            lane_simplify: &[],
            lane_own: &[],
            lanes_on: None,
            note_names: true,
            repeated_names: true,
            neck_names: false,
            staff_names: false,
            staff_durations: true,
            muted: off,
            solo: off,
            loop_marks: [None; 2],
            transpose: 0,
            lyrics: None,
            roll_chords: RollChords::Off,
            lyric_chords: None,
            beat_lines: false,
            hit_line: false,
            staff_line: StaffLine::Quarter,
            every_grid: false,
            grid_only: None,
            grid_speed: false,
            grid_drums: false,
            grid: Grid::default(),
            of_row: None,
            last_chord: false,
            chord_part: None,
            chord_name_colors: false,
            played_chords: None,
            scheme: Scheme::default(),
            soft_colors: false,
            note_strength: false,
            dim_sounding: false,
            bends: true,
            bend_join: false,
            chord_note_colors: false,
            staff_note_colors: false,
            chord_bass: true,
            held: 0,
            held_drums: 0,
            awaited: Awaited::default(),
            input_keys: None,
            drums_always,
            auto_fit: false,
            every: false,
            muted_tracks: [false; DrumTrack::ALL.len()],
            solo_tracks: [false; DrumTrack::ALL.len()],
            spotlight: None,
            layout: None,
            arrange: None,
            lyrics_lane: None,
        };
        let count = |f: &Falling| f.notes.iter().map(Vec::len).sum::<usize>();
        // Nothing played: no note falls, whatever the row of drum pads is set to.
        for drums_always in [false, true] {
            let nothing = shown(off, drums_always);
            let [every, by_part] = screen.sort_notes_of(nothing, 0);
            assert_eq!(
                (count(&every), count(&by_part)),
                (0, 0),
                "nothing played, drums always {drums_always}"
            );
        }
        // A part with drums played on a lane of keys falls nowhere: its hits light the pads.
        let drums = usize::from(parts.note_part[5]);
        let melody = usize::from(parts.note_part[2]);
        let mut played = [false; 4];
        played[melody] = true;
        played[drums] = true;
        let played: &'static [bool] = Box::leak(Box::new(played));
        for drums_always in [false, true] {
            let [_, by_part] = screen.sort_notes_of(shown(played, drums_always), 0);
            assert!(
                by_part.notes[drums].is_empty(),
                "the drums have no tracks beside the keys, drums always {drums_always}"
            );
            assert!(count(&by_part) > 0, "the melody falls");
        }
    }

    #[test]
    fn a_stray_note_stretches_neither_lane() {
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
            lanes: &[0, 1],
            count: 2,
            every: false,
        };
        assert_eq!(
            screen.lane_ranges(&[true, true], two, true),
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
    fn only_occupied_lanes_are_drawn_keeping_their_cell_numbers() {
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
        let kept = |played: [bool; 3], on: [u8; 2], drum_lane: u8| {
            let mut lane = vec![0; 3];
            lane[melodic[0]] = on[0];
            lane[melodic[1]] = on[1];
            lane[drums] = drum_lane;
            let shown = kept_shown(&song, &parts, &played, &lane, Screen::MAX_LANES, false);
            let (lane, numbers) = screen.lanes_kept(&shown);
            ([lane[melodic[0]], lane[melodic[1]], lane[drums]], numbers)
        };
        // Three sparse cells (1, 4, 9) all played: only those three are kept, in order.
        assert_eq!(kept([true; 3], [0, 8], 3), ([0, 2, 1], vec![0, 3, 8]));
        // Only melodic parts on cell 2 and drums on cell 1 (empty cells dropped).
        assert_eq!(kept([true; 3], [1, 1], 0), ([1, 1, 0], vec![0, 1]));
        // No parts played at all: falls back to one empty lane (cell 1).
        assert_eq!(kept([false; 3], [0, 8], 3), ([0, 0, 0], vec![0]));
    }

    /// A `Shown` for [`Screen::lanes_kept`]: `played` the parts played, each part on its
    /// `lane`, out of `lanes`, with or without the every lane.
    fn kept_shown<'a>(
        song: &'a Song,
        parts: &'a Parts,
        played: &'a [bool],
        lane: &'a [u8],
        lanes: u8,
        every: bool,
    ) -> Shown<'a> {
        Shown {
            song,
            parts,
            played,
            lane,
            lanes,
            lane_hidden: &[],
            lane_types: &[],
            lane_bass: &[],
            lane_instruments: &[],
            lane_clefs: &[],
            lane_capos: &[],
            lane_drums: &[],
            lane_simplify: &[],
            lane_own: &[],
            lanes_on: None,
            every,
            note_names: true,
            repeated_names: true,
            neck_names: false,
            staff_names: false,
            staff_durations: true,
            muted: &[],
            solo: &[],
            loop_marks: [None; 2],
            transpose: 0,
            lyrics: None,
            roll_chords: RollChords::Off,
            lyric_chords: None,
            beat_lines: false,
            hit_line: false,
            staff_line: StaffLine::Quarter,
            every_grid: false,
            grid_only: None,
            grid_speed: false,
            grid_drums: false,
            grid: Grid::of(lanes, 0),
            of_row: None,
            last_chord: false,
            chord_part: None,
            chord_name_colors: false,
            played_chords: None,
            scheme: Scheme::default(),
            soft_colors: false,
            note_strength: false,
            dim_sounding: false,
            bends: true,
            bend_join: false,
            chord_note_colors: false,
            staff_note_colors: false,
            chord_bass: true,
            held: 0,
            held_drums: 0,
            awaited: Awaited::default(),
            input_keys: None,
            drums_always: false,
            auto_fit: false,
            muted_tracks: [false; DrumTrack::ALL.len()],
            solo_tracks: [false; DrumTrack::ALL.len()],
            spotlight: None,
            layout: None,
            arrange: None,
            lyrics_lane: None,
        }
    }

    #[test]
    fn the_players_own_keyboard_is_a_band_at_the_foot_while_the_screen_has_room_for_it() {
        let song = Song {
            notes: vec![note(60, 0)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let (played, lane) = ([true], [0]);
        let off = kept_shown(&song, &parts, &played, &lane, 1, false);
        assert!(
            screen.input_band(&off, (1280.0, 700.0), 0.0).is_none(),
            "no instrument connected, nothing to show"
        );
        let on = Shown {
            input_keys: Some(KeyRange {
                first: 36,
                last: 96,
            }),
            ..off
        };
        let row = screen
            .input_band(&on, (1280.0, 700.0), 0.0)
            .expect("a band");
        assert_eq!(row.w, 1280.0, "across the whole width");
        assert_eq!(row.h, 70.0, "a tenth of the height");
        assert_eq!(row.y + row.h, 700.0, "at the foot");
        let over = screen
            .input_band(&on, (1280.0, 700.0), 30.0)
            .expect("a band");
        assert_eq!(
            over.y + over.h,
            670.0,
            "over the row of drum pads, which took the foot first"
        );
        assert!(
            screen.input_band(&on, (1280.0, 250.0), 0.0).is_none(),
            "too short a screen keeps its notes falling instead"
        );
    }

    #[test]
    fn held_keys_on_the_input_band_light_in_their_pitch_color() {
        let range = KeyRange {
            first: 36,
            last: 96,
        };
        // Hold C4 (60), E4 (64), G4 (67), plus C1 (24) outside the keyboard range.
        let held = (1u128 << 60) | (1u128 << 64) | (1u128 << 67) | (1u128 << 24);
        let lit = input_lit(range, held, false);
        assert_eq!(lit[60], Some(pitch_class(60)));
        assert_eq!(lit[64], Some(pitch_class(64)));
        assert_eq!(lit[67], Some(pitch_class(67)));
        assert_eq!(lit[62], None, "unheld key stays unlit");
        assert_eq!(lit[24], None, "key outside range stays unlit");
        let soft = input_lit(range, held, true);
        assert_eq!(soft[60], Some(soften(pitch_class(60), true)));
    }

    #[test]
    fn the_drums_alone_keep_their_place_among_every_lane_there_is() {
        use LaneKind::Drums;
        let song = Song {
            notes: vec![note(60, 0), note(36, DRUM_CHANNEL)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let drums = usize::from(parts.note_part[1]);
        let melody = usize::from(parts.note_part[0]);
        let mut only_drums = [false; 2];
        only_drums[drums] = true;
        let mut lane = [0u8; 2];
        lane[melody] = 0;

        // The drums alone on cell 2 (or cell 16): only their occupied lane is drawn, keeping its
        // own cell number.
        lane[drums] = 1;
        let shown = kept_shown(&song, &parts, &only_drums, &lane, Screen::MAX_LANES, false);
        assert_eq!(screen.lanes_kept(&shown).1, [1]);
        assert_eq!(stage_of(&screen, shown, 1280.0).kinds, [Drums]);

        lane[drums] = 15;
        let shown = kept_shown(&song, &parts, &only_drums, &lane, Screen::MAX_LANES, false);
        assert_eq!(screen.lanes_kept(&shown).1, [15]);
        assert_eq!(stage_of(&screen, shown, 1280.0).kinds, [Drums]);
    }

    #[test]
    fn a_lane_of_chords_takes_its_chords_keys_and_drops_its_parts_notes() {
        // The chart's chords on a lane with no part; the second part, on it, then gives way.
        use LaneKind::{Chords, Keys};
        // A melody on each of two lanes, and a chart of two chords, transposed up a tone.
        let song = Song {
            notes: vec![note(72, 0), note(84, 1)],
            duration_us: 2_000_000,
            chord_marks: vec![
                pm_song::ChordMark {
                    time_us: 0,
                    symbol: "C".into(),
                },
                pm_song::ChordMark {
                    time_us: 1_000_000,
                    symbol: "G/B".into(),
                },
            ],
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 2);
        let types = [LaneType::Notes, LaneType::Chart];
        let lane = [0u8, 1];
        let shown = Shown {
            lane_types: &types,
            ..kept_shown(&song, &parts, &[true, false], &lane, 2, false)
        };
        let stage = stage_of(&screen, shown, 1280.0);
        assert_eq!(stage.kinds, [Keys, Chords]);
        // The chart's chords, a tone up: D, then A over C#, its bass under the chord.
        let voicing = screen.chart_voicing.clone().expect("a chart");
        let names: Vec<&str> = voicing.chords.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["D", "A/C#"]);
        assert_eq!(stage.boards[1].range(), voicing.range, "the chords' keys");
        // A/C#'s bass shows as the View panel's switch says, unless the lane says otherwise;
        // the name keeps it either way.
        let slash = &voicing.chords[1];
        assert_eq!(slash.bass.map(|k| k % 12), Some(1), "a C# under the chord");
        for (global, lane_bass, shows) in [
            (true, LaneBass::Auto, true),
            (false, LaneBass::Auto, false),
            (false, LaneBass::On, true),
            (true, LaneBass::Off, false),
        ] {
            let bass = [LaneBass::Auto, lane_bass];
            let with = Shown {
                lane_bass: &bass,
                chord_bass: global,
                ..shown
            };
            assert_eq!(Screen::lane_bass(&with, 1), shows, "{global} {lane_bass:?}");
            assert_eq!(slash.played(shows).len(), if shows { 4 } else { 3 });
        }
        // With the second part on the lane of chords, only the first lane's part falls; the
        // second's notes give way to the chords, its own (none, from one note at a time).
        let shown = Shown {
            lane_types: &types,
            ..kept_shown(&song, &parts, &[true, true], &lane, 2, false)
        };
        let stage = stage_of(&screen, shown, 1280.0);
        assert_eq!(stage.kinds, [Keys, Chords]);
        assert!(
            screen.lane_voicing(shown, 1).is_none(),
            "its part's chords, not the chart's"
        );
        let (kept_lane, numbers) = screen.lanes_kept(&shown);
        let played = Screen::kept_played(&shown, &numbers);
        let kept = screen.kept_shown(shown, &played, &kept_lane, &numbers);
        let [_, by_part] = screen.sort_notes(kept, &stage.kinds, 0, 0);
        let falling: usize = by_part.notes.iter().map(Vec::len).sum();
        assert_eq!(falling, 1);
        // All parts takes the whole stage on its own: just keys, no chord lane beside it.
        let every = Shown {
            every: true,
            ..shown
        };
        assert_eq!(stage_of(&screen, every, 1280.0).kinds, [Keys]);
        // On a guitar, the chord's own shape: A over its C#, the C# lowest.
        let shape = screen
            .fingering(slash.chord, LaneInstrument::Guitar)
            .expect("a shape");
        assert_eq!(shape.chart(), "x42225");
        assert!(Rc::ptr_eq(
            &shape,
            &screen
                .fingering(slash.chord, LaneInstrument::Guitar)
                .unwrap()
        ));
    }

    #[test]
    fn a_fretted_lanes_strings_keep_together_in_its_middle() {
        // A narrow lane spreads them evenly across it.
        let xs = string_xs((0.0, 140.0), 6);
        assert_eq!(xs, [20.0, 40.0, 60.0, 80.0, 100.0, 120.0]);
        // A wide one keeps them a neck's width apart, around its middle.
        let xs = string_xs((0.0, 1000.0), 6);
        assert_eq!(string_gap(&xs), STRING_GAP_MOST);
        assert_eq!((xs[0] + xs[5]) / 2.0, 500.0);
    }

    #[test]
    fn a_dots_letter_sits_in_its_middle_or_not_at_all() {
        // The widest a neck's dot gets: a sharp's name fits, centered, inside the circle.
        let r = STRING_GAP_MOST * 0.3;
        for name in ["D", "F#"] {
            let letters = label_box(name, dot_label(name, (100.0, 50.0), r)).unwrap();
            assert!((letters.x + letters.w / 2.0 - 100.0).abs() < 0.01, "{name}");
            assert!((letters.y + letters.h / 2.0 - 50.0).abs() < 0.01, "{name}");
            let corner = (letters.w / 2.0).hypot(letters.h / 2.0);
            assert!(corner <= r, "{name} reaches out of the dot");
        }
        // A dot of a narrow lane is too small for even one letter.
        assert_eq!(label_box("D", dot_label("D", (100.0, 50.0), 4.0)), None);
    }

    #[test]
    fn an_open_strings_bar_is_hollow_where_it_is_wide_enough() {
        // A neck's widest strings give a bar 7 pixels wide: a rim each side, a hollow between.
        let bar = FRect::new(10.0, 100.0, STRING_GAP_MOST * 0.16, 200.0);
        let [left, right, top, bottom] = hollow_edges(bar).unwrap();
        assert_eq!((left.x, left.w, left.h), (bar.x, HOLLOW_EDGE, bar.h));
        assert_eq!(right.x + right.w, bar.x + bar.w);
        assert_eq!((top.y, bottom.y + bottom.h), (bar.y, bar.y + bar.h));
        let hollow = bar.w - left.w - right.w;
        assert!(hollow >= 2.0 * HOLLOW_EDGE, "the hollow shows: {hollow}");
        // The ends sit between the sides, so no pixel is drawn twice.
        assert_eq!((top.x, top.w), (left.x + left.w, hollow));
        // The narrowest bar, 3 pixels, or a sliver of one at the top of the stage, is filled.
        assert!(hollow_edges(FRect::new(0.0, 0.0, 3.0, 200.0)).is_none());
        assert!(hollow_edges(FRect::new(0.0, 0.0, 7.0, 3.0)).is_none());
    }

    #[test]
    fn with_names_an_open_strings_ring_holds_its_letter() {
        // A neck as tall as a 1000-pixel window gives its keys, strings a neck's width apart.
        let (h, gap, line_h) = (160.0, STRING_GAP_MOST, 16.0);
        let plain = neck_marks_h(h, gap, line_h, false);
        assert_eq!(
            plain, line_h,
            "without names the row over the nut is a line"
        );
        let marks = neck_marks_h(h, gap, line_h, true);
        assert!(marks > plain && marks <= h * NECK_MARKS_MOST);
        // The ring, as draw_neck sizes it, fits the row, and its letter fits inside its rim.
        let dot = neck_dot_r(gap, neck_fret_h(h, marks));
        let ring = (dot * OPEN_RING).min(marks / 2.0 - 1.0);
        assert!(ring < dot, "a ring is a little smaller than a dot");
        let inner = ring - 1.5;
        for name in ["G", "E"] {
            let letters = label_box(name, dot_label(name, (0.0, 0.0), inner)).expect(name);
            assert!(letters.w.hypot(letters.h) / 2.0 <= inner, "{name}");
        }
        // However tall the neck, the row grows only as far as a line or its share, and a short
        // neck, whose dots are too small for letters anyway, keeps its plain row.
        for h in (60..=200).step_by(10).map(|h| h as f32) {
            let plain = neck_marks_h(h, gap, line_h, false);
            assert!(neck_marks_h(h, gap, line_h, true) <= plain.max(h * NECK_MARKS_MOST));
        }
        assert_eq!(
            neck_marks_h(60.0, gap, line_h, true),
            neck_marks_h(60.0, gap, line_h, false)
        );
    }

    #[test]
    fn a_lanes_instrument_is_read_by_its_own_number() {
        let instruments = [LaneInstrument::Keys, LaneInstrument::Guitar];
        let clefs = [LaneClef::Auto, LaneClef::Bass];
        let lane_own = [1];
        let song = Song {
            notes: vec![note(72, 0)],
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let shown = Shown {
            lane_instruments: &instruments,
            lane_clefs: &clefs,
            lane_capos: &[],
            lane_drums: &[],
            lane_simplify: &[],
            ..kept_shown(&song, &parts, &[true], &[0], 2, false)
        };
        assert_eq!(Screen::lane_instrument(&shown, 1), LaneInstrument::Guitar);
        assert_eq!(Screen::lane_clef(&shown, 1), LaneClef::Bass);
        assert_eq!(Screen::lane_clef(&shown, 2), LaneClef::Auto);
        assert_eq!(
            Screen::lane_instrument(&shown, 2),
            LaneInstrument::Keys,
            "past the list"
        );
        let kept = Shown {
            lane_own: &lane_own,
            ..shown
        };
        assert_eq!(Screen::lane_instrument(&kept, 0), LaneInstrument::Guitar);
    }

    #[test]
    fn a_lane_of_chords_reads_its_parts_together() {
        // A bass holding C under a tune of E then G: neither names a chord alone.
        let timed = |key, channel, start_us, end_us| pm_song::Note {
            start_us,
            end_us,
            ..note(key, channel)
        };
        let song = Song {
            notes: vec![
                timed(48, 0, 0, 2_000_000),
                timed(64, 1, 0, 1_000_000),
                timed(67, 1, 1_000_000, 2_000_000),
            ],
            duration_us: 2_000_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let bass = usize::from(parts.note_part[0]);
        let tune = usize::from(parts.note_part[1]);
        assert!(
            screen.parts_voicing(&song, vec![tune]).is_none(),
            "a tune alone"
        );
        let both = screen
            .parts_voicing(&song, vec![bass.min(tune), bass.max(tune)])
            .expect("the two together spell a chord");
        assert_eq!(both.chords[0].name, "C");
        assert_eq!(screen.lane_voicings.borrow().len(), 2, "each set kept once");
    }

    /// The stage of `shown` laid out as drawn: its lanes kept first.
    fn stage_of(screen: &Screen, shown: Shown, width: f32) -> Stage {
        let (lane, numbers) = screen.lanes_kept(&shown);
        let played = Screen::kept_played(&shown, &numbers);
        let kept = screen.kept_shown(shown, &played, &lane, &numbers);
        screen.stage(kept, (width, 720.0), 0)
    }

    #[test]
    fn the_lyrics_alone_on_a_lane_have_it_to_themselves() {
        use LaneKind::{Keys, Lyrics};
        // Two melodic parts, and words.
        let song = Song {
            notes: vec![note(48, 0), note(72, 1)],
            duration_us: 100_000,
            lyrics: vec![pm_song::LyricLine {
                start_us: 0,
                end_us: 50_000,
                page: 0,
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
            chords: None,
            two_lines: false,
            sheet: None,
            capo: LaneCapo::NONE,
            written: true,
        };
        let played = [true, false];
        let lay_out = |lanes: u8, lyrics: Option<u8>, shown: bool| {
            let mut s = kept_shown(&song, &parts, &played, &[0, 0], lanes, false);
            s.lyrics = shown.then_some(view);
            s.lyrics_lane = lyrics;
            stage_of(&screen, s, 1280.0).kinds
        };
        // Beside the parts, on a lane of their own: it is drawn, with them on it.
        assert_eq!(lay_out(Screen::MAX_LANES, Some(1), true), [Keys, Lyrics]);
        // On cell 4, with cells 2 and 3 empty: empty cells are skipped, leaving two lanes.
        assert_eq!(lay_out(Screen::MAX_LANES, Some(3), true), [Keys, Lyrics]);
        // Past the lanes there are, they clamp to the last.
        assert_eq!(lay_out(2, Some(5), true), [Keys, Lyrics]);
        // On the part's lane, they stay in the row above the notes; no empty second lane is drawn.
        assert_eq!(lay_out(Screen::MAX_LANES, Some(0), true), [Keys]);
        // Hidden, they take no lane of their own.
        assert_eq!(lay_out(Screen::MAX_LANES, Some(1), false), [Keys]);
        // All parts takes the whole stage on its own: no lyrics lane beside it.
        let every = |lyrics: Option<u8>, shown: bool| {
            let none = [false, false];
            let mut s = kept_shown(&song, &parts, &none, &[0, 0], 2, true);
            s.lyrics = shown.then_some(view);
            s.lyrics_lane = lyrics;
            stage_of(&screen, s, 1280.0).kinds
        };
        assert_eq!(every(Some(1), true), [Keys], "All parts alone");
        assert_eq!(every(None, true), [Keys], "no lane of their own: it alone");
        assert_eq!(every(Some(1), false), [Keys], "hidden: it alone");
    }

    #[test]
    fn a_sheets_key_is_the_notes_where_the_file_says_c_alone() {
        // D, G, A and D, each held, in a file of the key signature most files carry unasked.
        let triads = [[62, 66, 69], [67, 71, 74], [69, 73, 76], [62, 66, 69]];
        let notes = (triads.iter().zip(0u64..))
            .flat_map(|(keys, i)| {
                keys.map(|key| pm_song::Note {
                    start_us: i * 1_000_000,
                    end_us: (i + 1) * 1_000_000,
                    ..note(key, 0)
                })
            })
            .collect();
        let mut song = Song {
            notes,
            duration_us: 4_000_000,
            ..Song::default()
        };
        let signature = |fifths| pm_song::KeySignature {
            time_us: 0,
            fifths,
            minor: false,
        };
        song.tempo_map.key_signatures = vec![signature(0)];
        let fifths = |song: &Song, transpose: i8| {
            let parts = Parts::automatic(song);
            let screen = Screen::for_song(song, &parts, transpose);
            let shown = kept_shown(song, &parts, &[true], &[0], 1, false);
            let chords = screen.sheet_chords(&shown, SheetLook::default());
            assert_eq!(chords.from, ChordsFrom::Detected, "the song has no chart");
            (chords.key.unwrap().fifths, chords.marks[0].symbol.clone())
        };
        assert_eq!(fifths(&song, 0), (2, "D".to_owned()));
        assert_eq!(fifths(&song, 1), (-3, "Eb".to_owned()));
        // A signature that says something is the song's.
        song.tempo_map.key_signatures = vec![signature(1)];
        assert_eq!(fifths(&song, 0).0, 1);
    }

    #[test]
    fn a_capo_names_the_lyrics_chords_as_the_shapes_held() {
        let mark = |time_us, symbol: &str| ChordMark {
            time_us,
            symbol: symbol.to_owned(),
        };
        let mut song = Song {
            notes: vec![note(58, 0)],
            duration_us: 4_000_000,
            chord_marks: ["SIb", "MIb/SIb", "N.C.", "x?", "SOL-"]
                .into_iter()
                .zip(0..)
                .map(|(symbol, i)| mark(i * 500_000, symbol))
                .collect(),
            ..Song::default()
        };
        song.tempo_map.key_signatures =
            pm_song::KeySignature::from_name("Bb").into_iter().collect();
        let parts = Parts::automatic(&song);
        let font = Text::debug();
        let third = LaneCapo::ALL[3];
        let names = |transpose: i8, capo: LaneCapo, written: bool| {
            let screen = Screen::for_song(&song, &parts, transpose);
            let view = LyricsView {
                font: &font,
                chords: Some(&song.chord_marks),
                two_lines: false,
                sheet: None,
                capo,
                written,
            };
            let held = screen.lyrics_held(&song, &view)?;
            Some(held.iter().map(|m| m.symbol.clone()).collect::<Vec<_>>())
        };
        assert_eq!(names(0, LaneCapo::NONE, true), None, "as written");
        let held = |symbols: [&str; 4]| Some(symbols.map(str::to_owned).to_vec());
        assert_eq!(names(0, third, true), held(["G", "C/G", "N.C.", "Em"]));
        // The chart names the written key, which the transpose moves; the chord part's names
        // have moved already.
        assert_eq!(names(2, third, true), held(["A", "D/A", "N.C.", "F#m"]));
        assert_eq!(names(2, third, false), held(["G", "C/G", "N.C.", "Em"]));

        // The sheet writes the same shapes, and keeps the key that sounds.
        let screen = Screen::for_song(&song, &parts, 0);
        let shown = kept_shown(&song, &parts, &[true], &[0], 1, false);
        let look = SheetLook {
            from: ChordsFrom::Chart,
            ..SheetLook::default()
        };
        let first = |look| {
            let chords = screen.sheet_chords(&shown, look);
            (chords.marks[0].symbol.clone(), chords.key.map(|k| k.name()))
        };
        assert_eq!(first(look), ("Bb".to_owned(), Some("Bb".to_owned())));
        let behind = SheetLook {
            capo: third,
            ..look
        };
        assert_eq!(first(behind), ("G".to_owned(), Some("Bb".to_owned())));
    }

    #[test]
    fn a_lane_where_only_drums_fall_shows_their_tracks() {
        use LaneKind::{Drums, Keys};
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
        let shown =
            |played, lane, lanes, every| kept_shown(&song, &parts, played, lane, lanes, every);

        // The drums alone on one lane: their tracks, one per drum, across the whole width.
        let stage = stage_of(&screen, shown(&only_drums, &[0, 0], 1, false), 1280.0);
        assert_eq!(stage.kinds, [Drums]);
        let tracks = stage.drums(0).expect("tracks");
        assert!(!tracks.detailed && (tracks.width() - 1280.0).abs() < 1e-3);

        // With All parts on, it takes the whole stage on its own (keys, with no drum lane beside).
        let every = shown(&only_drums, &[0, 0], 1, true);
        let stage = stage_of(&screen, every, 1280.0);
        assert_eq!(stage.kinds, [Keys]);
        assert_eq!(stage.strips().count(), 0);
        let (lane, numbers) = screen.lanes_kept(&every);
        assert!(numbers.is_empty(), "no player lane beside All parts");
        let kept = Shown {
            lane: &lane,
            lanes: numbers.len() as u8,
            ..every
        };
        let [on_every, by_part] = screen.sort_notes_of(kept, 0);
        assert!(on_every.notes[drums].is_empty(), "not on the every lane");
        assert!(by_part.notes[drums].is_empty(), "no player lane drawn");

        // The melody beside the drums on one lane: keys, and the drums fall nowhere.
        let stage = stage_of(&screen, shown(&both, &[0, 0], 1, false), 1280.0);
        assert_eq!(stage.kinds, [Keys]);
        assert_eq!(stage.drums(0), None);
        assert_eq!(stage.strips().count(), 0);

        // Each on a lane of its own: keys, then the drums' tracks.
        let stage = stage_of(&screen, shown(&both, &apart, 2, false), 1280.0);
        let mut expected = [Keys, Keys];
        expected[usize::from(apart[drums])] = Drums;
        expected[usize::from(apart[melody])] = Keys;
        assert_eq!(stage.kinds, expected);
        // A pad of the drums' lane finds its drum.
        let tracks = stage.drums(1).expect("tracks");
        let hit = screen.pad_hit(
            &Text::debug(),
            (1280.0, 720.0),
            shown(&both, &apart, 2, false),
            0,
            (tracks.slot_x(4) + tracks.track_w / 2.0, 715.0),
        );
        assert_eq!(hit, Some(tracks.slot_track(4)));

        // The drums on their own lane but not played: their empty lane is omitted.
        let mut melody_only = [false; 2];
        melody_only[melody] = true;
        let stage = stage_of(&screen, shown(&melody_only, &apart, 2, false), 1280.0);
        assert_eq!(stage.kinds, [Keys]);
    }

    #[test]
    fn a_lane_of_drums_takes_an_even_share_beside_keys() {
        use LaneKind::{Drums, Keys};
        let keys = KeyRange {
            first: 36,
            last: 72,
        };
        let boards = lay_out_lanes(&[keys, keys], &[Keys, Drums], 0.0, 1016.0, 1000.0);
        let (left, right) = boards[1].edges();
        assert!((right - left - 500.0).abs() < 1e-3, "{left} {right}");
        assert!((right - 1016.0).abs() < 1e-3);
        assert!((boards[0].edges().1 - 500.0).abs() < 1e-3);
        // Only drums: they share the whole width.
        let boards = lay_out_lanes(&[keys], &[Drums], 10.0, 600.0, 20.0);
        assert_eq!(boards[0].edges(), (10.0, 610.0));
    }

    #[test]
    fn the_every_lane_takes_the_width_while_no_part_is_played() {
        // Two melodic parts, one on each of two lanes.
        let song = Song {
            notes: vec![note(36, 0), note(64, 1)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let lane = [0, 1];
        // With All parts on, no player lane is kept even when a part is played.
        let shown = kept_shown(&song, &parts, &[false, true], &lane, 2, true);
        let (_, numbers) = screen.lanes_kept(&shown);
        assert!(numbers.is_empty(), "All parts takes the stage on its own");
        // None played: only the every lane is left, over the whole width.
        let nothing = kept_shown(&song, &parts, &[false, false], &lane, 2, true);
        let (places, numbers) = screen.lanes_kept(&nothing);
        assert!(numbers.is_empty(), "no lane of the parts' own");
        assert_eq!(places, vec![0, 0]);
        let drawn = Shown {
            lanes: numbers.len() as u8,
            ..nothing
        };
        assert_eq!(Place::of(&drawn).total(), 1, "the every lane alone");
        // Without the every lane, falls back to one empty lane (lane 1).
        let without = Shown {
            every: false,
            ..nothing
        };
        let (_, numbers) = screen.lanes_kept(&without);
        assert_eq!(numbers, vec![0]);
    }

    #[test]
    fn the_grid_lays_its_boxes_in_full_rows_near_the_shape() {
        let area = FRect::new(0.0, 40.0, 1600.0, 800.0);
        // As the grid lays itself out: the shape picks how many stand across, and no box is
        // capped at a width here.
        let laid = |count: usize| {
            let across = grid_across(count, area, (6.0, 1.6, 0.0, false), |_| f32::INFINITY);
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
        let across = grid_across(5, area, (6.0, 1.6, 0.0, false), |_| f32::INFINITY);
        let capped = grid_rects_across(5, across, area, 6.0, rects[0].w);
        assert_eq!(capped[capped.len() - 1].w, capped[0].w);
        assert_eq!(laid(1)[0], FRect::new(0.0, 40.0, 1600.0, 800.0));
        assert!(laid(0).is_empty());
    }

    /// Six kinds, one part each: enough boxes for the arrangement to be a real choice.
    fn six_kinds() -> (Song, Parts) {
        let song = Song {
            notes: (0..6).map(|channel| note(60 + channel, channel)).collect(),
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        (song, parts)
    }

    fn six_kind_screen(song: &Song, parts: &Parts) -> Screen {
        let mut screen = Screen::for_song(song, parts, 0);
        let kinds = [
            PartKind::Keys,
            PartKind::Guitar,
            PartKind::Bass,
            PartKind::Strings,
            PartKind::Brass,
            PartKind::Winds,
        ];
        for (part, kind) in kinds.iter().enumerate() {
            screen.part_kinds[part] = *kind;
        }
        screen
    }

    #[test]
    fn the_grid_alone_fills_the_stage_rather_than_leaving_a_strip_of_dark() {
        let (song, parts) = six_kinds();
        let screen = six_kind_screen(&song, &parts);
        let text = Text::debug();
        let lane = [0u8; 6];
        let played = [false; 6];
        let alone = kept_shown(&song, &parts, &played, &lane, 1, true);
        let grid = Shown {
            every_grid: true,
            grid_only: None,
            ..alone
        };
        // Stages shaped like a window; on a far wider, shorter one no arrangement fills the
        // width, since a box is capped at what its own keys need.
        for size in [(1640.0f32, 1150.0f32), (1200.0, 700.0), (1920.0, 1080.0)] {
            let room = size.0;
            let layout = screen.grid_layout(&text, &grid, size).expect("a grid");
            // No further box would have fit in the width left over: with no lane beside to take
            // it, that width would only be dark.
            assert!(
                room - layout.width < layout.box_w + Screen::GRID_GAP,
                "{size:?}: {} of {room} used, a box being {}",
                layout.width,
                layout.box_w
            );
        }
    }

    #[test]
    fn a_box_of_the_grid_keeps_room_for_the_notes_over_its_keys() {
        let (song, parts) = six_kinds();
        let screen = six_kind_screen(&song, &parts);
        let text = Text::debug();
        let lane = [0u8; 6];
        // Beside three lanes played, where the grid takes the narrow share of the width and
        // stacking every box in one tall row is nearest the shape.
        let played = [true; 6];
        let beside = kept_shown(&song, &parts, &played, &lane, 3, true);
        let grid = Shown {
            every_grid: true,
            grid_only: None,
            ..beside
        };
        for size in [(1640.0f32, 1150.0f32), (1200.0, 700.0), (820.0, 600.0)] {
            let cells = screen.grid_cells(&text, &grid, size).expect("a grid");
            for cell in &cells {
                assert!(
                    cell.rect.h >= Screen::grid_box_min_h(&text),
                    "{size:?}: a box {} tall, under {}",
                    cell.rect.h,
                    Screen::grid_box_min_h(&text)
                );
            }
        }
    }

    #[test]
    fn equal_boxes_are_as_wide_as_a_cell_whatever_their_keys() {
        let narrow = KeyRange::around(60, 71);
        let wide = KeyRange::around(36, 95);
        let boards = lay_out_boxes(&[narrow, wide], 0.0, 1016.0, 2);
        let width = |b: &Keyboard| b.edges().1 - b.edges().0;
        assert!(
            (width(&boards[0]) - 500.0).abs() < 0.5,
            "half the width less the gap"
        );
        assert!(
            (width(&boards[1]) - 500.0).abs() < 0.5,
            "however many keys it holds"
        );
        assert!((boards[1].edges().0 - 516.0).abs() < 0.5, "a gap apart");
        // A short row's box is a full row's cell, centered.
        let short = lay_out_boxes(&[narrow], 0.0, 1016.0, 2);
        assert!((width(&short[0]) - 500.0).abs() < 0.5);
        assert!((short[0].edges().0 - 258.0).abs() < 0.5, "centered");
        // And the keys changing inside it do not move it.
        let moved = lay_out_boxes(&[wide], 0.0, 1016.0, 2);
        assert_eq!(moved[0].edges(), short[0].edges());
    }

    #[test]
    fn stretched_lanes_share_the_width_evenly_and_fill_it() {
        let narrow = KeyRange::fitting(60, 71);
        let wide = KeyRange::around(36, 95);
        let keys = [LaneKind::Keys, LaneKind::Keys];
        let width = |b: &Keyboard| b.edges().1 - b.edges().0;
        // Keys 60 tall: the full app's cap would hold the octave to 21 a white key.
        let capped = lay_out_lanes(&[narrow], &keys, 0.0, 400.0, Screen::max_white(60.0));
        assert!(width(&capped[0]) < 200.0, "the full app's lane is centered");
        // Keys 200 tall: an octave may stretch to 80 a white key, past half the width.
        let boards = lay_out_stretched(
            &[narrow, wide],
            &keys,
            1016.0,
            Screen::stretched_white(200.0),
        );
        assert!((width(&boards[0]) - 500.0).abs() < 0.5, "half the width");
        assert!((width(&boards[1]) - 500.0).abs() < 0.5, "however many keys");
        assert_eq!(boards[0].range(), narrow, "no keys outside the range");
        assert_eq!(boards[1].range(), wide);
        // A lane wider than its keys are tall holds them to 0.4 of it, centered, so its notes,
        // as wide as the keys, are not fat.
        let wide_window =
            lay_out_stretched(&[narrow], &keys, 2000.0, Screen::stretched_white(60.0));
        assert!((wide_window[0].white_width() - 24.0).abs() < 0.5);
        assert!((wide_window[0].edges().0 - (2000.0 - 8.0 * 24.0) / 2.0).abs() < 0.5);
        // However short the keys, a white key keeps room for its note's letter at its largest.
        let short = lay_out_stretched(&[narrow], &keys, 2000.0, Screen::stretched_white(20.0));
        assert_eq!(short[0].white_width(), view::WHITE_FOR_LETTER);
    }

    #[test]
    fn the_lanes_wrap_onto_rows_of_their_own() {
        // Three pianos, one on each of three lanes, all played.
        let song = Song {
            notes: vec![note(48, 0), note(60, 1), note(72, 2)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let played = [true; 3];
        let lane = [0, 1, 2];
        let one_row = kept_shown(&song, &parts, &played, &lane, 3, false);
        assert!(
            screen.lane_rows(&one_row).is_none(),
            "all on one row without the setting"
        );
        let wrapped = Shown {
            grid: Grid::of(4, 2),
            ..one_row
        };
        let rows = screen.lane_rows(&wrapped).expect("rows");
        assert_eq!(rows, vec![vec![Some(0), Some(1)], vec![Some(2)]]);
        assert!(
            screen
                .lane_rows(&Shown {
                    grid: Grid::of(9, 3),
                    ..one_row
                })
                .is_none(),
            "as many a row as there are lanes: one row"
        );
        // The rows share the height under the lyrics row, one under the other.
        let size = (1200.0, 700.0);
        let rects = screen.row_rects(&wrapped.grid, rows.len(), size);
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
        // Rows given shares of the height are drawn that tall, and still reach the keys.
        let tall = wrapped.grid.with_shares(&[75, 25]);
        let rects = screen.row_rects(&tall, rows.len(), size);
        assert!(
            (rects[0].h - 3.0 * rects[1].h).abs() < 1.0,
            "three times the height"
        );
        assert!((rects[1].y + rects[1].h - size.1).abs() < 1.0);
        // The room between them is where they are dragged apart, and dragging it to a place
        // gives the two rows the shares that put the room there.
        screen.row_spots.borrow_mut().clone_from(&rects);
        let room = rects[0].y + rects[0].h + Screen::ROW_GAP / 2.0;
        assert_eq!(screen.row_divider_hit(10.0, room, 2.0), Some(0));
        assert_eq!(screen.row_divider_hit(10.0, rects[0].y + 20.0, 2.0), None);
        let at = screen.row_divider_at(0, room).expect("a room under row 0");
        assert!((at - 0.75).abs() < 0.01, "where the shares put it: {at}");
        assert_eq!(
            screen.row_divider_at(1, room),
            None,
            "no room under the last row"
        );
        // The last row plays only its own part, and its lane keeps its own number, so its chip
        // and color are the ones it has on one row.
        let (played_row, lane_row) = Screen::row_parts(&wrapped, &rows[1]);
        assert_eq!(played_row, vec![false, false, true]);
        assert_eq!(lane_row, vec![2, 2, 2], "the others out of the way");
        let row = screen.row_shown(&wrapped, &rows[1], (&played_row, &lane_row));
        assert!(!row.every);
        assert_eq!(row.grid.rows().len(), 1, "a row is drawn as one stage");
        let (_, numbers) = screen.lanes_kept(&row);
        assert_eq!(numbers, vec![2], "lane 3 alone, numbered as it was");
        let (first_played, first_lane) = Screen::row_parts(&wrapped, &rows[0]);
        let first = screen.row_shown(&wrapped, &rows[0], (&first_played, &first_lane));
        let (_, numbers) = screen.lanes_kept(&first);
        assert_eq!(numbers, vec![0, 1], "the first row keeps the other two");
        // At full speed a row shows as much less of the song ahead as it is shorter.
        assert_eq!(
            screen.box_lookahead(&wrapped, size, rects[0], Screen::keys_h_at(rects[0].h, 1.0)),
            None,
            "off"
        );
        let fast = Shown {
            grid_speed: true,
            grid_drums: false,
            ..wrapped
        };
        let ahead = screen
            .box_lookahead(&fast, size, rects[0], Screen::keys_h_at(rects[0].h, 1.0))
            .expect("on");
        assert!(ahead < screen.lookahead_us);
        // With All parts on, multi-row player lanes are not drawn alongside it.
        let every = Shown {
            every: true,
            grid: Grid::of(3, 1),
            ..wrapped
        };
        assert!(screen.lane_rows(&every).is_none());
    }

    #[test]
    fn sparse_4x4_cells_compact_by_row_and_skip_empty_rows() {
        let song = Song {
            notes: vec![note(48, 0), note(60, 1), note(72, 2)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        // Parts in cells 1, 4, and 9 (indices 0, 3, 8): row 1 has [1, 4], row 2 is empty and
        // skipped, row 3 has [9] -> two displayed rows of 2 and 1.
        let lane = [0, 3, 8];
        let grid = Grid::from_active(&lane);
        assert_eq!(grid.rows(), [2, 1]);
        let shown = Shown {
            grid,
            ..kept_shown(&song, &parts, &[true; 3], &lane, Screen::MAX_LANES, false)
        };
        let rows = screen.lane_rows(&shown).expect("two compacted rows");
        assert_eq!(rows, vec![vec![Some(0), Some(3)], vec![Some(8)]]);
        let (played, on) = Screen::row_parts(&shown, &rows[0]);
        let first = screen.row_shown(&shown, &rows[0], (&played, &on));
        assert_eq!(screen.lanes_kept(&first).1, vec![0, 3]);
        let (played, on) = Screen::row_parts(&shown, &rows[1]);
        let last = screen.row_shown(&shown, &rows[1], (&played, &on));
        assert_eq!(screen.lanes_kept(&last).1, vec![8]);
    }
    #[test]
    fn a_lane_of_drums_takes_a_row_of_its_own_and_falls_in_it() {
        // Two pianos, each on a lane of its own, and the drums on a third.
        let song = Song {
            notes: vec![note(60, 0), note(72, 1), note(38, DRUM_CHANNEL)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let drums = usize::from(parts.note_part[2]);
        let wrapped = Shown {
            grid: Grid::of(3, 1),
            ..kept_shown(&song, &parts, &[true; 3], &[0, 1, 2], 3, false)
        };
        let rows = screen.lane_rows(&wrapped).expect("rows");
        assert_eq!(
            rows,
            vec![vec![Some(0)], vec![Some(1)], vec![Some(2)]],
            "the lane of drums takes a row like any other"
        );
        // Its notes fall in its own row, which no shared strip takes from it.
        let drum_row = &rows[usize::from(wrapped.lane[drums])];
        let (played_row, lane_row) = Screen::row_parts(&wrapped, drum_row);
        let row = screen.row_shown(&wrapped, drum_row, (&played_row, &lane_row));
        let (lane_row, numbers) = screen.lanes_kept(&row);
        let played_kept = Screen::kept_played(&row, &numbers);
        let row = screen.kept_shown(row, &played_kept, &lane_row, &numbers);
        let kinds = screen.lane_kinds(&row);
        assert_eq!(kinds, [LaneKind::Drums]);
        let [_, by_part] = screen.sort_notes(row, &kinds, 0, 0);
        assert_eq!(by_part.notes[drums].len(), 1, "the hit falls in its row");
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
        let lane = [0; 2];
        let alone = kept_shown(&song, &parts, &[false; 2], &lane, 1, true);
        let grid = Shown {
            every_grid: true,
            grid_only: None,
            ..alone
        };
        let size = (2400.0, 900.0);
        let room = size.0;
        let width = screen.grid_width(&text, &grid, size);
        assert!(width < room, "it draws in less: {width} of {room}");
        let cells = screen.grid_cells(&text, &grid, size).expect("a grid");
        // Every box holds its keys and the frame around them, and no more.
        let layout = screen.grid_layout(&text, &grid, size).expect("a grid");
        // With no lane beside to take the rest, the grid stands in the middle of the stage.
        assert!(
            (layout.left * 2.0 + width - room).abs() <= 1.0,
            "{} from the left, {width} wide, in {room}",
            layout.left
        );
        for cell in &cells {
            assert!(
                cell.rect.x >= layout.left
                    && cell.rect.x + cell.rect.w <= layout.left + width + 0.5,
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
    fn the_grid_puts_each_part_in_a_box_while_every_part_is_alone() {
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
        let lane = [0; 3];
        let alone = kept_shown(&song, &parts, &[false; 3], &lane, 1, true);
        let grid = Shown {
            every_grid: true,
            grid_only: None,
            drums_always: false,
            ..alone
        };
        let cells = screen
            .grid_cells(&text, &grid, (1200.0, 700.0))
            .expect("a grid");
        let kinds: Vec<PartKind> = cells.iter().map(|c| c.kind).collect();
        assert_eq!(
            kinds,
            vec![PartKind::Keys, PartKind::Bass],
            "a box per melodic part"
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
            .grid_pads_row(&text, &grid, (1200.0, 700.0))
            .expect("a row of pads");
        assert_eq!((row.x, row.w), (0.0, 1200.0), "across the whole grid");
        assert!(
            row.h <= text.small().line_height() + Screen::PADS_ROOM,
            "a band one line of text tall"
        );
        assert!(!pads.detailed, "the six tracks, however wide");
        assert_eq!(pads.slots(), DrumTrack::ALL.len());
        assert_eq!(cells[0].rect.x, 0.0, "no strip at the left");
        for cell in &cells {
            assert!(
                cell.rect.y + cell.rect.h <= row.y,
                "{:?} is above the pads",
                cell.rect
            );
        }
        // Narrow, it is the same six drums.
        let (few, _) = screen
            .grid_pads_row(&text, &grid, (400.0, 700.0))
            .expect("a row of pads");
        assert!(!few.detailed);
        assert_eq!(few.slots(), DrumTrack::ALL.len());
        // Asked for the screen's own row of pads, the grid draws none, and its boxes take the
        // height that row would have cost them.
        let asked = Shown {
            drums_always: true,
            ..grid
        };
        assert_eq!(screen.grid_pads_row(&text, &asked, (1200.0, 700.0)), None);
        let taller = screen
            .grid_cells(&text, &asked, (1200.0, 700.0))
            .expect("a grid");
        let area = |cells: &[GridCell]| -> f32 { cells.iter().map(|c| c.rect.w * c.rect.h).sum() };
        assert!(area(&taller) > area(&cells), "the band is the screen's");
        // A box shows a single lane of its own parts, of keys for a melodic kind.
        let zeros = [0; 3];
        let shown = Screen::cell_shown(&grid, &cells[1], &zeros);
        assert_eq!(screen.lane_kinds(&shown), vec![LaneKind::Keys]);
        // Its notes are colored by part, whatever the scheme chosen for the lanes played.
        let by_octave = Shown {
            scheme: Scheme::Octave,
            ..grid
        };
        assert_eq!(
            Screen::cell_shown(&by_octave, &cells[1], &zeros).scheme,
            Scheme::Part
        );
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
            grid_drums: false,
            ..grid
        };
        let ahead = screen
            .box_lookahead(&fast, size, rect, Screen::grid_keys_h(rect.h))
            .expect("on");
        let whole = size.1 - Screen::keys_h_at(size.1, 1.0);
        let fall = rect.h - Screen::grid_keys_h(rect.h);
        let expected = screen.lookahead_us as f32 * fall / whole;
        assert!(
            (ahead as f32 - expected).abs() < 1_000.0,
            "{ahead} against {expected}"
        );
        assert!(ahead < screen.lookahead_us);
        // Off, there is no grid.
        assert!(screen.grid_cells(&text, &alone, (1200.0, 700.0)).is_none());
        // Even with a part played, All parts takes the whole stage on its own (never beside).
        let mut played = [false; 3];
        played[drums] = true;
        let with_played = Shown {
            played: &played,
            ..grid
        };
        assert_eq!(
            screen.grid_width(&text, &with_played, (1200.0, 700.0)),
            screen.grid_width(&text, &grid, (1200.0, 700.0)),
            "same width whether parts are played or not"
        );
        // Narrower, the row of pads narrows with the grid.
        let (narrow, row) = screen
            .grid_pads_row(&text, &grid, (600.0, 700.0))
            .expect("a row of pads");
        assert_eq!(
            (row.x, row.w),
            (0.0, 600.0),
            "across the grid, not the stage"
        );
        assert!(!narrow.detailed, "the six tracks in half the width too");
        // On a stage wider than its boxes need, the grid stands in the middle of it, and
        // its row of pads under it.
        let size = (2400.0, 700.0);
        let middle = screen.grid_cells(&text, &grid, size).expect("a grid");
        let width = screen.grid_width(&text, &grid, size);
        let (strip, row) = screen
            .grid_pads_placed(&text, &grid, size)
            .expect("a row of pads");
        assert!(middle[0].rect.x > 0.0, "{:?}", middle[0].rect);
        assert!((middle[0].rect.x * 2.0 + width - size.0).abs() <= 1.0);
        assert_eq!((row.x, row.w), (middle[0].rect.x, width), "under the grid");
        assert_eq!(strip.x, row.x);
        // Two parts of one kind are two boxes, in part order, each holding its own part alone:
        // the pianos no longer share a keyboard.
        let pianos = Song {
            notes: vec![note(36, 0), note(64, 1), note(38, 9)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&pianos);
        let screen = Screen::for_song(&pianos, &parts, 0);
        let two = kept_shown(&pianos, &parts, &[false; 3], &lane, 1, true);
        let two = Shown {
            every_grid: true,
            grid_only: None,
            ..two
        };
        let cells = screen
            .grid_cells(&text, &two, (1200.0, 700.0))
            .expect("a grid");
        assert_eq!(cells.len(), 2, "a box per piano");
        assert!(cells.iter().all(|c| c.kind == PartKind::Keys));
        let held = |cell: &GridCell| -> Vec<usize> {
            (0..cell.parts.len()).filter(|&p| cell.parts[p]).collect()
        };
        assert_eq!(held(&cells[0]), [0]);
        assert_eq!(held(&cells[1]), [1]);
        // Each box is named after its part, over the notes rather than on a chip that would hide
        // them, cut short where its box is narrow, its picture kept room after the name.
        let words = overlay(3);
        let side = Screen::note_side(&text);
        let small = text.small();
        assert_eq!(
            Screen::grid_chip(&cells[0], &words, small, (1200.0, side)),
            Chip::Over("Electric Grand Piano 0".into())
        );
        let Chip::Over(narrow) = Screen::grid_chip(&cells[1], &words, small, (120.0, side)) else {
            panic!("a part's name is over the notes");
        };
        assert!(narrow.ends_with('\u{2026}'), "{narrow}");
        assert!(
            small.width(&narrow) + 6.0 * LABEL_PAD + side <= 120.0,
            "{narrow}"
        );
        // A family alone has boxes for its own parts only: one piano is no grid at all.
        assert_eq!(screen.grid_parts_of(&[true, true, false]), 2);
        assert_eq!(
            screen.grid_parts_of(&[false, true, true]),
            1,
            "the drums have no keys"
        );
        let family = [true, true, false];
        let alone = Shown {
            grid_only: Some(&family),
            ..two
        };
        assert_eq!(
            screen
                .grid_cells(&text, &alone, (1200.0, 700.0))
                .map(|c| c.len()),
            Some(2)
        );
        assert_eq!(
            screen.grid_pads_row(&text, &alone, (1200.0, 700.0)),
            None,
            "a family alone leaves the drums out"
        );
        let one = [true, false, false];
        let one = Shown {
            grid_only: Some(&one),
            ..two
        };
        assert!(screen.grid_cells(&text, &one, (1200.0, 700.0)).is_none());
        // A song of a single melodic part keeps the one lane, drums or no drums: it shows the
        // same, the keys with the drum strip beside them.
        let piano = Song {
            notes: vec![note(64, 0), note(38, 9)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&piano);
        let screen = Screen::for_song(&piano, &parts, 0);
        let lone = kept_shown(&piano, &parts, &[false; 2], &lane[..2], 1, true);
        let lone = Shown {
            every_grid: true,
            grid_only: None,
            ..lone
        };
        assert!(screen.grid_cells(&text, &lone, (1200.0, 700.0)).is_none());
    }

    #[test]
    fn the_drums_can_be_a_box_of_the_grid_with_their_hits_falling() {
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
        let lane = [0; 3];
        let alone = kept_shown(&song, &parts, &[false; 3], &lane, 1, true);
        let boxed = Shown {
            every_grid: true,
            grid_only: None,
            grid_drums: true,
            drums_always: false,
            ..alone
        };
        let size = (1200.0, 700.0);
        let cells = screen.grid_cells(&text, &boxed, size).expect("a grid");
        let kinds: Vec<PartKind> = cells.iter().map(|c| c.kind).collect();
        assert_eq!(
            kinds,
            vec![PartKind::Keys, PartKind::Bass, PartKind::Drums],
            "the drums last"
        );
        let drums = (0..3).find(|&i| screen.drum_parts[i]).expect("a drum part");
        assert_eq!(
            cells[2].parts,
            (0..3).map(|i| i == drums).collect::<Vec<_>>(),
            "the drum box holds the drum part alone"
        );
        // Its box is a lane of drums, its hits falling in tracks, as on a lane given to them.
        let zeros = [0; 3];
        let shown = Screen::cell_shown(&boxed, &cells[2], &zeros);
        assert_eq!(screen.lane_kinds(&shown), vec![LaneKind::Drums]);
        // Its pads are the box's own, so the grid keeps no row of pads under the boxes, and the
        // screen none either.
        assert_eq!(screen.grid_pads_row(&text, &boxed, size), None);
        assert_eq!(screen.pads_band(&text, &boxed, size, true), None);
        // Nor when the drums are asked for always: the box shows them already.
        let asked = Shown {
            drums_always: true,
            ..boxed
        };
        assert_eq!(screen.pads_band(&text, &asked, size, true), None);
        // A pad of the box mutes its drum as any pad does: the kick's, at the box's foot.
        let rect = cells[2].rect;
        let foot = rect.y + rect.h - Screen::grid_keys_h(rect.h) / 2.0;
        let kick = (DrumTrack::ALL.iter())
            .position(|&track| track == DrumTrack::Kick)
            .expect("a kick");
        let tracks = DrumTrack::ALL.len() as f32;
        let x = rect.x + rect.w * (kick as f32 + 0.5) / tracks;
        assert_eq!(
            screen.pad_hit(&text, size, boxed, 0, (x, foot)),
            Some(DrumTrack::Kick)
        );
        // Off, the drums are the row of pads again, in no box.
        let pads = Shown {
            grid_drums: false,
            ..boxed
        };
        let cells = screen.grid_cells(&text, &pads, size).expect("a grid");
        assert!(cells.iter().all(|cell| cell.kind != PartKind::Drums));
        assert!(screen.grid_pads_row(&text, &pads, size).is_some());
        // A song of one melodic part and drums is a grid of two with the box, and the one lane
        // without it.
        let piano = Song {
            notes: vec![note(64, 0), note(38, 9)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&piano);
        let screen = Screen::for_song(&piano, &parts, 0);
        let one = kept_shown(&piano, &parts, &[false; 2], &lane[..2], 1, true);
        let one = Shown {
            every_grid: true,
            grid_only: None,
            grid_drums: true,
            ..one
        };
        let kinds: Vec<PartKind> = (screen.grid_cells(&text, &one, size).expect("a grid"))
            .iter()
            .map(|c| c.kind)
            .collect();
        assert_eq!(kinds, vec![PartKind::Keys, PartKind::Drums]);
        let off = Shown {
            grid_drums: false,
            ..one
        };
        assert!(screen.grid_cells(&text, &off, size).is_none());
    }

    #[test]
    fn the_cursor_parts_lane_is_framed_only_when_played_beside_others() {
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
        let mut lane = vec![0; 3];
        lane[melodic[1]] = 1;
        let all = [true; 3];
        // Each melodic part's own lane, with two drawn.
        assert_eq!(
            screen.cursor_lane(Some(melodic[0]), &all, &lane, &[LaneKind::Keys; 2]),
            Some(0)
        );
        assert_eq!(
            screen.cursor_lane(Some(melodic[1]), &all, &lane, &[LaneKind::Keys; 2]),
            Some(1)
        );
        // A part not played frames nothing.
        let mut played = all;
        played[melodic[1]] = false;
        assert_eq!(
            screen.cursor_lane(Some(melodic[1]), &played, &lane, &[LaneKind::Keys; 2]),
            None
        );
        assert_eq!(
            screen.cursor_lane(Some(melodic[0]), &played, &lane, &[LaneKind::Keys; 2]),
            Some(0)
        );
        // The drums fall on no lane; no cursor, no frame.
        assert_eq!(
            screen.cursor_lane(Some(drums), &all, &lane, &[LaneKind::Keys; 2]),
            None
        );
        assert_eq!(
            screen.cursor_lane(None, &all, &lane, &[LaneKind::Keys; 2]),
            None
        );
        // One lane drawn needs no telling.
        assert_eq!(
            screen.cursor_lane(Some(melodic[1]), &all, &[0; 3], &[LaneKind::Keys]),
            None
        );
    }

    #[test]
    fn each_lane_shows_the_pictures_of_its_played_parts() {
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
            // Every part on lane 2, the last of two, or past it.
            line.lane = if i == 0 { 1 } else { 5 };
        }
        let icons = screen.lane_icons(&lines, 2);
        assert!(icons[0].is_empty(), "{icons:?}");
        let expected: Vec<Icon> = (0..count)
            .filter(|&i| i != drums && i != 1)
            .map(|i| (i, kinds[i], (200, 100, 50), Sound::Heard, None))
            .collect();
        assert_eq!(
            icons[1], expected,
            "the drums fall on no lane; an unplayed part shows none"
        );
        // Nothing played: nothing falls, so no lane shows a picture.
        for line in &mut lines {
            line.played = false;
        }
        let icons = screen.lane_icons(&lines, 2);
        assert!(
            icons.iter().all(Vec::is_empty),
            "nothing played, no pictures: {icons:?}"
        );
    }

    #[test]
    fn all_parts_marks_the_pictures_of_parts_on_a_lane_in_its_color() {
        let song = Song {
            notes: vec![note(36, 0), note(64, 1)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let mut lines = overlay(parts.parts.len()).parts;
        // The first on lane 3, the last of three; the second on lane 5, past it; the second
        // not played.
        lines[0].played = true;
        lines[0].lane = 2;
        lines[1].played = false;
        lines[1].lane = 4;
        let marks: Vec<Option<Rgb>> = screen
            .every_icons(&lines, 3, false)
            .iter()
            .map(|&(.., mark)| mark.map(|m| m.color))
            .collect();
        assert_eq!(marks, [Some(Screen::lane_color(2, 3)), None]);
        // Played past the last lane: it falls on the last, and takes its color.
        lines[1].played = true;
        let corner = on_lane(&lines[1], 3, false).expect("on a lane");
        assert_eq!(corner.color, Screen::lane_color(2, 3));
        assert_eq!(corner.letter, None, "numbered lanes have no letter");
    }

    #[test]
    fn a_parts_picture_says_whether_it_is_muted_soloed_or_left_out() {
        let mut lines = overlay(3).parts;
        assert_eq!(Sound::of(&lines[0], &lines), Sound::Heard);
        lines[0].muted = true;
        lines[1].solo = true;
        assert_eq!(Sound::of(&lines[0], &lines), Sound::Muted);
        assert_eq!(Sound::of(&lines[1], &lines), Sound::Soloed);
        assert_eq!(Sound::of(&lines[2], &lines), Sound::LeftOut);
        lines[0].solo = true;
        assert_eq!(
            Sound::of(&lines[0], &lines),
            Sound::Muted,
            "a muted part stays silent when soloed"
        );
    }

    #[test]
    fn all_parts_writes_a_lettered_lanes_letter_in_the_corner_where_it_fits() {
        let mut lines = overlay(2).parts;
        lines[0].played = true;
        lines[0].lane = 3;
        let corner = on_lane(&lines[0], Letter::COUNT as u8, true).expect("on lane D");
        let d = Letter::parse("D").unwrap();
        assert_eq!(corner.color, d.color(), "the letter's color");
        assert_eq!(corner.letter, Some(d));
        // A picture the size of a big label's has room for the letter; a small one does not,
        // and keeps the color alone.
        let big = corner_square(FRect::new(0.0, 0.0, 24.0, 24.0));
        assert!(big.w >= CORNER_LETTER_MIN, "{big:?}");
        assert_eq!(corner_letter(corner, big), Some(d));
        let small = corner_square(FRect::new(0.0, 0.0, 12.0, 12.0));
        assert!(small.w < CORNER_LETTER_MIN, "{small:?}");
        assert_eq!(corner_letter(corner, small), None);
        // The square keeps to the picture's lower right, a pixel past it.
        assert_eq!(big.x + big.w, 25.0);
        assert_eq!(big.y + big.h, 25.0);
        // A part on no lane has no mark.
        lines[1].played = false;
        assert_eq!(on_lane(&lines[1], Letter::COUNT as u8, true), None);
    }

    #[test]
    fn a_click_anywhere_in_a_lane_finds_its_parts() {
        let screen = Screen::default();
        *screen.lane_spots.borrow_mut() = vec![
            (FRect::new(0.0, 10.0, 100.0, 300.0), vec![0, 2]),
            (FRect::new(100.0, 10.0, 100.0, 300.0), vec![1]),
        ];
        assert_eq!(screen.lane_box_hit(50.0, 150.0), Some(vec![0, 2]));
        assert_eq!(screen.lane_box_hit(150.0, 150.0), Some(vec![1]));
        assert_eq!(screen.lane_box_hit(50.0, 5.0), None, "above the notes");
        assert_eq!(screen.lane_box_hit(50.0, 320.0), None, "over the keys");
        assert_eq!(screen.lane_box_hit(250.0, 150.0), None, "past the lanes");
    }

    #[test]
    fn each_lane_has_its_own_color() {
        // One lane: the first lane's own color, whatever a part's lane says.
        assert_eq!(Screen::lane_color(0, 1), Screen::LANE_COLORS[0]);
        assert_eq!(Screen::lane_color(2, 1), Screen::LANE_COLORS[0]);
        // A lane's color is fixed by its number, not by how many lanes there are.
        assert_eq!(Screen::lane_color(1, 2), Screen::LANE_COLORS[1]);
        assert_eq!(Screen::lane_color(1, 5), Screen::LANE_COLORS[1]);
        // A part on a lane past the last falls on the last, and takes its color.
        assert_eq!(Screen::lane_color(7, 3), Screen::LANE_COLORS[2]);
        let colors = Screen::LANE_COLORS;
        for (i, a) in colors.iter().enumerate() {
            assert!(
                !colors[i + 1..].contains(a),
                "lane {} shares its color",
                i + 1
            );
        }
        // The six lettered lanes take their letters' colors, as do their chips and badges.
        for letter in Letter::ALL {
            let lane = letter.index() as u8;
            assert_eq!(
                Screen::lane_color(lane, Letter::COUNT as u8),
                letter.color(),
                "{letter}"
            );
            assert_eq!(
                Screen::LANE_COLORS[letter.index()],
                letter.color(),
                "{letter}"
            );
        }
    }

    #[test]
    fn the_lanes_share_a_key_width_and_split_the_room_by_their_keys() {
        let main = KeyRange {
            first: 36,
            last: 72,
        };
        let second = KeyRange {
            first: 60,
            last: 72,
        };
        let boards = lay_out_lanes(&[main, second], &[], 100.0, 1016.0, 1000.0);
        let [a, b] = &boards[..] else {
            panic!("two lanes: {boards:?}");
        };
        assert_eq!(a.white_width(), b.white_width());
        // 22 white keys and 8: 1000 pixels after the gap.
        assert!((a.white_width() - 1000.0 / 30.0).abs() < 1e-3);
        let end = a.span(72).map(|s| s.x + s.w).expect("C5");
        let start = b.span(60).expect("C4").x;
        assert!((start - end - Screen::LANE_GAP).abs() < 1e-3);
        assert!((b.span(72).map(|s| s.x + s.w).expect("C5") - 1116.0).abs() < 1e-3);
        // Capped keys: the lanes are centered together.
        let boards = lay_out_lanes(&[main, second], &[], 0.0, 1016.0, 20.0);
        let left = boards[0].span(36).expect("C2").x;
        let right = boards[1].span(72).map(|s| s.x + s.w).expect("C5");
        assert!((left - (1016.0 - right)).abs() < 1e-3, "{left} {right}");
        // Three: two gaps, every key as wide, left to right.
        let boards = lay_out_lanes(&[main, second, second], &[], 0.0, 1032.0, 1000.0);
        assert_eq!(boards.len(), 3);
        assert!((boards[0].white_width() - 1000.0 / 38.0).abs() < 1e-3);
        assert!(
            boards
                .iter()
                .all(|b| b.white_width() == boards[0].white_width())
        );
        let third = boards[2].span(60).expect("C4").x;
        let second_end = boards[1].span(72).map(|s| s.x + s.w).expect("C5");
        assert!((third - second_end - Screen::LANE_GAP).abs() < 1e-3);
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

    #[test]
    fn combined_timeline_merges_only_included_parts_and_normalizes_to_their_busiest() {
        let mut notes = Vec::new();
        // Part 0 (ch 0): 1 note starting in bin 0 and held through bin 1.
        notes.push(pm_song::Note {
            start_us: 0,
            end_us: 2_000,
            ..note(60, 0)
        });
        // Part 1 (ch 1): 4 notes starting in bin 10.
        for k in 0..4 {
            notes.push(pm_song::Note {
                start_us: 10_000 + k * 100,
                end_us: 10_500 + k * 100,
                ..note(64, 1)
            });
        }
        // Part 2 (ch 2): 16 notes starting in bin 20 (excluded from the lanes).
        for k in 0..16 {
            notes.push(pm_song::Note {
                start_us: 20_000 + k * 20,
                end_us: 20_500 + k * 20,
                ..note(67, 2)
            });
        }
        let song = Song {
            notes,
            duration_us: 384_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);

        // No parts included -> all zeroes.
        assert!(
            screen
                .combined_timeline(&song, &[false, false, false], 384)
                .iter()
                .all(|&h| h == 0.0)
        );

        // Parts 0 and 1 combined, part 2 excluded: bin 10 (4 onsets) is the busiest -> 1.0,
        // bin 0 (1 onset) is lower, bin 1 (held) is TIMELINE_HELD, bin 20 (part 2) is 0.0.
        let combined = screen.combined_timeline(&song, &[true, true, false], 384);
        assert_eq!(combined.len(), 384);
        assert!((combined[10] - 1.0).abs() < 1e-6, "busiest included bin");
        assert!(
            (combined[0] - (TIMELINE_HELD + (1.0 - TIMELINE_HELD) * 0.5)).abs() < 1e-6,
            "1 of 4 onsets -> sqrt(1/4) = 0.5"
        );
        assert_eq!(combined[1], TIMELINE_HELD, "held stretch");
        assert_eq!(combined[20], 0.0, "excluded part is not counted");

        // Changing bin count recomputes to the requested resolution.
        let finer = screen.combined_timeline(&song, &[true, true, false], 768);
        assert_eq!(finer.len(), 768);
        assert!(finer[20] > 0.0, "bin 10 at 384 maps to bin 20 at 768");
    }

    #[test]
    fn hidden_lanes_are_skipped_without_moving_their_parts() {
        let song = Song {
            notes: vec![note(60, 0), note(48, 1)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let played = [true, true];
        let lane = [0, 1];
        let hidden = [true, false];
        let shown = Shown {
            lane_hidden: &hidden,
            ..kept_shown(&song, &parts, &played, &lane, 2, false)
        };
        let (kept_col, numbers) = screen.lanes_kept(&shown);
        let kept_played = Screen::kept_played(&shown, &numbers);
        assert_eq!(numbers, vec![1], "only lane 2 is kept");
        assert_eq!(
            kept_played,
            vec![false, true],
            "part on hidden lane 1 does not fall on lane 2"
        );
        assert_eq!(kept_col[1], 0);

        // Hiding every lane leaves none drawn.
        let all_hidden = [true, true];
        let shown = Shown {
            lane_hidden: &all_hidden,
            ..kept_shown(&song, &parts, &played, &lane, 2, false)
        };
        let (_, numbers) = screen.lanes_kept(&shown);
        let kept_played = Screen::kept_played(&shown, &numbers);
        assert!(numbers.is_empty());
        assert_eq!(kept_played, vec![false, false]);
    }

    #[test]
    fn lettered_lanes_are_drawn_while_they_exist_in_letter_order() {
        use LaneKind::{Chords, Keys, Lyrics};
        // A bass and a tune, and words; no chart.
        let song = Song {
            notes: vec![note(48, 0), note(72, 1)],
            duration_us: 100_000,
            lyrics: vec![pm_song::LyricLine {
                start_us: 0,
                end_us: 50_000,
                page: 0,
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
            chords: None,
            two_lines: false,
            sheet: None,
            capo: LaneCapo::NONE,
            written: true,
        };
        // A: the bass. B: chords detected, no part on it. C: the tune, hidden. D: the lyrics.
        // E: the chart's chords, though the song has none. F: no lane.
        let on = [true, true, true, true, true, false];
        let hidden = [false, false, true, false, false, false];
        let types = [
            LaneType::Notes,
            LaneType::Detected,
            LaneType::Notes,
            LaneType::Notes,
            LaneType::Chart,
            LaneType::Notes,
        ];
        let (played, lane) = ([true, true], [0u8, 2]);
        let shown = Shown {
            lanes_on: Some(&on),
            lane_hidden: &hidden,
            lane_types: &types,
            lyrics: Some(view),
            lyrics_lane: Some(3),
            ..kept_shown(&song, &parts, &played, &lane, Letter::COUNT as u8, false)
        };
        let (kept_lane, numbers) = screen.lanes_kept(&shown);
        assert_eq!(
            numbers,
            [0, 1, 3, 4],
            "A, B, D and E: C is hidden and F is none"
        );
        assert_eq!(
            Screen::kept_played(&shown, &numbers),
            [true, false],
            "the tune on hidden C falls on no other lane"
        );
        assert_eq!(kept_lane[0], 0);
        let stage = stage_of(&screen, shown, 1280.0);
        assert_eq!(stage.kinds, [Keys, Chords, Lyrics, Chords]);
        // The lane of the chart's chords, with no chart, has none to show: it says so.
        let played_kept = Screen::kept_played(&shown, &numbers);
        let kept = screen.kept_shown(shown, &played_kept, &kept_lane, &numbers);
        assert!(screen.lane_voicing(kept, 3).is_none());
        // Inferred from the parts, as numbered lanes are, the lanes of chords with no part go.
        let inferred = Shown {
            lanes_on: None,
            ..shown
        };
        assert_eq!(screen.lanes_kept(&inferred).1, [0, 3]);
        // With no lane at all, one lane stands empty, and is no lettered lane to label.
        let none = [false; Letter::COUNT];
        let bare = Shown {
            lanes_on: Some(&none),
            played: &[false, false],
            ..shown
        };
        assert_eq!(screen.lanes_kept(&bare).1, [0]);
    }

    #[test]
    fn six_lettered_lanes_stand_on_one_row() {
        // Six tunes, each on a lane of its own, A to F.
        let song = Song {
            notes: (0..6).map(|c| note(48 + 5 * c, c)).collect(),
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        assert_eq!(parts.parts.len(), 6, "{parts:?}");
        let screen = Screen::for_song(&song, &parts, 0);
        let on = [true; Letter::COUNT];
        let played = [true; 6];
        // Note `n`'s part on lane `n`.
        let mut lane = [0u8; 6];
        for (n, &part) in parts.note_part.iter().enumerate() {
            lane[usize::from(part)] = n as u8;
        }
        let shown = Shown {
            lanes_on: Some(&on),
            grid: Grid::default(),
            ..kept_shown(&song, &parts, &played, &lane, Letter::COUNT as u8, false)
        };
        assert!(screen.lane_rows(&shown).is_none(), "one row, never wrapped");
        let stage = stage_of(&screen, shown, 1920.0);
        assert_eq!(stage.boards.len(), 6);
        for pair in stage.boards.windows(2) {
            assert!(
                pair[0].edges().1 < pair[1].edges().0,
                "left to right, side by side"
            );
        }
        // A grid of more rows still wraps, and the grids stand as they did.
        let two = Shown {
            grid: Grid::of(6, 0),
            ..shown
        };
        assert_eq!(screen.lane_rows(&two).map(|rows| rows.len()), Some(2));
        let side_by_side = Shown {
            grid: Grid::of(2, 0),
            ..kept_shown(&song, &parts, &played, &[0, 1, 0, 1, 0, 1], 2, false)
        };
        assert!(screen.lane_rows(&side_by_side).is_none());
        let stacked = Shown {
            grid: Grid::of(2, 1),
            ..side_by_side
        };
        assert_eq!(
            screen.lane_rows(&stacked),
            Some(vec![vec![Some(0)], vec![Some(1)]])
        );
    }

    #[test]
    fn a_lettered_lanes_label_is_its_letters_badge_in_its_color() {
        let c = Letter::parse("C").unwrap();
        assert_eq!(Chip::of_lane(2, true), Chip::Letter(c));
        assert_eq!(Screen::lane_color(2, Letter::COUNT as u8), c.color());
        // Numbered lanes keep their number from 1.
        assert_eq!(Chip::of_lane(2, false), Chip::Words("3".into()));
        // Past the letters there is no badge.
        assert_eq!(Chip::of_lane(7, true), Chip::Words("8".into()));
    }

    #[test]
    fn a_staff_lane_of_chords_with_no_part_takes_its_clef_from_its_chords_source() {
        // A low part and a high one: together, low.
        let song = Song {
            notes: vec![note(40, 0), note(43, 0), note(76, 1)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let low = usize::from(parts.note_part[0]);
        let high = usize::from(parts.note_part[2]);
        let clef = |kind: LaneType, chord_part: Option<usize>, on: &[usize]| {
            let types = [kind];
            let shown = Shown {
                lane_types: &types,
                chord_part,
                ..kept_shown(&song, &parts, &[false, false], &[0, 0], 1, false)
            };
            screen.auto_clef(&shown, 0, on)
        };
        assert_eq!(
            clef(LaneType::Detected, None, &[]),
            Clef::Bass,
            "every part"
        );
        assert_eq!(clef(LaneType::ChordPart, Some(high), &[]), Clef::Treble);
        assert_eq!(clef(LaneType::ChordPart, Some(low), &[]), Clef::Bass);
        assert_eq!(clef(LaneType::Chart, None, &[]), Clef::Treble, "the chart");
        // A part on the lane decides, as before.
        assert_eq!(clef(LaneType::Detected, None, &[high]), Clef::Treble);
    }

    #[test]
    fn a_lane_of_detected_chords_with_no_part_shows_the_songs_chords() {
        // A bass holding C under a tune of E then G.
        let timed = |key, channel, start_us, end_us| pm_song::Note {
            start_us,
            end_us,
            ..note(key, channel)
        };
        let song = Song {
            notes: vec![
                timed(48, 0, 0, 2_000_000),
                timed(64, 1, 0, 1_000_000),
                timed(67, 1, 1_000_000, 2_000_000),
            ],
            duration_us: 2_000_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        // Only lane B, of chords detected, and no part played.
        let on = [false, true, false, false, false, false];
        let types = [LaneType::Notes, LaneType::Detected];
        let shown = Shown {
            lanes_on: Some(&on),
            lane_types: &types,
            ..kept_shown(&song, &parts, &[false, false], &[0, 0], 6, false)
        };
        let (lane, numbers) = screen.lanes_kept(&shown);
        assert_eq!(numbers, [1]);
        let played = Screen::kept_played(&shown, &numbers);
        let kept = screen.kept_shown(shown, &played, &lane, &numbers);
        let voicing = screen.lane_voicing(kept, 0).expect("the song's chords");
        assert_eq!(voicing.chords[0].name, "C");
        let stage = screen.stage(kept, (1280.0, 720.0), 0);
        assert_eq!(stage.kinds, [LaneKind::Chords]);
        assert_eq!(stage.boards[0].range(), voicing.range, "its chords' keys");
        // A tune alone names no chord: the lane says it has none.
        let tune = Song {
            notes: vec![
                timed(64, 0, 0, 1_000_000),
                timed(67, 0, 1_000_000, 2_000_000),
            ],
            duration_us: 2_000_000,
            ..Song::default()
        };
        let tune_parts = Parts::automatic(&tune);
        let alone = Screen::for_song(&tune, &tune_parts, 0);
        let shown = Shown {
            lanes_on: Some(&on),
            lane_types: &types,
            ..kept_shown(&tune, &tune_parts, &[false], &[0], 6, false)
        };
        let (lane, numbers) = alone.lanes_kept(&shown);
        let played = Screen::kept_played(&shown, &numbers);
        let kept = alone.kept_shown(shown, &played, &lane, &numbers);
        assert!(alone.lane_voicing(kept, 0).is_none());
    }

    #[test]
    fn a_lane_of_notes_on_a_staff_draws_its_notes_there_and_none_fall() {
        // A tune, a bass and drums, each a part of its own.
        let song = Song {
            notes: vec![note(72, 0), note(40, 1), note(36, DRUM_CHANNEL)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let part = |i: usize| usize::from(parts.note_part[i]);
        let (tune, bass, drums) = (part(0), part(1), part(2));
        let screen = Screen::for_song(&song, &parts, 0);
        // The tune on A, drawn on a staff; the bass on B, on keys; the drums alone on C, set to
        // a staff, which they cannot be drawn on.
        let mut lane = vec![0u8; parts.parts.len()];
        lane[bass] = 1;
        lane[drums] = 2;
        let played = vec![true; parts.parts.len()];
        let instruments = [
            LaneInstrument::Staff,
            LaneInstrument::Keys,
            LaneInstrument::Staff,
        ];
        let shown = Shown {
            lane_instruments: &instruments,
            ..kept_shown(&song, &parts, &played, &lane, 3, false)
        };
        let kinds = screen.lane_kinds(&shown);
        assert_eq!(kinds, [LaneKind::Staff, LaneKind::Keys, LaneKind::Drums]);
        assert!(!LaneKind::Staff.keyed());
        // Nothing falls on the staff lane: its notes are drawn on the staff.
        let [_, falling] = screen.sort_notes(shown, &kinds, 0, 0);
        assert!(falling.notes[tune].is_empty());
        assert_eq!(falling.notes[bass].len(), 1);
        // A guitar kept from a lane of chords turned to notes draws keys.
        let guitar = [LaneInstrument::Guitar];
        let shown = Shown {
            lane_instruments: &guitar,
            ..kept_shown(&song, &parts, &played, &[0, 0, 0], 1, false)
        };
        assert_eq!(screen.lane_kinds(&shown), [LaneKind::Keys]);
        // The staff's reach is the tune's, worked out once.
        let reach = screen.staff_reach(&[tune], None);
        assert_eq!(reach.all, Some((72, 72)));
        assert!(Rc::ptr_eq(&reach, &screen.staff_reach(&[tune], None)));
        // Written an octave up, it is another.
        let up = screen.staff_reach(&[tune], Some(Clef::Treble));
        assert_eq!(up.all, Some((84, 84)));
        assert!(Rc::ptr_eq(&reach, &screen.staff_reach(&[tune], None)));
    }

    /// The stage a lane's box of the layout draws, `rect` big, as [`Screen::draw_boxes`] lays
    /// it out: lane `number` alone, its keys stretched across the box.
    fn box_stage(screen: &Screen, shown: Shown, number: u8, rect: FRect) -> Stage {
        let row = [Some(number)];
        let (played, lane) = Screen::row_parts(&shown, &row);
        let boxed = screen.box_shown(&shown, &row, (&played, &lane));
        screen.box_stretch.set(true);
        let (kept_lane, numbers) = screen.lanes_kept(&boxed);
        let kept_played = Screen::kept_played(&boxed, &numbers);
        let kept = screen.kept_shown(boxed, &kept_played, &kept_lane, &numbers);
        let stage = screen.stage(kept, (rect.w, rect.h), 0);
        screen.box_stretch.set(false);
        stage
    }

    /// A bass on lane A and a tune on lane B, lettered: the song, its parts, and each part's
    /// lane.
    fn two_lettered() -> (Song, Parts, Vec<u8>) {
        let song = Song {
            notes: vec![note(48, 0), note(72, 1)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let mut lane = vec![0u8; parts.parts.len()];
        lane[usize::from(parts.note_part[1])] = 1;
        (song, parts, lane)
    }

    fn same_rect(a: FRect, b: FRect) -> bool {
        [(a.x, b.x), (a.y, b.y), (a.w, b.w), (a.h, b.h)]
            .iter()
            .all(|(p, q)| (p - q).abs() < 1e-3)
    }

    #[test]
    fn each_lettered_lane_stands_in_its_box_of_the_layout() {
        let (song, parts, lane) = two_lettered();
        let screen = Screen::for_song(&song, &parts, 0);
        let on = [true, true, false, false, false, false];
        let played = vec![true; parts.parts.len()];
        let layout = Layout::parse("A|B").unwrap();
        let size = (1280.0, 720.0);
        let shown = Shown {
            lanes_on: Some(&on),
            layout: Some(&layout),
            ..kept_shown(&song, &parts, &played, &lane, Letter::COUNT as u8, false)
        };
        let boxes = screen.lane_boxes(&shown, size).expect("boxes");
        let whole = FRect::new(0.0, 0.0, size.0, size.1);
        let expected = layout.rects(whole, |_| true, Screen::BOX_GAP);
        assert_eq!(boxes.len(), 2);
        for ((letter, number, rect), (l, r)) in boxes.iter().zip(&expected) {
            assert_eq!(letter, l);
            assert_eq!(usize::from(*number), letter.index());
            assert!(same_rect(*rect, *r), "{rect:?} vs {r:?}");
        }
        let (a, b) = (boxes[0].2, boxes[1].2);
        assert!(
            (a.x + a.w + Screen::BOX_GAP - b.x).abs() < 1e-3,
            "side by side"
        );
        assert!((a.h - size.1).abs() < 1e-3 && (b.h - size.1).abs() < 1e-3);

        // A hidden lane's box closes up: the other takes the whole stage.
        let hidden = [false, true];
        let one = Shown {
            lane_hidden: &hidden,
            ..shown
        };
        let boxes = screen.lane_boxes(&one, size).expect("boxes");
        assert_eq!(boxes.len(), 1);
        assert_eq!(boxes[0].0, Letter::A);
        assert!(same_rect(boxes[0].2, whole));

        // No boxes without a layout, with All parts, with numbered lanes, or with a
        // layout holding none of the lanes drawn: the lanes stand on their row as before.
        let none = Shown {
            layout: None,
            ..shown
        };
        assert!(screen.lane_boxes(&none, size).is_none());
        let every = Shown {
            every: true,
            ..shown
        };
        assert!(screen.lane_boxes(&every, size).is_none());
        let numbered = Shown {
            lanes_on: None,
            ..shown
        };
        assert!(screen.lane_boxes(&numbered, size).is_none());
        let elsewhere = Layout::parse("C").unwrap();
        let stray = Shown {
            layout: Some(&elsewhere),
            ..shown
        };
        assert!(screen.lane_boxes(&stray, size).is_none());

        // The boxes are the lanes shown, as the app's `Lanes::shown` says: a lane that is there
        // and not hidden. Lane A gone (its box kept for its comeback) and B hidden leave none,
        // though the stage still draws one empty lane in A's place.
        let gone = [false, true, false, false, false, false];
        let hidden_b = [false, true];
        let none_shown = Shown {
            lanes_on: Some(&gone),
            lane_hidden: &hidden_b,
            ..shown
        };
        assert_eq!(screen.lanes_kept(&none_shown).1, vec![0], "A stands empty");
        assert!(screen.lane_boxes(&none_shown, size).is_none());
    }

    #[test]
    fn a_boxs_keys_fill_its_width_capped_against_their_height_and_centered() {
        let (song, parts, lane) = two_lettered();
        let screen = Screen::for_song(&song, &parts, 0);
        let on = [true, true, false, false, false, false];
        let played = vec![true; parts.parts.len()];
        for (text, size, fills) in [
            ("A|B", (1280.0, 720.0), true),
            ("A/B", (6000.0, 720.0), false),
        ] {
            let layout = Layout::parse(text).unwrap();
            let shown = Shown {
                lanes_on: Some(&on),
                layout: Some(&layout),
                ..kept_shown(&song, &parts, &played, &lane, Letter::COUNT as u8, false)
            };
            for (_, number, rect) in screen.lane_boxes(&shown, size).expect("boxes") {
                let stage = box_stage(&screen, shown, number, rect);
                assert_eq!(stage.kinds, [LaneKind::Keys]);
                let board = &stage.boards[0];
                let whites = f32::from(board.range().white_keys());
                let cap = Screen::stretched_white(screen.keys_h(rect.h));
                let w = rect.w.min(whites * cap);
                let (left, right) = board.edges();
                assert!(
                    (right - left - w).abs() < 1e-2,
                    "{text}: {left}..{right} vs {w}"
                );
                assert!(
                    ((left + right) / 2.0 - rect.w / 2.0).abs() < 1e-2,
                    "centered"
                );
                assert_eq!(
                    (w - rect.w).abs() < 1e-2,
                    fills,
                    "{text}: {w} of {}",
                    rect.w
                );
            }
        }
    }

    #[test]
    fn a_lane_of_drums_in_a_box_falls_in_tracks_across_it() {
        let song = Song {
            notes: vec![note(60, 0), note(36, DRUM_CHANNEL)],
            duration_us: 100_000,
            ..Song::default()
        };
        let parts = Parts::automatic(&song);
        let screen = Screen::for_song(&song, &parts, 0);
        let drums = usize::from(parts.note_part[1]);
        let mut lane = vec![0u8; parts.parts.len()];
        lane[drums] = 1;
        let played = vec![true; parts.parts.len()];
        let on = [true, true, false, false, false, false];
        let layout = Layout::parse("A|B").unwrap();
        let size = (1280.0, 720.0);
        let shown = Shown {
            lanes_on: Some(&on),
            layout: Some(&layout),
            ..kept_shown(&song, &parts, &played, &lane, Letter::COUNT as u8, false)
        };
        let boxes = screen.lane_boxes(&shown, size).expect("boxes");
        let (_, number, rect) = boxes[1];
        let stage = box_stage(&screen, shown, number, rect);
        assert_eq!(stage.kinds, [LaneKind::Drums]);
        let tracks = stage.drums(0).expect("tracks");
        assert!(tracks.x.abs() < 1e-3 && (tracks.width() - rect.w).abs() < 1e-3);
        // A pad at the foot of the box finds its drum.
        let at = (
            rect.x + tracks.slot_x(4) + tracks.track_w / 2.0,
            rect.y + rect.h - 5.0,
        );
        let hit = screen.pad_hit(&Text::debug(), size, shown, 0, at);
        assert_eq!(hit, Some(tracks.slot_track(4)));
    }

    #[test]
    fn arranging_a_bar_over_the_boxes_takes_shapes_and_done_and_a_box_is_its_handle() {
        let (song, parts, lane) = two_lettered();
        let screen = Screen::for_song(&song, &parts, 0);
        let text = Text::debug();
        let on = [true, true, false, false, false, false];
        let played = vec![true; parts.parts.len()];
        let layout = Layout::parse("A|B").unwrap();
        let size = (1280.0, 720.0);
        let shown = Shown {
            lanes_on: Some(&on),
            layout: Some(&layout),
            ..kept_shown(&song, &parts, &played, &lane, Letter::COUNT as u8, false)
        };
        let overlay = overlay(parts.parts.len());
        let center = |r: FRect| (r.x + r.w / 2.0, r.y + r.h / 2.0);

        // Not arranging: the boxes take the whole stage, and nothing is an arrange hit.
        screen.place_lanes(&text, &overlay, Some(shown), size);
        let area = screen.layout_area().expect("laid in boxes");
        assert!(same_rect(area, FRect::new(0.0, 0.0, size.0, size.1)));
        assert_eq!(screen.arrange_hit(size.0 / 4.0, size.1 / 2.0), None);
        assert_eq!(screen.arrange_button(ArrangeHit::Shapes), None);

        // Arranging: the bar across the top, the boxes under it.
        let arranging = Shown {
            arrange: Some(Arrange::default()),
            ..shown
        };
        let boxes = screen
            .place_lanes(&text, &overlay, Some(arranging), size)
            .expect("boxes");
        let area = screen.layout_area().expect("laid in boxes");
        assert!(area.y > 0.0 && (area.y + area.h - size.1).abs() < 1e-3);
        let expected = layout.rects(area, |_| true, Screen::BOX_GAP);
        for ((_, _, rect), (_, r)) in boxes.iter().zip(&expected) {
            assert!(same_rect(*rect, *r));
        }
        let shapes = screen.arrange_button(ArrangeHit::Shapes).expect("Shapes");
        let done = screen.arrange_button(ArrangeHit::Done).expect("Done");
        assert!(
            shapes.x + shapes.w <= done.x,
            "Shapes, then Done at the right"
        );
        assert!(shapes.y + shapes.h <= area.y && done.y + done.h <= area.y);
        let (x, y) = center(shapes);
        assert_eq!(screen.arrange_hit(x, y), Some(ArrangeHit::Shapes));
        let (x, y) = center(done);
        assert_eq!(screen.arrange_hit(x, y), Some(ArrangeHit::Done));
        // Anywhere on a box takes its lane, its corner as its middle.
        for &(letter, _, rect) in &boxes {
            let (x, y) = center(rect);
            assert_eq!(screen.arrange_hit(x, y), Some(ArrangeHit::Lane(letter)));
            assert_eq!(
                screen.arrange_hit(rect.x + 2.0, rect.y + 2.0),
                Some(ArrangeHit::Lane(letter))
            );
            assert_eq!(screen.arrange_button(ArrangeHit::Lane(letter)), Some(rect));
        }
        // The room between the boxes, and the bar off its buttons, take nothing.
        let gap = boxes[0].2.x + boxes[0].2.w + Screen::BOX_GAP / 2.0;
        assert_eq!(screen.arrange_hit(gap, size.1 / 2.0), None);
        assert_eq!(screen.arrange_hit(2.0, area.y / 2.0), None);
        assert_eq!(
            screen.lane_boxes_drawn(),
            boxes.iter().map(|&(l, _, r)| (l, r)).collect::<Vec<_>>()
        );
    }

    #[test]
    fn the_strip_lit_for_a_drop_runs_along_its_edge_or_fills_the_middle() {
        use crate::layout::{Drop, Edge};
        let r = FRect::new(100.0, 50.0, 400.0, 200.0);
        assert!(same_rect(target_strip(r, Drop::Middle), r));
        assert!(same_rect(
            target_strip(r, Drop::Edge(Edge::Left)),
            FRect::new(100.0, 50.0, 100.0, 200.0)
        ));
        assert!(same_rect(
            target_strip(r, Drop::Edge(Edge::Right)),
            FRect::new(400.0, 50.0, 100.0, 200.0)
        ));
        assert!(same_rect(
            target_strip(r, Drop::Edge(Edge::Top)),
            FRect::new(100.0, 50.0, 400.0, 50.0)
        ));
        assert!(same_rect(
            target_strip(r, Drop::Edge(Edge::Bottom)),
            FRect::new(100.0, 200.0, 400.0, 50.0)
        ));
    }

    #[test]
    fn a_key_awaited_is_marked_where_no_black_key_or_name_covers_it() {
        let white = KeySpan {
            x: 100.0,
            w: 30.0,
            black: false,
        };
        let black = KeySpan {
            x: 120.0,
            w: 18.0,
            black: true,
        };
        // Tall keys: on a white key, between the black keys' foot and the room kept for its name.
        let ((x, y, r), fill) = awaited_spot(white, (500.0, 200.0));
        assert_eq!(fill, view::WHITE_KEY);
        assert!((x - 115.0).abs() < 1e-3, "centered on the key");
        assert!(y - r >= 500.0 + 200.0 * 0.62, "below the black keys");
        assert!(y + r <= 700.0 - HELD_LABEL_ROOM, "above the name");
        // Short keys: still below the black keys, and inside the key.
        let ((_, y, r), _) = awaited_spot(white, (500.0, 50.0));
        assert!(y - r >= 500.0 + 50.0 * 0.62 && y + r <= 550.0);
        // A black key: inside it, in its upper half.
        let ((x, y, r), fill) = awaited_spot(black, (500.0, 200.0));
        assert_eq!(fill, view::BLACK_KEY);
        assert!((x - 129.0).abs() < 1e-3);
        assert!(y - r >= 500.0 && y <= 500.0 + 200.0 * 0.62 / 2.0);
        assert!(2.0 * r <= black.w);
        // Only the keys not struck yet glow.
        let awaited = Awaited {
            lane: Some(0),
            keys: (1 << 60 | 1 << 64, 0),
            struck: (1 << 64, 0),
            also: 1 << 61 | 1 << 64,
            pulse: 0.5,
            ..Awaited::default()
        };
        assert_eq!(awaited.missing(), 1 << 60);
        // A key a bend takes a note to is marked faintly, unless it is awaited itself.
        assert_eq!(awaited.also_marked(), 1 << 61);
        let no_lane = Awaited {
            lane: None,
            ..awaited
        };
        assert_eq!(no_lane.also_marked(), 0);
    }

    #[test]
    fn a_key_held_is_wrong_only_when_its_note_is_not_awaited_in_any_octave() {
        let keys = |list: &[u8]| list.iter().fold(0u128, |all, &k| all | (1u128 << k));
        let awaited = Awaited {
            lane: Some(0),
            keys: (keys(&[46, 53, 58, 62]), 0),
            ..Awaited::default()
        };
        assert_eq!(
            awaited.wrong(keys(&[58, 41, 61, 60])),
            keys(&[61, 60]),
            "C♯ and C"
        );
        assert_eq!(awaited.wrong(0), 0);
        // A bend takes the A♯ to B: a B held is not wrong, whatever its octave.
        let bends = Awaited {
            bent: keys(&[59]),
            ..awaited
        };
        assert_eq!(bends.wrong(keys(&[71, 61])), keys(&[61]));
        let idle = Awaited {
            keys: (0, 0),
            ..awaited
        };
        assert_eq!(idle.wrong(keys(&[61])), 0, "nothing awaited, nothing wrong");
    }

    #[test]
    fn with_both_hands_each_wait_lane_lights_its_own_keys_in_its_color() {
        let keys = |list: &[u8]| list.iter().fold(0u128, |all, &k| all | (1u128 << k));
        let (a, c) = (
            Letter::from_index(0).unwrap(),
            Letter::from_index(2).unwrap(),
        );
        let awaited = Awaited {
            lane: Some(0),
            second: Some(2),
            hands: [keys(&[48, 60]), keys(&[60, 72])],
            keys: (keys(&[48, 60, 72]), keys(&[36])),
            struck: (keys(&[60, 72]), 0),
            pulse: 1.0,
            ..Awaited::default()
        };
        let [Some(left), Some(right)] = awaited.split() else {
            panic!("two lanes");
        };
        assert_eq!(
            (left.lane, left.keys.0, left.struck.0),
            (Some(0), keys(&[48, 60]), keys(&[60]))
        );
        assert_eq!(
            (right.lane, right.keys.0, right.struck.0),
            (Some(2), keys(&[60, 72]), keys(&[60, 72]))
        );
        let white = view::WHITE_KEY;
        assert_eq!(left.color(60, false, white), Some(a.color()));
        assert_eq!(right.color(72, false, white), Some(c.color()));
        assert_eq!(left.color(72, false, white), None, "the right hand's key");
        // A key the other hand awaits held is no wrong note.
        assert_eq!(left.wrong(keys(&[72, 61])), keys(&[61]));
        // One lane: all its own.
        let one = Awaited {
            second: None,
            ..awaited
        };
        assert_eq!(one.split(), [Some(one), None]);
    }

    #[test]
    fn a_key_awaited_pulses_in_the_wait_lane_s_color_and_is_solid_once_struck() {
        let b = Letter::from_index(1).unwrap();
        let awaited = Awaited {
            lane: Some(1),
            keys: (1 << 60 | 1 << 64, 1 << 36),
            struck: (1 << 64, 0),
            pulse: 1.0,
            ..Awaited::default()
        };
        let white = view::WHITE_KEY;
        assert_eq!(awaited.color(62, false, white), None, "not awaited");
        assert_eq!(awaited.color(64, false, white), Some(b.color()), "struck");
        let pulsing = awaited.color(60, false, white).unwrap();
        assert_ne!(pulsing, b.color());
        let faint = Awaited {
            pulse: 0.0,
            ..awaited
        };
        assert_ne!(faint.color(60, false, white), Some(pulsing), "it pulses");
        assert!(awaited.color(36, true, white).is_some(), "a drum awaited");
        assert_eq!(
            awaited.color(36, false, white),
            None,
            "not as a melodic key"
        );
        assert_eq!(
            Awaited::default().color(60, false, white),
            None,
            "no wait lane"
        );
    }

    #[test]
    fn a_lane_s_dim_hourglass_is_found_where_its_box_moved() {
        let screen = Screen::default();
        screen
            .lane_wait
            .borrow_mut()
            .push((FRect::new(30.0, 0.0, 20.0, 20.0), 0));
        let kept = screen.spots_kept();
        screen
            .lane_wait
            .borrow_mut()
            .push((FRect::new(30.0, 0.0, 20.0, 20.0), 1));
        screen.move_spots(kept, (100.0, 50.0));
        assert_eq!(screen.lane_wait_hit(40.0, 10.0), Some(0), "A's");
        assert_eq!(screen.lane_wait_hit(140.0, 60.0), Some(1), "B's, moved");
        assert_eq!(screen.lane_wait_hit(5.0, 5.0), None);
    }
}
