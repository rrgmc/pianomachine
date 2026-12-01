//! Lyrics over the falling notes, as KaraokeMachine draws them: two rows that alternate, the line
//! being sung in one and the next already waiting in the other, and a wipe crossing each syllable
//! as it is sung.
//!
//! [`visible`] decides which lines are on the screen and how far the wipe has gone, with no SDL,
//! so it is tested on its own; [`draw_lyrics`] turns that into pixels, measuring each syllable so
//! the wipe stays on the words.

use pm_song::{LyricLine, Song};
use sdl3::pixels::Color;
use sdl3::render::{BlendMode, FRect, WindowCanvas};

use crate::text::Text;

/// Where the lyrics are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LyricsPlace {
    /// At the top of the falling notes, under the help lines.
    #[default]
    Top,
    /// In the middle of the falling notes.
    Middle,
}

/// The lyrics as a frame shows them: the font and where.
#[derive(Debug, Clone, Copy)]
pub struct LyricsView<'a> {
    /// The font, larger than the rest of the text.
    pub font: &'a Text,
    /// Where on the screen.
    pub place: LyricsPlace,
}

/// The rows the lyrics take.
pub const ROWS: usize = 2;

/// A line further ahead than this is not shown yet: an instrumental shows no words.
const LEAD_US: u64 = 6_000_000;

/// Text not yet sung.
const PENDING: Color = Color::RGB(240, 240, 245);
/// Text sung: the wipe's color, KaraokeMachine's amber.
const SUNG: Color = Color::RGB(255, 193, 7);
/// The line waiting in the other row, dimmer so the eye knows which is being sung.
const WAITING: Color = Color::RGB(150, 150, 160);

/// A line placed on the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VisibleLine {
    /// Index in [`Song::lyrics`].
    pub index: usize,
    /// The row it takes: lines alternate between the two.
    pub row: usize,
    /// Whether it is the line being sung, or about to be.
    pub current: bool,
    /// Syllables fully sung.
    pub sung: usize,
    /// How far through the next syllable the wipe is, 0 to 1.
    pub progress: f32,
}

/// The lines to draw at `now_us`: the current one and the next, each in its row.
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
        row: current % ROWS,
        current: true,
        sung,
        progress,
    }];
    if let Some(next) = song.lyrics.get(current + 1)
        && next.start_us <= now_us + LEAD_US * 2
    {
        lines.push(VisibleLine {
            index: current + 1,
            row: (current + 1) % ROWS,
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

/// Draws the lyrics of `song` at `now_us` within `area`: in two rows at its top, or in its
/// middle.
pub fn draw_lyrics(
    canvas: &mut WindowCanvas,
    view: LyricsView,
    song: &Song,
    now_us: u64,
    area: FRect,
) -> Result<(), sdl3::Error> {
    let lines = visible(song, now_us);
    if lines.is_empty() {
        return Ok(());
    }
    let font = view.font;
    let line_h = font.line_height();
    let gap = line_h * 0.15;
    let block_h = ROWS as f32 * line_h + gap + 16.0;
    let top = match view.place {
        LyricsPlace::Top => area.y + 4.0,
        LyricsPlace::Middle => area.y + (area.h - block_h) / 2.0,
    };

    // A dark band behind both rows, so the words read over the notes.
    let widest = lines
        .iter()
        .map(|l| font.width(&song.lyrics[l.index].text()))
        .fold(0.0f32, f32::max);
    let band_w = (widest + 48.0).min(area.w);
    canvas.set_blend_mode(BlendMode::Blend);
    canvas.set_draw_color(Color::RGBA(8, 8, 12, 190));
    canvas.fill_rect(FRect::new(
        area.x + (area.w - band_w) / 2.0,
        top,
        band_w,
        block_h,
    ))?;
    canvas.set_blend_mode(BlendMode::None);

    for visible in lines {
        let line = &song.lyrics[visible.index];
        let text = line.text();
        let width = font.width(&text);
        let x = area.x + ((area.w - width) / 2.0).max(8.0);
        let y = top + 8.0 + visible.row as f32 * (line_h + gap);
        if !visible.current {
            font.draw(canvas, &text, x, y, WAITING)?;
            continue;
        }
        font.draw(canvas, &text, x, y, PENDING)?;
        // The wipe: the syllables sung, and the part of the next, measured in the font.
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
            let drawn = font.draw(canvas, &text, x, y, SUNG);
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

    #[test]
    fn the_current_line_and_the_next_alternate_rows() {
        let song = song();
        let lines = visible(&song, 2_500);
        assert_eq!(lines.len(), 2);
        assert_eq!(
            (lines[0].index, lines[0].row, lines[0].current),
            (0, 0, true)
        );
        assert_eq!((lines[0].sung, lines[0].progress), (1, 0.5));
        assert_eq!(
            (lines[1].index, lines[1].row, lines[1].current),
            (1, 1, false)
        );
        let lines = visible(&song, 3_500);
        assert_eq!(
            (lines[0].index, lines[0].row),
            (1, 1),
            "line 1 keeps its row"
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
}
