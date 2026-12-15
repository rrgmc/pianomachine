//! The app's side of [`sm_ui`]: its pictures, named for what they mean here, and its [`THEME`]
//! value plus the colors of its own meanings. The widgets themselves are `sm-ui`'s.
//!
//! [`Glyph`] names each button's picture by what it stands for in PianoMachine (the parts, the
//! lanes, solo): most are one of `sm-ui`'s shapes ([`sm_ui::Glyph`]), and the few only this app
//! draws are drawn here, on the same 24-unit grid. [`Layer`], [`Kind`] and [`Widget`] are
//! `sm-ui`'s with these pictures.

use sdl3::render::FRect;

use sm_ui::{Grid, Picture};

pub use sm_ui::shapes::{keep_vertices, kept_vertices};
pub use sm_ui::widget::{
    Align, Direction, Mode, Scale, SidePanel, Size, Style, Theme, chip_more_width, draw_label, fit,
    glyph_side, inside, outline_rect, stepper_width, wrap, wrap_hints,
};
pub use sm_ui::{DebugTexts, Shapes, draw_debug_text_scaled};

use crate::color::Rgb;
use crate::text::Text;

/// Widgets laid out, with the app's pictures: `sm-ui`'s [`sm_ui::Layer`].
pub type Layer<H> = sm_ui::Layer<H, Glyph>;
/// What a widget shows, with the app's pictures.
pub type Kind = sm_ui::Kind<Glyph>;
/// One widget, with the app's pictures.
pub type Widget<H> = sm_ui::Widget<H, Glyph>;

/// PianoMachine's widget theme, passed to [`Layer::new`]: `sm-ui`'s dark one with a lighter
/// `chosen`, so a chosen segment or row stands out from the raised track and the panel under it.
pub const THEME: Theme = Theme {
    chosen: (78, 86, 108),
    ..Theme::DARK
};

/// The widgets' colors, and those of the app's own meanings.
pub mod theme {
    use super::THEME;
    use crate::color::Rgb;

    /// Behind everything.
    pub const STAGE: Rgb = THEME.stage;
    /// A panel, the title row and the bottom bar.
    pub const PANEL: Rgb = THEME.panel;
    /// A button on a panel, a chosen tab.
    pub const RAISED: Rgb = THEME.raised;
    /// Between things: borders, rules, an empty track.
    pub const LINE: Rgb = THEME.line;
    /// A choice chosen in a choice of several.
    pub const CHOSEN: Rgb = THEME.chosen;
    /// Writing.
    pub const INK: Rgb = THEME.ink;
    /// Writing that matters less: subtitles, buttons at rest.
    pub const DIM: Rgb = THEME.dim;
    /// The accent: what is on, what is played, the main button.
    pub const ACCENT: Rgb = THEME.accent;
    /// Writing on the accent.
    pub const ON_ACCENT: Rgb = THEME.on_accent;
    /// A notice's background, warm.
    pub const NOTICE: Rgb = THEME.notice;
    /// A notice's border.
    pub const NOTICE_LINE: Rgb = THEME.notice_line;
    /// Something that went wrong.
    pub const PROBLEM: Rgb = THEME.problem;

    /// The moment the song is at: the hit line, and (faintly) the mark across a timeline. A green
    /// of its own, since the screen is full of pale things (note names, labels, the line at the
    /// keys) and a white or gray line read as one of them.
    pub const NOW: Rgb = (110, 255, 150);
    /// The MIDI port's light while connected.
    pub const CONNECTED: Rgb = (62, 207, 110);
    /// A part shown: its notes fall as a guide. Apart from the accent, which is the part played.
    pub const SHOWN: Rgb = (74, 144, 240);
    /// A part off: neither falling nor heard.
    pub const OFF: Rgb = (214, 84, 84);
}

/// Strikes through `words`, drawn in `text`'s small size from the left of `row` and cut to its
/// width, with a line in [`theme::OFF`] across its middle: a part's name whose notes fall
/// somewhere other than its lane, as its lane chip's red cross says.
pub fn strike<H: Copy>(layer: &mut Layer<H>, text: &Text, row: FRect, words: &str) {
    let w = text.small().width(words).min(row.w);
    if w <= 0.0 {
        return;
    }
    let h = layer.scale.pt(1.5).max(1.0).round();
    let y = (row.y + (row.h - h) / 2.0).round();
    layer.push(
        FRect::new(row.x, y, w, h),
        Kind::Fill {
            color: theme::OFF,
            radius: 0.0,
        },
        None,
    );
}

/// The width a button needs for `label` and `glyph` at `scale`, in pixels, its text in
/// `text`'s small size.
#[must_use]
pub fn button_width(text: &Text, scale: Scale, label: &str, glyph: Option<Glyph>) -> f32 {
    sm_ui::button_width(text, scale, label, glyph.is_some())
}

/// A picture on a button, by what it means in the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Glyph {
    /// A chevron pointing left: back.
    Back,
    /// Three lines, the last shorter: the parts.
    Parts,
    /// Two vertical bars side by side: the lanes.
    Lanes,
    /// A box with a row of keys across its foot: the Stage, the lanes played over their keys.
    Stage,
    /// A stopwatch: practice.
    Practice,
    /// An eye: what is shown.
    View,
    /// A gear: the settings.
    Settings,
    /// An arrow turning back: to the start.
    Restart,
    /// An arrow turning forward, Restart's mirrored: the lanes rotated.
    Rotate,
    /// Two arrows chasing each other: the loop.
    Loop,
    /// A magnifying glass: search.
    Search,
    /// A triangle pointing right, filled.
    Play,
    /// Two bars, filled.
    Pause,
    /// A cross: close.
    Close,
    /// A minus sign.
    Minus,
    /// A plus sign.
    Plus,
    /// A five-pointed star, outlined.
    Star,
    /// A five-pointed star, filled.
    StarFilled,
    /// A pin: kept in place.
    Pin,
    /// A loudspeaker sounding: heard.
    Heard,
    /// A circle struck through: off.
    Off,
    /// Headphones: solo, the part heard alone.
    Solo,
    /// Three bars staggered along a line: the parts' timelines.
    Timelines,
    /// Four squares: every part, and the song list as a grid.
    Every,
    /// Three lines, each after a dot: the song list as a table.
    Rows,
    /// Three dots in a row: more, opened in place.
    More,
    /// Two chevrons pointing right: narrower, toward the right edge.
    Narrower,
    /// Two chevrons pointing left: wider, away from the right edge.
    Wider,
    /// A bookmark: the saved views.
    Views,
    /// A chevron up over a chevron down, pointing apart: open every part.
    Expand,
    /// A chevron down over a chevron up, pointing together: close every part.
    Collapse,
    /// A folder with a tab: the folder of loose files.
    Folder,
    /// A page with a folded corner: a file opened on its own.
    File,
    /// A bar filled across the top over an empty box: the row above the notes.
    Above,
    /// Dashed rows across the top of a box: the parts band over the Stage.
    Band,
    /// A diagonal pencil: rename.
    Rename,
    /// A chevron pointing right: folded.
    ChevronRight,
    /// A chevron pointing down: unfolded.
    ChevronDown,
    /// A lightning bolt, filled: plugged in.
    Bolt,
    /// Three lines of one length: a menu that unfolds.
    Menu,
    /// A tick: the value chosen, in a list.
    Check,
    /// A box split in two, its right half split again: the lanes' boxes, arranged.
    Arrange,
    /// Three note heads stacked on one stem: chords, as a lane shows them.
    Chords,
    /// A speech bubble with two lines of words in it: the lyrics.
    Lyrics,
    /// A painter's palette, its thumb hole at the lower right and three dabs of paint: how the
    /// notes are colored.
    Colors,
    /// A small QR code: three corner squares and modules in the fourth: the admin page's QR card.
    Qr,
    /// An hourglass, sand in its lower bulb: the lane wait mode waits on.
    Hourglass,
    /// A television's remote: a tall box, a round button and two small ones under it: another
    /// app controlled from this one.
    Remote,
}

impl Glyph {
    /// The `sm-ui` shape it is drawn as; `None` for a picture only this app draws.
    #[must_use]
    pub fn shape(self) -> Option<sm_ui::Glyph> {
        use sm_ui::Glyph as G;
        Some(match self {
            Self::Back => G::ChevronLeft,
            Self::Practice => G::Stopwatch,
            Self::View => G::Eye,
            Self::Settings => G::Gear,
            Self::Restart => G::Undo,
            Self::Rotate => G::Redo,
            Self::Loop => G::Loop,
            Self::Search => G::Magnifier,
            Self::Play => G::Play,
            Self::Pause => G::Pause,
            Self::Close => G::Cross,
            Self::Minus => G::Minus,
            Self::Plus => G::Plus,
            Self::Star => G::Star,
            Self::StarFilled => G::StarFilled,
            Self::Pin => G::Pin,
            Self::Heard => G::Speaker,
            Self::Off => G::Prohibited,
            Self::Solo => G::Headphones,
            Self::Every => G::Grid,
            Self::Rows => G::List,
            Self::More => G::Dots,
            Self::Narrower => G::DoubleChevronRight,
            Self::Wider => G::DoubleChevronLeft,
            Self::Views => G::Bookmark,
            Self::Expand => G::Expand,
            Self::Collapse => G::Collapse,
            Self::Folder => G::Folder,
            Self::File => G::File,
            Self::Rename => G::Pencil,
            Self::ChevronRight => G::ChevronRight,
            Self::ChevronDown => G::ChevronDown,
            Self::Bolt => G::Bolt,
            Self::Parts
            | Self::Lanes
            | Self::Stage
            | Self::Timelines
            | Self::Above
            | Self::Band
            | Self::Menu
            | Self::Check
            | Self::Arrange
            | Self::Chords
            | Self::Lyrics
            | Self::Colors
            | Self::Qr
            | Self::Hourglass
            | Self::Remote => return None,
        })
    }
}

impl From<sm_ui::Glyph> for Glyph {
    /// The meaning `sm-ui`'s own widgets put a shape on a button for: the stepper's minus and plus,
    /// the side panel's pin, and each other shape the one meaning the app gives it.
    fn from(shape: sm_ui::Glyph) -> Self {
        use sm_ui::Glyph as G;
        match shape {
            G::ChevronLeft => Self::Back,
            G::ChevronRight => Self::ChevronRight,
            G::ChevronDown => Self::ChevronDown,
            G::DoubleChevronLeft => Self::Wider,
            G::DoubleChevronRight => Self::Narrower,
            G::Expand => Self::Expand,
            G::Collapse => Self::Collapse,
            G::Cross => Self::Close,
            G::Minus => Self::Minus,
            G::Plus => Self::Plus,
            G::Play => Self::Play,
            G::Pause => Self::Pause,
            G::Magnifier => Self::Search,
            G::Gear => Self::Settings,
            G::Eye => Self::View,
            G::Star => Self::Star,
            G::StarFilled => Self::StarFilled,
            G::Pin => Self::Pin,
            G::Dots => Self::More,
            G::Folder => Self::Folder,
            G::File => Self::File,
            G::Pencil => Self::Rename,
            G::Undo => Self::Restart,
            G::Redo => Self::Rotate,
            G::Loop => Self::Loop,
            G::Speaker => Self::Heard,
            G::Prohibited => Self::Off,
            G::Headphones => Self::Solo,
            G::Stopwatch => Self::Practice,
            G::Bookmark => Self::Views,
            G::Grid => Self::Every,
            G::List => Self::Rows,
            G::Bolt => Self::Bolt,
            G::Check => Self::Check,
        }
    }
}

impl Picture for Glyph {
    fn draw(self, pen: &mut Shapes, r: FRect, color: Rgb) {
        if let Some(shape) = self.shape() {
            return shape.draw(pen, r, color);
        }
        let g = Grid::new(r);
        let p = |x: f32, y: f32| g.p(x, y);
        let w = g.line();
        match self {
            Self::Parts => {
                pen.stroke(&[p(4.0, 6.0), p(20.0, 6.0)], false, w, color);
                pen.stroke(&[p(4.0, 12.0), p(20.0, 12.0)], false, w, color);
                pen.stroke(&[p(4.0, 18.0), p(14.0, 18.0)], false, w, color);
            }
            Self::Menu => {
                for y in [6.0, 12.0, 18.0] {
                    pen.stroke(&[p(4.0, y), p(20.0, y)], false, w, color);
                }
            }
            Self::Check => {
                pen.stroke(&[p(4.5, 12.5), p(9.5, 17.5), p(19.5, 6.5)], false, w, color);
            }
            Self::Lanes => {
                for x in [4.0, 13.5] {
                    pen.stroke(
                        &[p(x, 4.0), p(x + 6.5, 4.0), p(x + 6.5, 20.0), p(x, 20.0)],
                        true,
                        w,
                        color,
                    );
                }
            }
            Self::Stage => {
                // Where the notes fall, over a row of keys.
                pen.stroke(
                    &[p(3.0, 4.0), p(21.0, 4.0), p(21.0, 20.0), p(3.0, 20.0)],
                    true,
                    w,
                    color,
                );
                pen.stroke(&[p(3.0, 14.0), p(21.0, 14.0)], false, w, color);
                for x in [7.5, 12.0, 16.5] {
                    pen.stroke(&[p(x, 14.0), p(x, 20.0)], false, w, color);
                }
            }
            Self::Timelines => {
                // A chart of when each part plays: bars starting and ending at different times.
                for (x0, x1, y) in [(3.0, 13.0, 4.5), (8.0, 21.0, 10.5), (5.0, 16.0, 16.5)] {
                    pen.convex(&[p(x0, y), p(x1, y), p(x1, y + 3.0), p(x0, y + 3.0)], color);
                }
            }
            Self::Band => {
                // The Stage's box, its top cut off as the band, two rows of dashes in it.
                pen.stroke(
                    &[p(3.0, 4.0), p(21.0, 4.0), p(21.0, 20.0), p(3.0, 20.0)],
                    true,
                    w,
                    color,
                );
                pen.stroke(&[p(3.0, 13.0), p(21.0, 13.0)], false, w, color);
                for (x0, x1, y) in [(5.5, 10.0, 7.0), (12.5, 18.5, 7.0), (7.0, 15.0, 10.0)] {
                    pen.convex(
                        &[
                            p(x0, y - 0.9),
                            p(x1, y - 0.9),
                            p(x1, y + 0.9),
                            p(x0, y + 0.9),
                        ],
                        color,
                    );
                }
            }
            Self::Above => {
                // The row above the notes: a bar filled across the top, the notes' box under it.
                pen.convex(
                    &[p(3.0, 4.0), p(21.0, 4.0), p(21.0, 8.5), p(3.0, 8.5)],
                    color,
                );
                pen.stroke(
                    &[p(3.0, 12.0), p(21.0, 12.0), p(21.0, 20.0), p(3.0, 20.0)],
                    true,
                    w,
                    color,
                );
            }
            Self::Arrange => {
                // The stage split left and right, the right half split top and bottom.
                pen.stroke(
                    &[p(3.0, 4.0), p(21.0, 4.0), p(21.0, 20.0), p(3.0, 20.0)],
                    true,
                    w,
                    color,
                );
                pen.stroke(&[p(10.0, 4.0), p(10.0, 20.0)], false, w, color);
                pen.stroke(&[p(10.0, 12.0), p(21.0, 12.0)], false, w, color);
            }
            Self::Chords => {
                // Three heads, a third apart, leaning as written notes do, on a stem at their
                // right.
                for y in [17.5, 12.75, 8.0] {
                    let head = [
                        p(5.0, y + 0.8),
                        p(6.5, y - 1.4),
                        p(10.0, y - 2.2),
                        p(12.0, y - 0.8),
                        p(10.5, y + 1.4),
                        p(7.0, y + 2.2),
                    ];
                    pen.convex(&head, color);
                }
                pen.stroke(&[p(12.0, 17.0), p(12.0, 3.0)], false, w, color);
                pen.stroke(&[p(12.0, 3.0), p(17.5, 6.5)], false, w, color);
            }
            Self::Lyrics => {
                // What is sung: a speech bubble, its tail at the lower left, two lines of words.
                pen.stroke(
                    &[
                        p(3.0, 4.0),
                        p(21.0, 4.0),
                        p(21.0, 16.0),
                        p(11.0, 16.0),
                        p(6.5, 20.5),
                        p(6.5, 16.0),
                        p(3.0, 16.0),
                    ],
                    true,
                    w,
                    color,
                );
                pen.stroke(&[p(7.0, 8.5), p(17.0, 8.5)], false, w, color);
                pen.stroke(&[p(7.0, 12.0), p(14.0, 12.0)], false, w, color);
            }
            Self::Colors => {
                // The palette's edge, open where the thumb goes through at the lower right; the
                // hole's own rim closes it, and three dabs of paint sit along the top.
                pen.stroke(&g.arc(12.0, 12.0, 9.0, 60.0, 375.0), false, w, color);
                pen.stroke(&g.arc(15.5, 15.5, 2.6, 0.0, 360.0), true, w, color);
                let u = r.w / 24.0;
                for (x, y) in [(7.5, 10.5), (11.0, 6.5), (16.0, 8.0)] {
                    let c = p(x, y);
                    pen.circle((c.x, c.y), 1.9 * u, color);
                }
            }
            Self::Qr => {
                // Three finder squares at the corners and three modules in the fourth.
                for (x, y) in [(3.5, 3.5), (14.0, 3.5), (3.5, 14.0)] {
                    pen.stroke(
                        &[p(x, y), p(x + 6.5, y), p(x + 6.5, y + 6.5), p(x, y + 6.5)],
                        true,
                        w,
                        color,
                    );
                }
                for (x, y) in [(13.5, 13.5), (18.0, 13.5), (18.0, 18.0)] {
                    pen.convex(
                        &[p(x, y), p(x + 2.5, y), p(x + 2.5, y + 2.5), p(x, y + 2.5)],
                        color,
                    );
                }
            }
            Self::Hourglass => {
                // A bar across the top and the foot, two bulbs meeting at the waist between, and
                // the sand heaped in the lower one.
                pen.stroke(&[p(5.0, 3.5), p(19.0, 3.5)], false, w, color);
                pen.stroke(&[p(5.0, 20.5), p(19.0, 20.5)], false, w, color);
                pen.stroke(
                    &[
                        p(7.0, 3.5),
                        p(7.0, 7.0),
                        p(11.0, 12.0),
                        p(7.0, 17.0),
                        p(7.0, 20.5),
                    ],
                    false,
                    w,
                    color,
                );
                pen.stroke(
                    &[
                        p(17.0, 3.5),
                        p(17.0, 7.0),
                        p(13.0, 12.0),
                        p(17.0, 17.0),
                        p(17.0, 20.5),
                    ],
                    false,
                    w,
                    color,
                );
                pen.convex(&[p(12.0, 15.5), p(16.0, 19.5), p(8.0, 19.5)], color);
            }
            Self::Remote => {
                // The remote's body, a round button near its top, and two small ones under it.
                pen.stroke(
                    &[p(7.5, 2.5), p(16.5, 2.5), p(16.5, 21.5), p(7.5, 21.5)],
                    true,
                    w,
                    color,
                );
                pen.stroke(&g.arc(12.0, 8.0, 2.6, 0.0, 360.0), true, w, color);
                let u = r.w / 24.0;
                for y in [14.0, 17.5] {
                    let c = p(12.0, y);
                    pen.circle((c.x, c.y), 1.2 * u, color);
                }
            }
            _ => unreachable!("{self:?} is drawn as a sm-ui shape"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Glyph; 48] = [
        Glyph::Back,
        Glyph::Parts,
        Glyph::Lanes,
        Glyph::Stage,
        Glyph::Practice,
        Glyph::View,
        Glyph::Settings,
        Glyph::Restart,
        Glyph::Rotate,
        Glyph::Loop,
        Glyph::Search,
        Glyph::Play,
        Glyph::Pause,
        Glyph::Close,
        Glyph::Minus,
        Glyph::Plus,
        Glyph::Star,
        Glyph::StarFilled,
        Glyph::Pin,
        Glyph::Heard,
        Glyph::Off,
        Glyph::Solo,
        Glyph::Timelines,
        Glyph::Every,
        Glyph::Rows,
        Glyph::More,
        Glyph::Narrower,
        Glyph::Wider,
        Glyph::Views,
        Glyph::Expand,
        Glyph::Collapse,
        Glyph::Folder,
        Glyph::File,
        Glyph::Above,
        Glyph::Band,
        Glyph::Rename,
        Glyph::ChevronRight,
        Glyph::ChevronDown,
        Glyph::Bolt,
        Glyph::Menu,
        Glyph::Check,
        Glyph::Arrange,
        Glyph::Chords,
        Glyph::Lyrics,
        Glyph::Colors,
        Glyph::Qr,
        Glyph::Hourglass,
        Glyph::Remote,
    ];

    #[test]
    fn each_meaning_and_its_shape_lead_back_to_each_other() {
        for glyph in ALL {
            if let Some(shape) = glyph.shape() {
                assert_eq!(Glyph::from(shape), glyph, "{shape:?}");
            }
        }
    }

    #[test]
    fn every_picture_draws_something() {
        let r = FRect::new(0.0, 0.0, 24.0, 24.0);
        for glyph in ALL {
            let mut pen = Shapes::default();
            glyph.draw(&mut pen, r, (255, 255, 255));
            assert!(!pen.is_empty(), "{glyph:?}");
        }
    }
}
