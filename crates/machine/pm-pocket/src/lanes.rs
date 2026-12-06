//! The lanes: one lane or two, of the parts the player chose, for playing a part yourself.
//!
//! **Each part is in lane 1, lane 2 or no lane, and has a mute** ([`Setup`]): these are the full
//! app's play and mute switches and lane, so the screen and the sound read them as they read the
//! full app's, and the four roles fall out of them ([`Role::of`]). A part in a lane falls there:
//! heard it is *Shown*, muted it is *I play*. A part in no lane does not fall: heard it is
//! *Heard*, muted it is *Off*. A song starts with every part heard and in no lane, which the
//! screen draws as one empty lane, as the full app does with no part played.
//!
//! **One lane or two**: two while a part is in lane 2. They stand side by side when the stage is
//! wider than tall, and one over the other when it is taller, each with the keys its own parts
//! play. Under them is All's bar ([`crate::all::lay_out`]), with the lyrics' strip only while the
//! player wants it.
//!
//! **How far ahead a lane shows follows its own height**, as All's does ([`lookahead_for`]): two
//! lanes stacked in portrait are each half the stage.

use std::sync::Arc;

use pm_display::chord_lane::{LaneBass, LaneType};
use pm_display::color::Scheme;
use pm_display::fretted::LaneInstrument;
use pm_display::staff_lane::LaneClef;
use pm_display::ui::Scale;
use pm_display::view::DrumTrack;
use pm_display::{Grid, PartLine, Role, RollChords, Screen, Shown, Text};
use pm_song::{Parts, Song};
use sdl3::render::{FRect, WindowCanvas};

use crate::all::{Layout, Look, draw_under, lookahead_for, overlay};
use crate::player::Heard;

/// The most lanes Pocket has.
pub const LANES: u8 = 2;

/// Each part's lane and switches, by part number, as the full app keeps them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Setup {
    /// Whether each part is in a lane: its notes fall.
    pub played: Vec<bool>,
    /// Whether each part is muted.
    pub muted: Vec<bool>,
    /// The lane each part is in, from 0, while it is in one; 0 otherwise.
    pub lane: Vec<u8>,
}

impl Setup {
    /// `count` parts, every one heard and in no lane: how a song starts.
    #[must_use]
    pub fn new(count: usize) -> Self {
        Self {
            played: vec![false; count],
            muted: vec![false; count],
            lane: vec![0; count],
        }
    }

    /// How many parts there are.
    #[must_use]
    pub fn len(&self) -> usize {
        self.played.len()
    }

    /// Whether there are no parts.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.played.is_empty()
    }

    /// Whether it is as a song starts: every part heard and in no lane.
    #[must_use]
    pub fn is_fresh(&self) -> bool {
        !self.played.contains(&true) && !self.muted.contains(&true)
    }

    /// The lane `part` is in, from 0; `None` for none, or a part there is not.
    #[must_use]
    pub fn lane_of(&self, part: usize) -> Option<u8> {
        self.played
            .get(part)
            .copied()
            .unwrap_or(false)
            .then(|| self.lane[part])
    }

    /// `part`'s role, as the full app names it.
    #[must_use]
    pub fn role(&self, part: usize) -> Option<Role> {
        Some(Role::of(*self.played.get(part)?, *self.muted.get(part)?))
    }

    /// Puts `part` in `lane` (from 0, below [`LANES`]), or in none. Moving it between a lane and
    /// none makes it heard, as every part starts; moving it from one lane to the other keeps its
    /// mute.
    pub fn put(&mut self, part: usize, lane: Option<u8>) {
        if part >= self.len() || lane.is_some_and(|l| l >= LANES) {
            return;
        }
        let was = self.played[part];
        self.played[part] = lane.is_some();
        self.lane[part] = lane.unwrap_or(0);
        if was != lane.is_some() {
            self.muted[part] = false;
        }
    }

    /// Moves `part` to the next place: no lane, lane 1, lane 2, and round again.
    pub fn step(&mut self, part: usize) {
        let next = match self.lane_of(part) {
            None => Some(0),
            Some(lane) if lane + 1 < LANES => Some(lane + 1),
            Some(_) => None,
        };
        self.put(part, next);
    }

    /// Mutes `part`, or makes it heard again: in a lane, for the player to play it (*I play*);
    /// in none, to turn it off.
    pub fn toggle_mute(&mut self, part: usize) {
        if let Some(muted) = self.muted.get_mut(part) {
            *muted = !*muted;
        }
    }

    /// How many lanes are drawn: two while a part is in lane 2, else one.
    #[must_use]
    pub fn lanes(&self) -> u8 {
        let second = (0..self.len()).any(|i| self.lane_of(i) == Some(1));
        if second { 2 } else { 1 }
    }

    /// What is heard on the lanes.
    #[must_use]
    pub fn heard(&self) -> Heard {
        Heard::Lanes(self.muted.clone())
    }
}

/// The lanes of the song open: its setup, and the screen they fall on.
pub struct Lanes {
    /// Each part's lane and switches.
    pub setup: Setup,
    /// The song's notes.
    song: Arc<Song>,
    /// Its parts.
    parts: Arc<Parts>,
    /// The falling notes' screen, fitted to the song as transposed.
    screen: Screen,
    /// The transpose the screen is fitted to.
    transpose: i8,
}

impl Lanes {
    /// The lanes of `song`, set up as `setup` says.
    #[must_use]
    pub fn new(song: Arc<Song>, parts: Arc<Parts>, setup: Setup) -> Self {
        let screen = Screen::for_song(&song, &parts, 0).stretched();
        Self {
            setup,
            song,
            parts,
            screen,
            transpose: 0,
        }
    }

    /// Fits the keys to the song transposed by `transpose`, when it changed.
    pub fn refit(&mut self, transpose: i8) {
        if transpose != self.transpose {
            let lookahead = self.screen.lookahead_us();
            self.screen = Screen::for_song(&self.song, &self.parts, transpose).stretched();
            self.screen.set_lookahead(lookahead);
            self.transpose = transpose;
        }
    }

    /// Whether the lanes stand one over the other on `stage`: it is taller than wide.
    #[must_use]
    pub fn stacked(stage: FRect) -> bool {
        stage.h > stage.w
    }

    /// Fits how far ahead each lane shows to a stage `stage` at `px` pixels a point, unless
    /// `given` says how far: each lane's own height, half the stage for two stacked.
    pub fn fit_lookahead(&mut self, stage: FRect, px: f32, given: Option<u64>) {
        let rows = if Self::stacked(stage) {
            f32::from(self.setup.lanes())
        } else {
            1.0
        };
        let ahead = given.unwrap_or_else(|| lookahead_for(stage.h / rows / px.max(1.0)));
        self.screen.set_lookahead(ahead);
    }

    /// How far ahead the lanes show, in microseconds.
    #[must_use]
    pub fn lookahead_us(&self) -> u64 {
        self.screen.lookahead_us()
    }

    /// Each part's line for the pictures over the lanes: `colors`' lines with this setup's
    /// switches.
    fn lines(&self, colors: &[PartLine]) -> Vec<PartLine> {
        colors
            .iter()
            .enumerate()
            .map(|(i, line)| PartLine {
                played: self.setup.played[i],
                muted: self.setup.muted[i],
                lane: self.setup.lane[i],
                ..line.clone()
            })
            .collect()
    }

    /// The lanes as the screen shows them on `stage`, looking as `look` says, the notes colored
    /// by `scheme`.
    fn shown(&self, stage: FRect, look: Look, (scheme, auto_fit): (Scheme, bool)) -> Shown<'_> {
        const LANE_HIDDEN: [bool; LANES as usize] = [false; LANES as usize];
        const LANE_TYPES: [LaneType; LANES as usize] = [LaneType::Notes; LANES as usize];
        const LANE_BASS: [LaneBass; LANES as usize] = [LaneBass::Auto; LANES as usize];
        const LANE_INSTRUMENTS: [LaneInstrument; LANES as usize] =
            [LaneInstrument::Keys; LANES as usize];
        const LANE_CLEFS: [LaneClef; LANES as usize] = [LaneClef::Auto; LANES as usize];
        let lanes = self.setup.lanes();
        Shown {
            spotlight: None,
            lyrics: None,
            lyrics_lane: None,
            scheme,
            soft_colors: false,
            note_strength: false,
            dim_sounding: false,
            chord_note_colors: false,
            staff_note_colors: false,
            chord_bass: false,
            roll_chords: RollChords::Off,
            beat_lines: false,
            hit_line: false,
            every_grid: false,
            grid_speed: false,
            grid: Grid::of(lanes, if Self::stacked(stage) { 1 } else { 0 }),
            of_row: None,
            last_chord: false,
            played_chords: None,
            input_keys: None,
            song: &self.song,
            parts: &self.parts,
            played: &self.setup.played,
            lane: &self.setup.lane,
            lanes,
            lane_hidden: &LANE_HIDDEN,
            lane_types: &LANE_TYPES,
            lane_bass: &LANE_BASS,
            lane_instruments: &LANE_INSTRUMENTS,
            lane_clefs: &LANE_CLEFS,
            lane_own: &[],
            every: false,
            note_names: false,
            repeated_names: false,
            neck_names: false,
            staff_names: false,
            muted: &self.setup.muted,
            solo: &[],
            loop_marks: look.loop_marks,
            transpose: look.transpose,
            held: look.held.0,
            held_drums: look.held.1,
            // Only the parts in a lane are drawn: a drum part in one falls in its own tracks.
            drums_always: false,
            auto_fit,
            muted_tracks: [false; DrumTrack::ALL.len()],
            solo_tracks: [false; DrumTrack::ALL.len()],
        }
    }

    /// Draws the lanes at `now_us` as `layout` lays them out, looking as `look` says, the notes
    /// colored by `scheme` and the keys fitted as `auto_fit`, the pictures over them from
    /// `colors`; `pointer` lights the button under it.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        (layout, scale, look): (&Layout, Scale, Look),
        (scheme, auto_fit, colors): (Scheme, bool, &[PartLine]),
        now_us: u64,
        pointer: Option<(f32, f32)>,
    ) -> Result<(), sdl3::Error> {
        let (r, g, b) = pm_display::ui::theme::STAGE;
        canvas.set_draw_color(sdl3::pixels::Color::RGB(r, g, b));
        canvas.clear();
        let overlay = overlay(self.lines(colors), scale);
        self.screen.draw(
            canvas,
            text,
            Some(self.shown(layout.stage, look, (scheme, auto_fit))),
            now_us,
            &overlay,
            layout.stage,
        )?;
        draw_under(canvas, text, layout, &self.song, now_us, pointer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_song_starts_with_every_part_heard_in_no_lane() {
        let setup = Setup::new(3);
        assert!(setup.is_fresh());
        assert_eq!(setup.lanes(), 1);
        assert_eq!(setup.role(0), Some(Role::Heard));
        assert_eq!(setup.heard(), Heard::Lanes(vec![false; 3]));
    }

    #[test]
    fn the_lanes_and_the_mute_are_the_full_app_s_four_roles() {
        let mut setup = Setup::new(3);
        setup.put(0, Some(0));
        assert_eq!(setup.role(0), Some(Role::Shown));
        setup.toggle_mute(0);
        assert_eq!(setup.role(0), Some(Role::Play));
        setup.toggle_mute(2);
        assert_eq!(setup.role(2), Some(Role::Off));
        assert_eq!(setup.role(1), Some(Role::Heard));
        assert_eq!(setup.heard(), Heard::Lanes(vec![true, false, true]));
        assert!(!setup.is_fresh());
    }

    #[test]
    fn a_second_lane_is_there_while_a_part_is_in_it() {
        let mut setup = Setup::new(2);
        setup.put(1, Some(1));
        assert_eq!(setup.lanes(), 2);
        assert_eq!(setup.lane_of(1), Some(1));
        setup.put(1, Some(2));
        assert_eq!(setup.lane_of(1), Some(1), "there is no third lane");
        setup.put(1, None);
        assert_eq!(setup.lanes(), 1);
    }

    #[test]
    fn a_part_out_of_its_lane_is_heard_again_and_one_moved_across_keeps_its_mute() {
        let mut setup = Setup::new(1);
        setup.put(0, Some(0));
        setup.toggle_mute(0);
        setup.put(0, Some(1));
        assert_eq!(setup.role(0), Some(Role::Play));
        setup.put(0, None);
        assert_eq!(setup.role(0), Some(Role::Heard));
    }

    #[test]
    fn a_step_goes_round_no_lane_and_the_two_lanes() {
        let mut setup = Setup::new(1);
        let mut seen = Vec::new();
        for _ in 0..4 {
            setup.step(0);
            seen.push(setup.lane_of(0));
        }
        assert_eq!(seen, [Some(0), Some(1), None, Some(0)]);
    }
}
