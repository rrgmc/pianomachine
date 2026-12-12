//! All: the whole song in one lane, the quick look at a song, and where a song opens.
//!
//! **The lane is `pm-display`'s every lane** (the full app's Show every part) alone on the stage,
//! without its grid: every pitched part falling in its part color onto auto-fit's keys, the drums
//! lighting a row of pads across its foot. Nothing is played by the player, so nothing is muted:
//! the whole song is heard.
//!
//! **Under the lane** are a strip of the lyrics, one line, when the song has them, and the bar:
//! the menu's button, play and pause, the time and the seek bar, the full app's own bar
//! ([`pm_display::Bar`]). In landscape, where height is what runs short, the lyrics stand beside
//! the bar rather than over it.
//!
//! **The safe area is kept clear**: everything is laid out inside the window less its insets
//! ([`pm_machine_core::window::safe_area`]), and only the backgrounds reach the edges.
//!
//! **How far ahead the lane shows follows its height** ([`lookahead_for`]): three seconds on a tall
//! stage, as the full app, down to a second and a half on a short one, so a phone in landscape
//! keeps its notes tall enough to read.
//!
//! The layout under the notes ([`lay_out`]) and its drawing ([`draw_under`]) are the lanes' too
//! ([`crate::lanes`]), which have the lyrics' strip only when it is wanted.

use std::sync::Arc;

use pm_display::chord_lane::{LaneBass, LaneType};
use pm_display::fretted::LaneInstrument;
use pm_display::staff_lane::LaneClef;
use pm_display::ui::{Layer, Scale, theme};
use pm_display::view::DrumTrack;
use pm_display::{
    Bar, BarView, FrameHit, Grid, LyricsPosition, LyricsView, Overlay, PartKind, PartLine, Screen,
    Shown, Text, Transport,
};
use pm_machine_core::form::Insets;
use pm_machine_core::prepared::{Prepared, singing_parts};
use pm_machine_core::settings::DisplaySettings;
use pm_machine_core::words;
use pm_song::{Parts, Song};
use sdl3::render::{FRect, WindowCanvas};

/// The least a note falls each second, in points, before the lane shows less ahead: a sixteenth
/// at 120 beats a minute, 125 ms, is then at least 16 points tall.
pub const FALL_PT_PER_S: f32 = 130.0;
/// The shortest lookahead, in microseconds.
pub const LOOKAHEAD_LEAST_US: u64 = 1_500_000;

/// How far ahead a stage `stage_pt` points tall shows: what falls at [`FALL_PT_PER_S`], between
/// [`LOOKAHEAD_LEAST_US`] and the full app's [`Screen::LOOKAHEAD_US`], to a tenth of a second.
#[must_use]
pub fn lookahead_for(stage_pt: f32) -> u64 {
    let seconds = (stage_pt / FALL_PT_PER_S).max(0.0);
    let us = (f64::from(seconds) * 10.0).round() as u64 * 100_000;
    us.clamp(LOOKAHEAD_LEAST_US, Screen::LOOKAHEAD_US)
}

/// The song All shows, and its lane.
pub struct All {
    /// Its notes.
    pub song: Arc<Song>,
    /// Its parts.
    pub parts: Arc<Parts>,
    /// Its title, or a loose file's name.
    pub title: String,
    /// Its artist, when known.
    pub artist: Option<String>,
    /// The song's id, which its lanes are remembered by ([`crate::remembered`]); `None` when
    /// its bytes are not known.
    pub hash: Option<Arc<str>>,
    /// The falling notes' screen, fitted to the song as transposed.
    screen: Screen,
    /// The transpose the screen is fitted to.
    transpose: i8,
    /// Each part's lane (all the first) and switches (none on), as the screen reads them.
    lane: Vec<u8>,
    off: Vec<bool>,
    /// Each part's line, for the pictures over the lane.
    lines: Vec<PartLine>,
    /// The distinct part families present in the song, in first-appearance order.
    families: Vec<PartKind>,
    /// The part family currently shown alone; `None` shows every part.
    family: Option<PartKind>,
    /// Which parts belong to [`Self::family`], by part number.
    family_played: Vec<bool>,
}

/// How the lyrics' strip is laid out and drawn, when shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LyricsStrip {
    /// Whether the chord symbols the song marks are drawn over the words.
    pub chords: bool,
    /// Whether the lyrics take two stacked lines instead of one.
    pub two_lines: bool,
    /// Whether the strip sits at the top of the screen or at the bottom.
    pub position: LyricsPosition,
}

/// What the player chose for how a song's lane looks, and the keys held on the MIDI input: the
/// same for All and the lanes.
#[derive(Debug, Clone, Copy, Default)]
pub struct Look {
    /// Semitones the player transposes by.
    pub transpose: i8,
    /// The keys held on the input, one bit per key: outside the drum channel, and on it.
    pub held: (u128, u128),
    /// The loop's start and end, drawn across the notes.
    pub loop_marks: [Option<u64>; 2],
}

/// All laid out in a window.
pub struct Layout {
    /// Where the lane falls, with its keys and the row of pads.
    pub stage: FRect,
    /// The lyrics' strip, when shown.
    pub lyrics: Option<FRect>,
    /// Whether the lyrics' strip draws chords over the words, and whether it takes two lines.
    pub lyrics_view: (bool, bool),
    /// The bar's background, to the window's edges.
    pub bar_back: FRect,
    /// The bar's widgets.
    pub bar: Layer<FrameHit>,
    /// The bar's seek bar.
    pub seek: Bar,
    /// The menu's button, at the bar's left end.
    pub menu_button: FRect,
}

/// Lays a song's screen out in a window `size` pixels, keeping `insets` (in pixels) clear, its text
/// in `text`, at `transport`: the stage, the bar at the foot with the menu's button at its left
/// end, and, with `lyrics`, a strip of them at the top or bottom (beside the bar in landscape when
/// at the bottom and short enough to fit).
#[must_use]
pub fn lay_out(
    text: &Text,
    (size, scale): ((f32, f32), Scale),
    insets: Insets,
    transport: Transport,
    lyrics: Option<LyricsStrip>,
    seek_timeline: Option<&[f32]>,
) -> Layout {
    let (w, h) = size;
    let area = FRect::new(
        insets.left,
        insets.top,
        (w - insets.left - insets.right).max(1.0),
        (h - insets.top - insets.bottom).max(1.0),
    );
    let bar_h = pm_display::SongFrame::bar_h(scale);
    let pad = scale.pt(8.0);
    let bar_y = area.y + area.h - bar_h;
    let (stage, lyrics_rect, bar_w, lyrics_view) = match lyrics {
        Some(strip) => {
            let lyrics_h = pm_display::lyrics::row_height(text, strip.chords, strip.two_lines);
            match strip.position {
                LyricsPosition::Top => {
                    let rect = FRect::new(area.x, area.y, area.w, lyrics_h);
                    let stage = FRect::new(
                        area.x,
                        area.y + lyrics_h,
                        area.w,
                        (area.h - bar_h - lyrics_h).max(1.0),
                    );
                    (stage, Some(rect), area.w, (strip.chords, strip.two_lines))
                }
                LyricsPosition::Bottom => {
                    // In landscape, a one-line strip without chords shares the bar's row.
                    let beside = area.w > area.h && lyrics_h <= bar_h;
                    if beside {
                        let bar_w = (area.w * 0.45).max(scale.pt(320.0)).min(area.w);
                        let rect = FRect::new(
                            area.x + bar_w,
                            bar_y + (bar_h - lyrics_h) / 2.0,
                            (area.w - bar_w).max(1.0),
                            lyrics_h,
                        );
                        let stage = FRect::new(area.x, area.y, area.w, (area.h - bar_h).max(1.0));
                        (stage, Some(rect), bar_w, (strip.chords, strip.two_lines))
                    } else {
                        let rect = FRect::new(area.x, bar_y - lyrics_h, area.w, lyrics_h);
                        let stage = FRect::new(
                            area.x,
                            area.y,
                            area.w,
                            (area.h - bar_h - lyrics_h).max(1.0),
                        );
                        (stage, Some(rect), area.w, (strip.chords, strip.two_lines))
                    }
                }
            }
        }
        None => (
            FRect::new(area.x, area.y, area.w, (area.h - bar_h).max(1.0)),
            None,
            area.w,
            (false, false),
        ),
    };
    let mut bar = Layer::new(scale, pm_display::ui::THEME);
    let t = scale.target();
    let menu_button = FRect::new(area.x + pad, bar_y + (bar_h - t) / 2.0, t, t);
    let words = pm_display::words::messages(words::locale());
    let start = menu_button.x + t + scale.gap() * 1.5;
    let view = BarView {
        transport,
        restart: false,
        practice: false,
        battery: None,
        seek_timeline,
    };
    let seek = Bar::lay_out(
        &mut bar,
        text,
        words,
        &view,
        FRect::new(start, bar_y, (area.x + bar_w - pad - start).max(1.0), bar_h),
    );
    Layout {
        stage,
        lyrics: lyrics_rect,
        lyrics_view,
        bar_back: FRect::new(0.0, bar_y, w, h - bar_y),
        bar,
        seek,
        menu_button,
    }
}

impl All {
    /// All for `prepared`, titled `title` by `artist`.
    #[must_use]
    pub fn new(prepared: Prepared, title: String, artist: Option<String>) -> Self {
        let screen = Screen::for_song(&prepared.song, &prepared.parts, 0).stretched();
        let count = prepared.parts.parts.len();
        let sings = singing_parts(&prepared.song, &prepared.parts);
        let colors = pm_display::color::part_colors(
            prepared
                .parts
                .parts
                .iter()
                .map(|part| PartKind::of_program(part.program)),
        );
        let lines: Vec<PartLine> = prepared
            .parts
            .parts
            .iter()
            .enumerate()
            .map(|(i, part)| PartLine {
                name: words::instrument_name(&part.name),
                key: None,
                played: false,
                muted: false,
                solo: false,
                lane: 0,
                off_lane: false,
                color: Some(colors[i]),
                icon_color: colors[i],
                sounding: None,
                sings: sings[i],
                chords: false,
                kind: PartKind::of_program(part.program),
            })
            .collect();
        let mut families = Vec::new();
        for line in &lines {
            if !families.contains(&line.kind) {
                families.push(line.kind);
            }
        }
        Self {
            song: Arc::new(prepared.song),
            parts: Arc::new(prepared.parts),
            title,
            artist,
            hash: prepared.hash,
            screen,
            transpose: 0,
            lane: vec![0; count],
            off: vec![false; count],
            lines,
            families,
            family: None,
            family_played: vec![false; count],
        }
    }

    /// The distinct part families in this song.
    #[must_use]
    pub fn families(&self) -> &[PartKind] {
        &self.families
    }

    /// The part family currently shown alone; `None` shows every part.
    #[must_use]
    pub fn family(&self) -> Option<PartKind> {
        self.family
    }

    /// Cycles to the next part family: all parts, then each family in turn, and back to all parts.
    /// Returns the new family, or `None` when the song has fewer than two families to switch
    /// between.
    pub fn next_family(&mut self) -> Option<Option<PartKind>> {
        if self.families.len() <= 1 {
            return None;
        }
        let next = match self.family {
            None => Some(self.families[0]),
            Some(current) => self
                .families
                .iter()
                .position(|&k| k == current)
                .and_then(|i| self.families.get(i + 1).copied()),
        };
        self.family = next;
        for (played, line) in self.family_played.iter_mut().zip(&self.lines) {
            *played = Some(line.kind) == next;
        }
        Some(next)
    }

    /// Whether the lyrics have a strip: the song has some.
    #[must_use]
    pub fn has_lyrics(&self) -> bool {
        !self.song.lyrics.is_empty()
    }

    /// Fits how far ahead the lane shows to a stage `stage_h` pixels tall at `px` pixels a point,
    /// unless `given` says how far.
    pub fn fit_lookahead(&mut self, stage_h: f32, px: f32, given: Option<u64>) {
        let ahead = given.unwrap_or_else(|| lookahead_for(stage_h / px.max(1.0)));
        self.screen.set_lookahead(ahead);
    }

    /// How far ahead the lane shows, in microseconds.
    #[must_use]
    pub fn lookahead_us(&self) -> u64 {
        self.screen.lookahead_us()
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

    /// Each part's line, for the pictures over a lane, in its part color.
    #[must_use]
    pub fn lines(&self) -> &[PartLine] {
        &self.lines
    }

    /// Re-reads each part's display name after the language or instrument-name setting changes.
    pub fn refresh_names(&mut self) {
        for (line, part) in self.lines.iter_mut().zip(&self.parts.parts) {
            line.name = words::instrument_name(&part.name);
        }
    }

    /// Combined note-density timeline for the seek bar, over `bins` bins: the chosen family's
    /// parts, or every part when all are shown.
    #[must_use]
    pub fn timeline(&self, bins: usize) -> Vec<f32> {
        if self.family.is_some() {
            self.screen
                .combined_timeline(&self.song, &self.family_played, bins)
        } else {
            let every = vec![true; self.parts.parts.len()];
            self.screen.combined_timeline(&self.song, &every, bins)
        }
    }

    /// The song as the lane shows it, looking as `look` and `display` say.
    fn shown(&self, look: Look, display: &DisplaySettings) -> Shown<'_> {
        let single_family = self.family.is_some();
        let drums_only = self.family == Some(PartKind::Drums);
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
            every_grid: !single_family && display.every_grid,
            grid_speed: !single_family && display.grid_speed,
            // The drums' row is always under the lane here, so they take no box of the grid.
            grid_drums: false,
            grid: Grid::of(1, 0),
            of_row: None,
            last_chord: display.last_chord,
            chord_part: None,
            chord_name_colors: display.chord_name_colors,
            played_chords: None,
            input_keys: None,
            song: &self.song,
            parts: &self.parts,
            // Nothing played when showing every part: the every lane alone takes the whole stage.
            // With a family chosen, only that family's parts fall.
            played: if single_family {
                &self.family_played
            } else {
                &[]
            },
            lane: &self.lane,
            lanes: 1,
            lane_hidden: &[false],
            lane_types: &[LaneType::Notes],
            lane_bass: &[LaneBass::Auto],
            lane_instruments: &[LaneInstrument::Keys],
            lane_clefs: &[LaneClef::Auto],
            lane_own: &[],
            lanes_on: None,
            every: !single_family,
            note_names: display.note_names,
            repeated_names: display.repeated_names,
            neck_names: display.neck_names,
            staff_names: display.staff_names,
            muted: &self.off,
            solo: &self.off,
            loop_marks: look.loop_marks,
            transpose: look.transpose,
            held: look.held.0,
            held_drums: look.held.1,
            drums_always: if single_family {
                !drums_only && display.drums_always
            } else {
                true
            },
            auto_fit: display.auto_fit,
            muted_tracks: [false; DrumTrack::ALL.len()],
            solo_tracks: [false; DrumTrack::ALL.len()],
        }
    }

    /// Draws All at `now_us` as `layout` lays it out, looking as `look` and `display` say;
    /// `pointer` lights the button under it.
    pub fn draw(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        (layout, scale, look): (&Layout, Scale, Look),
        display: &DisplaySettings,
        now_us: u64,
        pointer: Option<(f32, f32)>,
    ) -> Result<(), sdl3::Error> {
        let (r, g, b) = pm_display::ui::theme::STAGE;
        canvas.set_draw_color(sdl3::pixels::Color::RGB(r, g, b));
        canvas.clear();
        let mut lines = self.lines.clone();
        let mut lane_names = Vec::new();
        if let Some(kind) = self.family {
            for (line, &played) in lines.iter_mut().zip(&self.family_played) {
                line.played = played;
            }
            let catalog = pm_display::words::messages(words::locale());
            lane_names.push(catalog.msg(kind.label_key()).into_owned());
        }
        let mut overlay = overlay(lines, scale);
        overlay.lane_names = lane_names;
        self.screen.draw(
            canvas,
            text,
            Some(self.shown(look, display)),
            now_us,
            &overlay,
            layout.stage,
        )?;
        draw_under(canvas, text, layout, &self.song, now_us, pointer)
    }
}

/// What a lane draws over itself: the parts' `lines`, for the pictures over it, and nothing else.
#[must_use]
pub fn overlay(lines: Vec<PartLine>, scale: Scale) -> Overlay {
    Overlay {
        help: None,
        parts: lines,
        parts_cursor: None,
        lyrics_cursor: false,
        chart_cursor: None,
        choices: None,
        locale: words::locale(),
        lane_names: Vec::new(),
        lane_naming: None,
        scale,
        color_guide: None,
    }
}

/// Draws what `layout` lays out under the notes of `song` at `now_us`: the bar, and the lyrics'
/// strip if it has one; `pointer` lights the button under it.
pub fn draw_under(
    canvas: &mut WindowCanvas,
    text: &Text,
    layout: &Layout,
    song: &Song,
    now_us: u64,
    pointer: Option<(f32, f32)>,
) -> Result<(), sdl3::Error> {
    let (r, g, b) = theme::PANEL;
    canvas.set_draw_color(sdl3::pixels::Color::RGB(r, g, b));
    canvas.fill_rect(layout.bar_back)?;
    if let Some(strip) = layout.lyrics {
        let (chords, two_lines) = layout.lyrics_view;
        let view = LyricsView {
            font: text,
            chords: chords.then_some(song.chord_marks.as_slice()),
            two_lines,
        };
        pm_display::lyrics::draw_lyrics(canvas, view, song, now_us, strip)?;
    }
    layout.bar.draw(canvas, text, pointer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_stage_shows_less_ahead_and_a_tall_one_the_full_app_s_three_seconds() {
        assert_eq!(lookahead_for(600.0), 3_000_000);
        assert_eq!(lookahead_for(260.0), 2_000_000);
        assert_eq!(lookahead_for(100.0), LOOKAHEAD_LEAST_US);
    }

    #[test]
    fn lyrics_sit_at_the_top_by_default_and_move_to_the_bottom_when_chosen() {
        let text = Text::debug();
        let scale = Scale::mouse(1.0);
        let top = lay_out(
            &text,
            ((400.0, 800.0), scale),
            Insets::default(),
            Transport::default(),
            Some(LyricsStrip {
                chords: false,
                two_lines: false,
                position: LyricsPosition::Top,
            }),
            None,
        );
        let top_rect = top.lyrics.unwrap();
        assert_eq!(top_rect.y, 0.0);
        assert!(top.stage.y >= top_rect.h - 0.5);

        let bottom = lay_out(
            &text,
            ((400.0, 800.0), scale),
            Insets::default(),
            Transport::default(),
            Some(LyricsStrip {
                chords: false,
                two_lines: false,
                position: LyricsPosition::Bottom,
            }),
            None,
        );
        let bottom_rect = bottom.lyrics.unwrap();
        assert_eq!(bottom.stage.y, 0.0);
        assert!(bottom_rect.y >= bottom.stage.h - 0.5);
    }

    #[test]
    fn all_cycles_through_part_families_and_back_to_all() {
        use pm_song::Part;
        let prepared = Prepared {
            song: Song::default(),
            parts: Parts {
                parts: vec![
                    Part {
                        name: "Piano".into(),
                        program: Some(0),
                        selectors: Vec::new(),
                    },
                    Part {
                        name: "Guitar".into(),
                        program: Some(25),
                        selectors: Vec::new(),
                    },
                    Part {
                        name: "Organ".into(),
                        program: Some(16),
                        selectors: Vec::new(),
                    },
                ],
                ..Parts::default()
            },
            curation: None,
            hash: None,
        };
        let mut all = All::new(prepared, "Song".into(), None);
        assert_eq!(all.families(), &[PartKind::Keys, PartKind::Guitar]);
        assert_eq!(all.family(), None);
        assert_eq!(all.next_family(), Some(Some(PartKind::Keys)));
        assert_eq!(all.family_played, vec![true, false, true]);
        assert_eq!(all.next_family(), Some(Some(PartKind::Guitar)));
        assert_eq!(all.family_played, vec![false, true, false]);
        assert_eq!(all.next_family(), Some(None));
        assert_eq!(all.family_played, vec![false, false, false]);
    }
}
