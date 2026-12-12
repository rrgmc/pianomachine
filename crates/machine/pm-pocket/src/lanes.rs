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
use pm_display::fretted::LaneInstrument;
use pm_display::staff_lane::LaneClef;
use pm_display::ui::Scale;
use pm_display::view::DrumTrack;
use pm_display::{Grid, PartLine, Role, Screen, Shown, Text};
use pm_machine_core::settings::DisplaySettings;
use pm_song::{Parts, Song};
use sdl3::render::{FRect, WindowCanvas};

use crate::all::{Layout, Look, draw_under, lookahead_for, overlay};
use crate::player::Heard;

/// The most lanes Pocket has.
pub const LANES: u8 = 2;

/// Each part's lane and switches, by part number, and each lane's mode, as the full app keeps them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Setup {
    /// Whether each part is in a lane: its notes fall.
    pub played: Vec<bool>,
    /// Whether each part is muted.
    pub muted: Vec<bool>,
    /// Whether each part is soloed.
    pub solo: Vec<bool>,
    /// The lane each part is in, from 0, while it is in one; 0 otherwise.
    pub lane: Vec<u8>,
    /// Whether each lane is hidden on the stage without removing its parts.
    pub lane_hidden: [bool; LANES as usize],
    /// What each lane shows: its parts' notes, or chords.
    pub lane_types: [LaneType; LANES as usize],
    /// What each chord lane is drawn as: keys, guitar, ukulele or staff.
    pub lane_instruments: [LaneInstrument; LANES as usize],
    /// Whether each chord lane on keys shows a slash chord's bass.
    pub lane_bass: [LaneBass; LANES as usize],
    /// Which clef each staff chord lane uses.
    pub lane_clefs: [LaneClef; LANES as usize],
}

impl Setup {
    /// `count` parts, every one heard and in no lane: how a song starts.
    #[must_use]
    pub fn new(count: usize) -> Self {
        Self {
            played: vec![false; count],
            muted: vec![false; count],
            solo: vec![false; count],
            lane: vec![0; count],
            lane_hidden: [false; LANES as usize],
            lane_types: [LaneType::Notes; LANES as usize],
            lane_instruments: [LaneInstrument::Keys; LANES as usize],
            lane_bass: [LaneBass::Auto; LANES as usize],
            lane_clefs: [LaneClef::Auto; LANES as usize],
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

    /// Whether it is as a song starts: every part heard and in no lane, and every lane at its
    /// default settings.
    #[must_use]
    pub fn is_fresh(&self) -> bool {
        !self.played.contains(&true)
            && !self.muted.contains(&true)
            && !self.solo.contains(&true)
            && !self.lane_hidden.contains(&true)
            && self.lane_types.iter().all(|&t| t == LaneType::Notes)
            && self
                .lane_instruments
                .iter()
                .all(|&i| i == LaneInstrument::Keys)
            && self.lane_bass.iter().all(|&b| b == LaneBass::Auto)
            && self.lane_clefs.iter().all(|&c| c == LaneClef::Auto)
    }

    /// The parts currently on `lane` (from 0).
    #[must_use]
    pub fn lane_parts(&self, lane: u8) -> Vec<usize> {
        (0..self.len())
            .filter(|&p| self.lane_of(p) == Some(lane))
            .collect()
    }

    /// Whether every part on `lane` is muted (`false` when the lane has no parts).
    #[must_use]
    pub fn lane_muted(&self, lane: u8) -> bool {
        let parts = self.lane_parts(lane);
        !parts.is_empty() && parts.iter().all(|&p| self.muted[p])
    }

    /// Whether every part on `lane` is soloed (`false` when the lane has no parts).
    #[must_use]
    pub fn lane_solo(&self, lane: u8) -> bool {
        let parts = self.lane_parts(lane);
        !parts.is_empty() && parts.iter().all(|&p| self.solo[p])
    }

    /// Hides or shows `lane` (from 0) on the stage without removing its parts.
    pub fn toggle_lane_hidden(&mut self, lane: u8) {
        if let Some(slot) = self.lane_hidden.get_mut(usize::from(lane)) {
            *slot = !*slot;
        }
    }

    /// Mutes or unmutes every part on `lane` (from 0).
    pub fn toggle_lane_mute(&mut self, lane: u8) {
        let parts = self.lane_parts(lane);
        if parts.is_empty() {
            return;
        }
        let mute = !self.lane_muted(lane);
        for part in parts {
            self.muted[part] = mute;
        }
    }

    /// Solos or unsolos every part on `lane` (from 0).
    pub fn toggle_lane_solo(&mut self, lane: u8) {
        let parts = self.lane_parts(lane);
        if parts.is_empty() {
            return;
        }
        let solo = !self.lane_solo(lane);
        for part in parts {
            self.solo[part] = solo;
        }
    }

    /// Sets what `lane` (from 0) shows.
    pub fn set_lane_type(&mut self, lane: u8, kind: LaneType) {
        if let Some(slot) = self.lane_types.get_mut(usize::from(lane)) {
            *slot = kind;
        }
    }

    /// Sets what `lane` (from 0), showing chords, is drawn as.
    pub fn set_lane_instrument(&mut self, lane: u8, instrument: LaneInstrument) {
        if let Some(slot) = self.lane_instruments.get_mut(usize::from(lane)) {
            *slot = instrument;
        }
    }

    /// Sets whether `lane` (from 0), showing chords on keys, shows a slash chord's bass.
    pub fn set_lane_bass(&mut self, lane: u8, bass: LaneBass) {
        if let Some(slot) = self.lane_bass.get_mut(usize::from(lane)) {
            *slot = bass;
        }
    }

    /// Sets which clef `lane` (from 0), showing chords on a staff, uses.
    pub fn set_lane_clef(&mut self, lane: u8, clef: LaneClef) {
        if let Some(slot) = self.lane_clefs.get_mut(usize::from(lane)) {
            *slot = clef;
        }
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

    /// How many lanes are drawn: two while a part is in lane 2 or lane 2 shows the song's chart,
    /// else one.
    #[must_use]
    pub fn lanes(&self) -> u8 {
        let second = (0..self.len()).any(|i| self.lane_of(i) == Some(1))
            || self.lane_types[1] == LaneType::Chart;
        if second { 2 } else { 1 }
    }

    /// What is heard on the lanes.
    #[must_use]
    pub fn heard(&self) -> Heard {
        Heard::Lanes(self.muted.clone(), self.solo.clone())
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
    /// `given` says how far: each visible lane's own height, half the stage for two stacked.
    pub fn fit_lookahead(&mut self, stage: FRect, px: f32, given: Option<u64>) {
        let visible = (0..self.setup.lanes())
            .filter(|&l| !self.setup.lane_hidden[usize::from(l)])
            .count()
            .max(1) as f32;
        let rows = if Self::stacked(stage) { visible } else { 1.0 };
        let ahead = given.unwrap_or_else(|| lookahead_for(stage.h / rows / px.max(1.0)));
        self.screen.set_lookahead(ahead);
    }

    /// How far ahead the lanes show, in microseconds.
    #[must_use]
    pub fn lookahead_us(&self) -> u64 {
        self.screen.lookahead_us()
    }

    /// Combined note-density timeline for the seek bar, over `bins` bins, for the parts on the
    /// lanes.
    #[must_use]
    pub fn timeline(&self, bins: usize) -> Vec<f32> {
        self.screen
            .combined_timeline(&self.song, &self.setup.played, bins)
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
                solo: self.setup.solo[i],
                lane: self.setup.lane[i],
                ..line.clone()
            })
            .collect()
    }

    /// The lanes as the screen shows them on `stage`, looking as `look` and `display` say.
    fn shown(&self, stage: FRect, look: Look, display: &DisplaySettings) -> Shown<'_> {
        let lanes = self.setup.lanes();
        Shown {
            spotlight: None,
            layout: None,
            arrange: None,
            lyrics: None,
            lyrics_lane: None,
            scheme: display.scheme(),
            soft_colors: display.soft_colors,
            note_strength: display.note_strength,
            dim_sounding: display.dim_sounding,
            chord_note_colors: display.chord_note_colors,
            staff_note_colors: display.staff_note_colors,
            chord_bass: display.chord_bass,
            roll_chords: display.roll_chords(),
            beat_lines: display.beat_lines,
            hit_line: display.hit_line,
            every_grid: false,
            grid_speed: false,
            grid_drums: false,
            grid: Grid::of(lanes, if Self::stacked(stage) { 1 } else { 0 }),
            of_row: None,
            last_chord: display.last_chord,
            chord_part: None,
            chord_name_colors: display.chord_name_colors,
            played_chords: None,
            input_keys: None,
            song: &self.song,
            parts: &self.parts,
            played: &self.setup.played,
            lane: &self.setup.lane,
            lanes,
            lane_hidden: &self.setup.lane_hidden,
            lane_types: &self.setup.lane_types,
            lane_bass: &self.setup.lane_bass,
            lane_instruments: &self.setup.lane_instruments,
            lane_clefs: &self.setup.lane_clefs,
            lane_own: &[],
            lanes_on: None,
            every: false,
            note_names: display.note_names,
            repeated_names: display.repeated_names,
            neck_names: display.neck_names,
            staff_names: display.staff_names,
            muted: &self.setup.muted,
            solo: &self.setup.solo,
            loop_marks: look.loop_marks,
            transpose: look.transpose,
            held: look.held.0,
            held_drums: look.held.1,
            drums_always: display.drums_always,
            auto_fit: display.auto_fit,
            muted_tracks: [false; DrumTrack::ALL.len()],
            solo_tracks: [false; DrumTrack::ALL.len()],
        }
    }

    /// Draws the lanes at `now_us` as `layout` lays them out, looking as `look` and `display` say,
    /// the pictures over them from `colors`; `pointer` lights the button under it.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        (layout, scale, look): (&Layout, Scale, Look),
        (display, colors): (&DisplaySettings, &[PartLine]),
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
            Some(self.shown(layout.stage, look, display)),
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
        assert_eq!(setup.heard(), Heard::Lanes(vec![false; 3], vec![false; 3]));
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
        assert_eq!(
            setup.heard(),
            Heard::Lanes(vec![true, false, true], vec![false; 3])
        );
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
