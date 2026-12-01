//! Lyrics in a row of their own above the falling notes, so no word hides a note: one line of
//! text, the line being sung on one side and the next already waiting on the other, alternating
//! left and right as KaraokeMachine alternates its two rows, and a wipe crossing each syllable as
//! it is sung. A line too long for half the row is drawn alone, centered.
//!
//! [`visible`] decides which lines are due and how far the wipe has gone, and [`arrange`] where
//! each goes in the row, with no SDL, so both are tested on their own; [`draw_lyrics`] turns that
//! into pixels, measuring each syllable so the wipe stays on the words.

use pm_song::{LyricLine, Song};
use sdl3::pixels::Color;
use sdl3::render::{BlendMode, FRect, WindowCanvas};

use crate::text::Text;

/// The lyrics as a frame shows them.
#[derive(Debug, Clone, Copy)]
pub struct LyricsView<'a> {
    /// The font, larger than the rest of the text.
    pub font: &'a Text,
}

/// Room above and below the line in the lyrics row, in pixels.
const ROW_PAD: f32 = 6.0;

/// Room kept at each end of a half of the row, in pixels.
const MARGIN: f32 = 16.0;

/// The row's background, a shade darker than the falling area's.
const ROW_BACKGROUND: Color = Color::RGB(10, 10, 14);

/// A line further ahead than this is not shown yet: an instrumental shows no words.
const LEAD_US: u64 = 6_000_000;

/// Text not yet sung.
const PENDING: Color = Color::RGB(240, 240, 245);
/// Text sung: the wipe's color, KaraokeMachine's amber.
const SUNG: Color = Color::RGB(255, 193, 7);
/// The line waiting on the other side, dimmer so the eye knows which is being sung.
const WAITING: Color = Color::RGB(150, 150, 160);

/// A half of the lyrics row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The left half: even lines.
    Left,
    /// The right half: odd lines.
    Right,
}

impl Side {
    /// The side line `index` of a song takes: even lines left, odd lines right.
    fn of(index: usize) -> Self {
        if index.is_multiple_of(2) {
            Self::Left
        } else {
            Self::Right
        }
    }
}

/// A line due on the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VisibleLine {
    /// Index in [`Song::lyrics`].
    pub index: usize,
    /// The side it takes: lines alternate between the two.
    pub side: Side,
    /// Whether it is the line being sung, or about to be.
    pub current: bool,
    /// Syllables fully sung.
    pub sung: usize,
    /// How far through the next syllable the wipe is, 0 to 1.
    pub progress: f32,
}

/// The lines due at `now_us`: the current one and the next, each on its side.
pub fn visible(song: &Song, now_us: u64) -> Vec<VisibleLine> {
    let Some(current) = song.lyric_line_at(now_us) else {
        return Vec::new();
    };
    let line = &song.lyrics[current];
    if line.start_us > now_us + LEAD_US {
        return Vec::new();
    }
    let (sung, progress) = wipe(line, now_us);
    let mut lines = vec![VisibleLine {
        index: current,
        side: Side::of(current),
        current: true,
        sung,
        progress,
    }];
    if let Some(next) = song.lyrics.get(current + 1)
        && next.start_us <= now_us + LEAD_US * 2
    {
        lines.push(VisibleLine {
            index: current + 1,
            side: Side::of(current + 1),
            current: false,
            sung: 0,
            progress: 0.0,
        });
    }
    lines
}

/// How far the wipe has crossed `line` at `now_us`: syllables done, and the fraction of the next.
fn wipe(line: &LyricLine, now_us: u64) -> (usize, f32) {
    let sung = line
        .syllables
        .iter()
        .take_while(|s| s.end_us <= now_us)
        .count();
    let progress = line.syllables.get(sung).map_or(0.0, |s| {
        if now_us <= s.start_us || s.end_us <= s.start_us {
            0.0
        } else {
            (now_us - s.start_us) as f32 / (s.end_us - s.start_us) as f32
        }
    });
    (sung, progress.clamp(0.0, 1.0))
}

/// Where each of `lines` starts in a row `row_w` wide, measured `widths`; `None` leaves it out.
///
/// A line that fits half the row goes in the middle of its side; one that does not is centered
/// alone, and the line waiting is then left out, so the row is only ever one line of text. A line
/// keeps its place while it waits and while it is sung.
pub fn arrange(lines: &[VisibleLine], widths: &[f32], row_w: f32) -> Vec<Option<f32>> {
    let half = row_w / 2.0;
    let fits = |w: f32| w + 2.0 * MARGIN <= half;
    let all_fit = widths.iter().all(|&w| fits(w));
    lines
        .iter()
        .zip(widths)
        .map(|(line, &w)| {
            if fits(w) {
                if !(line.current || all_fit) {
                    return None;
                }
                let left = match line.side {
                    Side::Left => 0.0,
                    Side::Right => half,
                };
                Some(left + (half - w) / 2.0)
            } else if line.current {
                Some(((row_w - w) / 2.0).max(MARGIN))
            } else {
                None
            }
        })
        .collect()
}

/// The height of the lyrics row for lyrics drawn in `font`.
pub fn row_height(font: &Text) -> f32 {
    font.line_height() + 2.0 * ROW_PAD
}

/// Draws the lyrics of `song` at `now_us` in `row`, the row kept for them above the notes.
pub fn draw_lyrics(
    canvas: &mut WindowCanvas,
    view: LyricsView,
    song: &Song,
    now_us: u64,
    row: FRect,
) -> Result<(), sdl3::Error> {
    canvas.set_blend_mode(BlendMode::None);
    canvas.set_draw_color(ROW_BACKGROUND);
    canvas.fill_rect(row)?;

    let lines = visible(song, now_us);
    if lines.is_empty() {
        return Ok(());
    }
    let font = view.font;
    let line_h = font.line_height();
    let texts: Vec<String> = lines.iter().map(|l| song.lyrics[l.index].text()).collect();
    let widths: Vec<f32> = texts.iter().map(|t| font.width(t)).collect();
    let y = row.y + (row.h - line_h) / 2.0;

    for ((visible, text), x) in lines
        .iter()
        .zip(&texts)
        .zip(arrange(&lines, &widths, row.w))
    {
        let Some(x) = x.map(|x| row.x + x) else {
            continue;
        };
        if !visible.current {
            font.draw(canvas, text, x, y, WAITING)?;
            continue;
        }
        font.draw(canvas, text, x, y, PENDING)?;
        // The wipe: the syllables sung, and the part of the next, measured in the font.
        let line = &song.lyrics[visible.index];
        let done: String = line.syllables[..visible.sung]
            .iter()
            .map(|s| s.text.as_str())
            .collect();
        let mut sung_w = font.width(&done);
        if let Some(next) = line.syllables.get(visible.sung) {
            sung_w += font.width(&next.text) * visible.progress;
        }
        if sung_w > 0.0 {
            let previous = canvas.clip_rect();
            canvas.set_clip_rect(sdl3::rect::Rect::new(
                x as i32,
                y as i32,
                sung_w.ceil() as u32,
                line_h.ceil() as u32 + 4,
            ));
            let drawn = font.draw(canvas, text, x, y, SUNG);
            canvas.set_clip_rect(previous);
            drawn?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use pm_song::Syllable;

    fn line(syllables: &[(&str, u64, u64)]) -> LyricLine {
        let syllables: Vec<Syllable> = syllables
            .iter()
            .map(|&(text, start_us, end_us)| Syllable {
                text: text.to_owned(),
                start_us,
                end_us,
            })
            .collect();
        LyricLine {
            start_us: syllables[0].start_us,
            end_us: syllables[syllables.len() - 1].end_us,
            syllables,
            contact_redacted: false,
        }
    }

    fn song() -> Song {
        Song {
            lyrics: vec![
                line(&[("Hel", 1_000, 2_000), ("lo", 2_000, 3_000)]),
                line(&[("world", 4_000, 5_000)]),
                line(&[("far", 30_000_000, 31_000_000)]),
            ],
            ..Song::default()
        }
    }

    fn due(index: usize, current: bool) -> VisibleLine {
        VisibleLine {
            index,
            side: Side::of(index),
            current,
            sung: 0,
            progress: 0.0,
        }
    }

    #[test]
    fn the_current_line_and_the_next_alternate_sides() {
        let song = song();
        let lines = visible(&song, 2_500);
        assert_eq!(lines.len(), 2);
        assert_eq!(
            (lines[0].index, lines[0].side, lines[0].current),
            (0, Side::Left, true)
        );
        assert_eq!((lines[0].sung, lines[0].progress), (1, 0.5));
        assert_eq!(
            (lines[1].index, lines[1].side, lines[1].current),
            (1, Side::Right, false)
        );
        let lines = visible(&song, 3_500);
        assert_eq!(
            (lines[0].index, lines[0].side),
            (1, Side::Right),
            "line 1 keeps its side"
        );
        assert_eq!((lines[0].sung, lines[0].progress), (0, 0.0), "not started");
        assert_eq!(lines.len(), 1, "the line after is too far ahead");
    }

    #[test]
    fn nothing_is_shown_long_before_a_line_or_after_the_last() {
        let song = song();
        assert!(visible(&song, 10_000).is_empty(), "an instrumental");
        assert_eq!(visible(&song, 25_000_000).len(), 1);
        assert!(visible(&song, 32_000_000).is_empty());
        assert!(visible(&Song::default(), 0).is_empty());
    }

    #[test]
    fn short_lines_share_the_row_each_on_its_side() {
        let lines = [due(2, true), due(3, false)];
        assert_eq!(
            arrange(&lines, &[100.0, 200.0], 1000.0),
            vec![Some(200.0), Some(650.0)],
            "each centered in its half"
        );
        let lines = [due(3, true), due(4, false)];
        assert_eq!(
            arrange(&lines, &[200.0, 100.0], 1000.0),
            vec![Some(650.0), Some(200.0)],
            "the line sung keeps the side it waited on"
        );
    }

    #[test]
    fn a_line_too_long_for_its_half_is_shown_alone() {
        let lines = [due(0, true), due(1, false)];
        assert_eq!(
            arrange(&lines, &[600.0, 100.0], 1000.0),
            vec![Some(200.0), None],
            "the long line centered, the next left out"
        );
        assert_eq!(
            arrange(&lines, &[100.0, 600.0], 1000.0),
            vec![Some(200.0), None],
            "the short line on its side, the long one waits its turn"
        );
        assert_eq!(
            arrange(&lines[..1], &[1500.0], 1000.0),
            vec![Some(MARGIN)],
            "wider than the row: from its left end"
        );
    }
}
