//! The Stage: up to three lettered lanes, A to C, of the parts the player put there, for playing a
//! part yourself.
//!
//! **The lanes are the full app's** ([`pm_machine_core::lanes::Lanes`], capped at [`MAX_LANES`]):
//! a part goes on a lane or on none, a lane shows notes, chords or lyrics, and I play, Solo and
//! Hide are the lane's; each part keeps its own Mute and Solo besides. The Lanes dialog
//! (`pm_display::LanesLayout::sheet`) sets them, and they are remembered for each song
//! ([`crate::remembered`]). See [the
//! decision](../../../docs/decisions/interface.md#pockets-lanes-follow-the-full-apps-one-lanes-dialog-up-to-three-lanes-in-a-shape).
//!
//! **The lanes stand in a shape** ([`pm_display::Layout`]), kept in landscape terms: on a stage
//! wider than tall it stands as kept, and on one taller than wide it is drawn
//! [turned](pm_display::Layout::turned), every split the other way, so one shape serves the phone
//! held either way ([`Stage::layout_for`]). Each lane is a box of its own, its keys stretched to
//! fill the box's width as Pocket's always were. Under them is All's bar
//! ([`crate::all::lay_out`]), with the lyrics' strip only while the player wants it.
//!
//! **How far ahead the lanes show follows the shortest box's height**, as All's follows its own
//! ([`lookahead_for`]), so the notes in it stay tall enough to read.

use std::sync::Arc;

use pm_display::ui::Scale;
use pm_display::view::DrumTrack;
use pm_display::{Grid, Layout, Letter, LyricsView, PartLine, Screen, Shown, Text};
use pm_machine_core::lanes::{ByLetter, Lanes};
use pm_machine_core::settings::DisplaySettings;
use pm_song::{Parts, Song};
use sdl3::render::{FRect, WindowCanvas};

use crate::all::{Layout as AllLayout, Look, draw_under, lookahead_for, overlay};
use crate::player::Heard;

/// The most lanes Pocket has: A to C. Three still fit a phone in landscape and stacked in
/// portrait; more would leave keys too narrow to play.
pub const MAX_LANES: usize = 3;

/// What the screen and the sound read of the lanes, made again after every change
/// ([`Stage::changed`]).
#[derive(Debug, Clone, Default)]
struct Derived {
    /// Whether each part is on a lane, by part number.
    played: Vec<bool>,
    /// Each part's lane as the screen numbers lanes: its letter's place from 0.
    lane: Vec<u8>,
    /// Whether each part is silent: its own Mute, or on a lane the player plays.
    muted: Vec<bool>,
    /// Whether each part is soloed: its own Solo, or on a soloed lane.
    solo: Vec<bool>,
    /// Each letter's lane, as the screen's per-lane lists take them.
    by_letter: ByLetter,
    /// Whether each letter's lane exists, by letter from A.
    on: [bool; Letter::COUNT],
    /// The place of the lane of lyrics, when there is one.
    lyrics_lane: Option<u8>,
}

impl Derived {
    fn of(lanes: &Lanes, muted: &[bool], solo: &[bool]) -> Self {
        Self {
            played: lanes.played(),
            lane: lanes.lane_numbers(),
            muted: lanes.muted(muted),
            solo: lanes.soloed(solo),
            by_letter: lanes.by_letter(),
            on: Letter::ALL.map(|letter| lanes.lane(letter).is_some()),
            lyrics_lane: lanes.lyrics_lane().map(|letter| letter.index() as u8),
        }
    }
}

/// The song's lanes, each part's own switches, and the screen they fall on.
pub struct Stage {
    /// The lanes, which part is on which, and where they stand, in landscape terms.
    pub lanes: Lanes,
    /// Each part's own Mute, by part number.
    pub muted: Vec<bool>,
    /// Each part's own Solo, by part number.
    pub solo: Vec<bool>,
    /// What the screen and the sound read, made again at each change.
    derived: Derived,
    /// The song's notes.
    song: Arc<Song>,
    /// Its parts.
    parts: Arc<Parts>,
    /// The falling notes' screen, fitted to the song as transposed.
    screen: Screen,
    /// The transpose the screen is fitted to.
    transpose: i8,
}

impl Stage {
    /// The Stage of `song`, its lanes as `lanes` and each part's own Mute and Solo as `muted` and
    /// `solo`; call [`Stage::sync_layout`] to give the lanes their boxes.
    #[must_use]
    pub fn new(
        song: Arc<Song>,
        parts: Arc<Parts>,
        (lanes, muted, solo): (Lanes, Vec<bool>, Vec<bool>),
    ) -> Self {
        let screen = Screen::for_song(&song, &parts, 0).stretched();
        let count = parts.parts.len();
        let mut stage = Self {
            lanes,
            muted,
            solo,
            derived: Derived::default(),
            song,
            parts,
            screen,
            transpose: 0,
        };
        stage.muted.resize(count, false);
        stage.solo.resize(count, false);
        stage.changed();
        stage
    }

    /// A song's lanes as it opens: none, every part on none, neither muted nor soloed.
    #[must_use]
    pub fn fresh(parts: usize) -> (Lanes, Vec<bool>, Vec<bool>) {
        (
            Lanes::with_max(parts, MAX_LANES),
            vec![false; parts],
            vec![false; parts],
        )
    }

    /// Makes again what the screen and the sound read: after any change of the lanes or of a
    /// part's own Mute or Solo.
    pub fn changed(&mut self) {
        self.derived = Derived::of(&self.lanes, &self.muted, &self.solo);
    }

    /// Gives every lane a box, a new one halving the largest box of a stage `size` (in any
    /// orientation: the layout is kept in landscape terms, so a stage taller than wide is read
    /// turned), and takes out the boxes of lanes there are not ([`Lanes::sync_layout`]).
    pub fn sync_layout(&mut self, (w, h): (f32, f32)) {
        self.lanes.sync_layout(landscape((w, h)));
    }

    /// The layout the lanes stand in on a stage `stage`: as kept on one wider than tall, turned
    /// on one taller than wide.
    #[must_use]
    pub fn layout_for(&self, stage: FRect) -> Layout {
        let kept = self.lanes.layout();
        if stage.h > stage.w {
            kept.turned()
        } else {
            kept.clone()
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

    /// Fits how far ahead the lanes show to a stage `stage` at `px` pixels a point, unless `given`
    /// says how far: the shortest box's height, or the whole stage's with one lane or none.
    pub fn fit_lookahead(&mut self, stage: FRect, px: f32, given: Option<u64>) {
        let layout = self.layout_for(stage);
        let shortest = layout
            .rects(stage, |letter| self.lanes.shown(letter), Screen::BOX_GAP)
            .iter()
            .map(|(_, rect)| rect.h)
            .fold(stage.h, f32::min);
        let ahead = given.unwrap_or_else(|| lookahead_for(shortest / px.max(1.0)));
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
            .combined_timeline(&self.song, &self.derived.played, bins)
    }

    /// What is heard on the lanes: each part silent by its own Mute or its lane's I play, and
    /// soloed by its own Solo or its lane's.
    #[must_use]
    pub fn heard(&self) -> Heard {
        Heard::Lanes(self.derived.muted.clone(), self.derived.solo.clone())
    }

    /// Each part's line, from `colors`' lines with the lanes' switches: what the Lanes dialog
    /// lists and the pictures over the lanes show.
    #[must_use]
    pub fn lines(&self, colors: &[PartLine]) -> Vec<PartLine> {
        colors
            .iter()
            .enumerate()
            .map(|(i, line)| PartLine {
                played: self.derived.played.get(i).copied().unwrap_or(false),
                muted: self.derived.muted.get(i).copied().unwrap_or(false),
                solo: self.derived.solo.get(i).copied().unwrap_or(false),
                lane: self.derived.lane.get(i).copied().unwrap_or(0),
                ..line.clone()
            })
            .collect()
    }

    /// The lanes as the screen shows them in `layout`, looking as `look` and `display` say, the
    /// lyrics of a lane of them drawn in `text`.
    fn shown<'a>(
        &'a self,
        (layout, text): (&'a Layout, &'a Text),
        look: Look,
        display: &DisplaySettings,
    ) -> Shown<'a> {
        let lanes = &self.derived.by_letter;
        let lyrics = self.derived.lyrics_lane.map(|_| LyricsView {
            font: text,
            chords: display.chords.then_some(self.song.chord_marks.as_slice()),
            two_lines: false,
        });
        Shown {
            spotlight: None,
            layout: Some(layout),
            arrange: None,
            lyrics,
            lyrics_lane: self.derived.lyrics_lane,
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
            grid: Grid::default(),
            of_row: None,
            last_chord: display.last_chord,
            chord_part: None,
            chord_name_colors: display.chord_name_colors,
            played_chords: None,
            input_keys: None,
            song: &self.song,
            parts: &self.parts,
            played: &self.derived.played,
            lane: &self.derived.lane,
            lanes: Letter::COUNT as u8,
            lane_hidden: &lanes.hidden,
            lane_types: &lanes.types,
            lane_bass: &lanes.bass,
            lane_instruments: &lanes.instruments,
            lane_clefs: &lanes.clefs,
            lane_own: &[],
            lanes_on: Some(&self.derived.on),
            every: false,
            note_names: display.note_names,
            repeated_names: display.repeated_names,
            neck_names: display.neck_names,
            staff_names: display.staff_names,
            muted: &self.derived.muted,
            solo: &self.derived.solo,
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
        (layout, scale, look): (&AllLayout, Scale, Look),
        (display, colors): (&DisplaySettings, &[PartLine]),
        now_us: u64,
        pointer: Option<(f32, f32)>,
    ) -> Result<(), sdl3::Error> {
        let (r, g, b) = pm_display::ui::theme::STAGE;
        canvas.set_draw_color(sdl3::pixels::Color::RGB(r, g, b));
        canvas.clear();
        let mut overlay = overlay(self.lines(colors), scale);
        overlay.lane_names = self.derived.by_letter.names.to_vec();
        let boxes = self.layout_for(layout.stage);
        self.screen.draw(
            canvas,
            text,
            Some(self.shown((&boxes, text), look, display)),
            now_us,
            &overlay,
            layout.stage,
        )?;
        draw_under(canvas, text, layout, &self.song, now_us, pointer)
    }
}

/// A stage `(w, h)` in landscape terms: as it is when wider than tall, turned when taller.
#[must_use]
pub fn landscape((w, h): (f32, f32)) -> (f32, f32) {
    if h > w { (h, w) } else { (w, h) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pm_display::LaneShows;

    fn letter(c: &str) -> Letter {
        Letter::parse(c).unwrap()
    }

    fn stage(parts: usize) -> Stage {
        Stage::new(
            Arc::new(Song::default()),
            Arc::new(Parts {
                parts: (0..parts)
                    .map(|i| pm_song::Part {
                        name: format!("Part {i}"),
                        program: Some(0),
                        selectors: Vec::new(),
                    })
                    .collect(),
                ..Parts::default()
            }),
            Stage::fresh(parts),
        )
    }

    #[test]
    fn a_song_starts_with_no_lane_and_every_part_heard() {
        let stage = stage(3);
        assert_eq!(stage.lanes.count(), 0);
        assert_eq!(stage.lanes.max(), MAX_LANES);
        assert_eq!(stage.heard(), Heard::Lanes(vec![false; 3], vec![false; 3]));
    }

    #[test]
    fn i_play_on_a_lane_silences_its_parts_beside_their_own_mute() {
        let mut stage = stage(3);
        let a = stage.lanes.put_on_new(0).unwrap();
        stage.lanes.edit(a, |lane| lane.i_play = true);
        stage.muted[2] = true;
        stage.changed();
        assert_eq!(
            stage.heard(),
            Heard::Lanes(vec![true, false, true], vec![false; 3])
        );
        let line = PartLine {
            name: String::new(),
            key: None,
            played: false,
            muted: false,
            solo: false,
            lane: 0,
            off_lane: false,
            color: None,
            icon_color: pm_display::ui::theme::INK,
            sounding: None,
            sings: false,
            chords: false,
            kind: pm_display::PartKind::of_program(Some(0)),
        };
        let lines = stage.lines(&[line.clone(), line.clone(), line]);
        assert!(lines[0].played && lines[0].muted);
        assert!(!lines[1].played);
    }

    #[test]
    fn three_lanes_at_most() {
        let mut stage = stage(4);
        for part in 0..3 {
            assert!(stage.lanes.put_on_new(part).is_ok());
        }
        assert!(stage.lanes.put_on_new(3).is_err());
        assert_eq!(stage.lanes.free(), None);
        assert_eq!(stage.lanes.add(LaneShows::Chords), None);
    }

    #[test]
    fn one_shape_stands_side_by_side_in_landscape_and_turned_in_portrait() {
        let mut stage = stage(2);
        stage.lanes.put_on_new(0).unwrap();
        stage.lanes.put_on_new(1).unwrap();
        // Synced in portrait, the shape is still kept in landscape terms: side by side.
        stage.sync_layout((393.0, 700.0));
        assert_eq!(stage.lanes.layout().to_text(), "A|B");
        let wide = FRect::new(0.0, 0.0, 800.0, 300.0);
        let tall = FRect::new(0.0, 0.0, 393.0, 700.0);
        assert_eq!(stage.layout_for(wide).to_text(), "A|B");
        assert_eq!(stage.layout_for(tall).to_text(), "A/B");
        // A third lane halves the largest box along its longer side, in landscape terms.
        let mut three = self::stage(3);
        for part in 0..3 {
            three.lanes.put_on_new(part).unwrap();
        }
        three.sync_layout((393.0, 700.0));
        let kept = three.lanes.layout().clone();
        assert_eq!(three.layout_for(tall), kept.turned());
        assert!(kept.letters().contains(&letter("C")));
    }

    #[test]
    fn the_shortest_box_sets_how_far_ahead_the_lanes_show() {
        let mut stage = stage(2);
        stage.lanes.put_on_new(0).unwrap();
        stage.lanes.put_on_new(1).unwrap();
        stage.sync_layout((800.0, 400.0));
        stage.changed();
        let tall = FRect::new(0.0, 0.0, 400.0, 800.0);
        stage.fit_lookahead(tall, 1.0, None);
        let stacked = stage.lookahead_us();
        // Side by side, each box is the stage's whole height.
        stage.fit_lookahead(FRect::new(0.0, 0.0, 800.0, 400.0), 1.0, None);
        let beside = stage.lookahead_us();
        assert_eq!(beside, lookahead_for(400.0));
        assert!(stacked <= lookahead_for(400.0));
    }

    #[test]
    fn landscape_terms_turn_a_tall_stage() {
        assert_eq!(landscape((393.0, 700.0)), (700.0, 393.0));
        assert_eq!(landscape((800.0, 300.0)), (800.0, 300.0));
    }
}
