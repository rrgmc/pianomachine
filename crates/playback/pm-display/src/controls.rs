//! The control strip: the practice aids as buttons, and a seek bar, in a row under the title, so
//! the mouse reaches what the keys do.
//!
//! The strip is laid out by [`layout`], with no drawing, so a click is found from the same layout
//! that draws it and is tested without a window. Groups that do not fit the window are left off
//! from the end, keeping room for the seek bar.

use pm_locale::Catalog;
use sdl3::pixels::Color;
use sdl3::render::{BlendMode, FRect, WindowCanvas};

use crate::color::Scheme;
use crate::roll_chords::RollChords;
use crate::text::Text;

/// The practice aids as the strip shows them, and where the song is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Controls {
    /// The speed, in percent.
    pub speed: u16,
    /// The player's transpose, in semitones.
    pub transpose: i8,
    /// The loop's A, in microseconds.
    pub loop_a: Option<u64>,
    /// The loop's B, in microseconds.
    pub loop_b: Option<u64>,
    /// Whether the metronome is on.
    pub metronome: bool,
    /// Whether the count-in is on.
    pub count_in: bool,
    /// Whether the lyrics are shown.
    pub lyrics: bool,
    /// Whether falling notes carry their note's name.
    pub names: bool,
    /// Whether every note of a run of one key is named, not only the first.
    pub repeats: bool,
    /// Whether the keyboard fits the section of the song being played, not the whole song.
    pub auto_fit: bool,
    /// The color scheme, its button lit.
    pub scheme: Scheme,
    /// The position, in microseconds.
    pub now_us: u64,
    /// The song's length, in microseconds.
    pub duration_us: u64,
    /// Whether a packaged song's parts are grouped by channel rather than curated, its button
    /// lit; `None` for a loose file, whose parts are already by channel, which has no button.
    pub by_channel: Option<bool>,
    /// How many piano rolls there are.
    pub rolls: u8,
    /// Whether the song is playing: the transport button shows Pause, else Play.
    pub playing: bool,
    /// Whether the chords a song marks are drawn over its lyrics.
    pub chords: bool,
    /// Which chords the piano rolls show, the button saying which and lit unless none.
    pub roll_chords: RollChords,
    /// Whether a line falls across the rolls at every beat.
    pub beat_lines: bool,
    /// Whether the drum lanes are shown whenever the song has drums.
    pub drums_always: bool,
    /// Whether the app plays and hears MIDI instruments, so the strip has the MIDI port lists'
    /// buttons.
    pub midi: bool,
}

/// What a click on the control strip hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlHit {
    /// Play, or pause while playing, as Space.
    PlayPause,
    /// Pause and go back to the start (the loop's A, if set), as Home while paused.
    Stop,
    /// Slower, as `-`.
    Slower,
    /// Faster, as `=`.
    Faster,
    /// A semitone down, as Down.
    TransposeDown,
    /// A semitone up, as Up.
    TransposeUp,
    /// The loop's start here, as `A`.
    LoopA,
    /// The loop's end here, as `B`.
    LoopB,
    /// No loop, as Backspace.
    ClearLoop,
    /// The metronome on or off, as `M`.
    Metronome,
    /// The count-in on or off, as Shift+M.
    CountIn,
    /// The lyrics shown or hidden, as `L`.
    Lyrics,
    /// The note names on the falling notes shown or hidden, as `K`.
    Names,
    /// The names of notes repeating their key shown or hidden, as Shift+K.
    Repeats,
    /// The keyboard fitted to the section being played or to the whole song, as `Z`.
    AutoFit,
    /// This color scheme, as F1 or F2.
    Scheme(Scheme),
    /// The seek bar, at this position in microseconds.
    Seek(u64),
    /// A packaged song's parts by channel or curated, as `C`.
    ByChannel,
    /// One piano roll fewer, as Alt+`-`.
    FewerRolls,
    /// One piano roll more, as Alt+`=`.
    MoreRolls,
    /// Every part to the next piano roll, the last roll's to the first, as Alt+`]`.
    RotateRolls,
    /// The song's views, as `V`.
    Views,
    /// The Settings list, as Ctrl+`,`.
    Settings,
    /// The chords a song marks drawn over its lyrics or not, as the Settings list's line.
    Chords,
    /// The next source of the chords on the piano rolls, as the Settings list's line; a
    /// right-click steps back.
    RollChords,
    /// A line across the rolls at every beat or not, as the Settings list's line.
    BeatLines,
    /// The drum lanes always shown or only with a part with drums, as `D`.
    DrumLanes,
    /// The list of MIDI inputs, as Shift+I.
    MidiIn,
    /// The list of MIDI outputs, as Shift+O.
    MidiOut,
}

/// One thing in the strip: a button, or a value shown between two.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Item {
    pub rect: FRect,
    pub label: String,
    /// What a click does; `None` for a value, which is only shown.
    pub hit: Option<ControlHit>,
    /// Whether a switch is on, drawn lit.
    pub on: bool,
    /// A picture drawn in place of the label, which is then empty.
    pub icon: Option<Icon>,
}

/// A picture on a transport button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Icon {
    /// A triangle pointing right.
    Play,
    /// Two bars.
    Pause,
    /// A square.
    Stop,
}

/// The strip as laid out in a row.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Strip {
    pub items: Vec<Item>,
    /// The seek bar's area, if there is room for one.
    pub seek: Option<FRect>,
}

/// The narrowest seek bar worth drawing, in pixels.
const SEEK_MIN: f32 = 120.0;
/// Room inside a button around its label, each side.
const PAD: f32 = 7.0;
/// Room between buttons of a group.
const GAP: f32 = 3.0;
/// Room between groups.
const GROUP_GAP: f32 = 14.0;

/// One entry of a group: (label, hit, on, icon).
type Entry = (String, Option<ControlHit>, bool, Option<Icon>);

/// The strip's two rows of groups, in order: the first what is heard and where (the transport,
/// speed, transpose, metronome and loop, then the seek bar); the second what the screen shows (the
/// views and settings, the lyrics and note aids, the colors, the parts' grouping, the rolls,
/// the drum lanes, the MIDI port lists, and what the rolls show beyond the notes).
fn groups(words: &Catalog, controls: &Controls) -> [Vec<Vec<Entry>>; 2] {
    let button = |label: &str, hit, on| (label.to_owned(), Some(hit), on, None);
    let pictured = |icon, hit| (String::new(), Some(hit), false, Some(icon));
    let word = |id: &str| words.msg(id).into_owned();
    let value = |label: String| (label, None, false, None);
    let sound = vec![
        // The transport first: playing is what everything else waits on, and a narrow window
        // keeps the first groups.
        vec![
            pictured(
                if controls.playing {
                    Icon::Pause
                } else {
                    Icon::Play
                },
                ControlHit::PlayPause,
            ),
            pictured(Icon::Stop, ControlHit::Stop),
        ],
        vec![
            button("\u{2212}", ControlHit::Slower, false),
            value(
                words
                    .msg_with("controls-speed", &[("percent", controls.speed.into())])
                    .into_owned(),
            ),
            button("+", ControlHit::Faster, false),
        ],
        vec![
            button("\u{2212}", ControlHit::TransposeDown, false),
            value(
                words
                    .msg_with(
                        "controls-transpose",
                        &[("signed", format!("{:+}", controls.transpose).into())],
                    )
                    .into_owned(),
            ),
            button("+", ControlHit::TransposeUp, false),
        ],
        vec![
            button(
                &word("controls-metronome"),
                ControlHit::Metronome,
                controls.metronome,
            ),
            button(
                &word("controls-count-in"),
                ControlHit::CountIn,
                controls.count_in,
            ),
        ],
        // Last, beside the seek bar that shows it.
        vec![
            button("A", ControlHit::LoopA, controls.loop_a.is_some()),
            button("B", ControlHit::LoopB, controls.loop_b.is_some()),
            button(&word("controls-no-loop"), ControlHit::ClearLoop, false),
        ],
    ];
    let sight = vec![
        // First, so a narrow window keeps them: one click puts a view back, and the settings
        // hold what the strip has no room for.
        vec![
            button(&word("controls-views"), ControlHit::Views, false),
            button(&word("controls-settings"), ControlHit::Settings, false),
        ],
        vec![
            button(
                &word("controls-lyrics"),
                ControlHit::Lyrics,
                controls.lyrics,
            ),
            button(
                &word("controls-chords"),
                ControlHit::Chords,
                controls.chords,
            ),
            button(&word("controls-names"), ControlHit::Names, controls.names),
            button(
                &word("controls-repeats"),
                ControlHit::Repeats,
                controls.repeats,
            ),
            button(
                &word("controls-auto-fit"),
                ControlHit::AutoFit,
                controls.auto_fit,
            ),
        ],
        Scheme::ALL
            .iter()
            .map(|&scheme| {
                button(
                    &scheme.label(words),
                    ControlHit::Scheme(scheme),
                    controls.scheme == scheme,
                )
            })
            .collect(),
        controls
            .by_channel
            .map(|on| button(&word("controls-by-channel"), ControlHit::ByChannel, on))
            .into_iter()
            .collect(),
        // After the parts' switches, so a narrow window leaves these off first: Alt+-/= still
        // work, and the rest are in the Settings list.
        vec![
            button("\u{2212}", ControlHit::FewerRolls, false),
            value(
                words
                    .msg_with("controls-rolls", &[("count", controls.rolls.into())])
                    .into_owned(),
            ),
            button("+", ControlHit::MoreRolls, false),
            button(&word("controls-rotate"), ControlHit::RotateRolls, false),
        ],
        vec![button(
            &word("controls-drum-lanes"),
            ControlHit::DrumLanes,
            controls.drums_always,
        )],
        // Shift+I and Shift+O open them too, as do the status line's tags.
        if controls.midi {
            vec![
                button(&word("controls-midi-in"), ControlHit::MidiIn, false),
                button(&word("controls-midi-out"), ControlHit::MidiOut, false),
            ]
        } else {
            Vec::new()
        },
        // Last, still experimental: the Settings list has them too.
        vec![
            button(
                &word(roll_chords_key(controls.roll_chords)),
                ControlHit::RollChords,
                controls.roll_chords != RollChords::Off,
            ),
            button(
                &word("controls-beat-lines"),
                ControlHit::BeatLines,
                controls.beat_lines,
            ),
        ],
    ];
    [sound, sight]
}

/// The catalog key of the roll chords button's label, which says the choice.
fn roll_chords_key(choice: RollChords) -> &'static str {
    match choice {
        RollChords::Off => "controls-roll-chords-off",
        RollChords::Chart => "controls-roll-chords-chart",
        RollChords::Detected => "controls-roll-chords-detected",
        RollChords::Struck => "controls-roll-chords-struck",
    }
}

/// Room between the strip's two rows.
const ROW_GAP: f32 = 4.0;

/// The height of the strip's area for rows `row_h` high: both rows and the gap between.
pub(crate) fn strip_height(row_h: f32) -> f32 {
    2.0 * row_h + ROW_GAP
}

/// Lays the strip out in `area` (pixels, as tall as [`strip_height`] gives), its labels in
/// `text`'s small size: two rows, each with its groups from the left, as many as fit; the first
/// keeps room for the seek bar, which takes the rest of it.
pub(crate) fn layout(text: &Text, words: &Catalog, area: FRect, controls: &Controls) -> Strip {
    let row_h = (area.h - ROW_GAP) / 2.0;
    let [sound, sight] = groups(words, controls);
    let mut items = Vec::new();
    let first = FRect::new(area.x, area.y, area.w, row_h);
    let x = lay_row(text, sound, first, SEEK_MIN, &mut items);
    let right = area.x + area.w;
    let seek = (right - x >= SEEK_MIN).then(|| FRect::new(x, area.y, right - x, row_h));
    let second = FRect::new(area.x, area.y + row_h + ROW_GAP, area.w, row_h);
    lay_row(text, sight, second, 0.0, &mut items);
    Strip { items, seek }
}

/// Lays `groups` out from the left of `row` into `items`, as many as leave `keep` pixels at its
/// right; gives the x where the next would start.
fn lay_row(
    text: &Text,
    groups: Vec<Vec<Entry>>,
    row: FRect,
    keep: f32,
    items: &mut Vec<Item>,
) -> f32 {
    let small = text.small();
    let mut x = row.x;
    let right = row.x + row.w;
    // A loose file's By channel group is empty, as is the MIDI group of an app without it.
    for group in groups.into_iter().filter(|g| !g.is_empty()) {
        let widths: Vec<f32> = group
            .iter()
            .map(|(label, hit, _, icon)| match (icon, hit) {
                (Some(_), _) => icon_button_width(row.h),
                (None, Some(_)) => small.width(label) + 2.0 * PAD,
                (None, None) => small.width(label) + PAD,
            })
            .collect();
        let group_w = widths.iter().sum::<f32>() + GAP * (widths.len() - 1) as f32;
        if x + group_w + GROUP_GAP + keep > right {
            break;
        }
        for ((label, hit, on, icon), w) in group.into_iter().zip(widths) {
            items.push(Item {
                rect: FRect::new(x, row.y, w, row.h),
                label,
                hit,
                on,
                icon,
            });
            x += w + GAP;
        }
        x += GROUP_GAP - GAP;
    }
    x
}

/// A transport button's width in a row `h` pixels high: a little wider than square.
fn icon_button_width(h: f32) -> f32 {
    (h * 1.3).round()
}

impl Strip {
    /// What is at `(x, y)`, if anything.
    pub fn hit(&self, controls: &Controls, x: f32, y: f32) -> Option<ControlHit> {
        let inside = |r: &FRect| (r.x..=r.x + r.w).contains(&x) && (r.y..=r.y + r.h).contains(&y);
        if let Some(seek) = self.seek.filter(inside) {
            return Some(ControlHit::Seek(seek_position(seek, controls, x)));
        }
        self.items
            .iter()
            .find(|item| inside(&item.rect))
            .and_then(|item| item.hit)
    }
}

/// The position at `x` along the seek bar `seek`, clamped to the song.
pub(crate) fn seek_position(seek: FRect, controls: &Controls, x: f32) -> u64 {
    let inner = seek_track(seek);
    let fraction = ((x - inner.x) / inner.w.max(1.0)).clamp(0.0, 1.0);
    (f64::from(fraction) * controls.duration_us as f64) as u64
}

/// The seek bar's track inside its area: thin, centered, with room at the ends for the knob.
fn seek_track(seek: FRect) -> FRect {
    let h = (seek.h * 0.3).max(4.0);
    FRect::new(
        seek.x + 6.0,
        seek.y + (seek.h - h) / 2.0,
        (seek.w - 12.0).max(1.0),
        h,
    )
}

/// Draws the strip.
pub(crate) fn draw(
    canvas: &mut WindowCanvas,
    text: &Text,
    strip: &Strip,
    controls: &Controls,
) -> Result<(), sdl3::Error> {
    let small = text.small();
    canvas.set_blend_mode(BlendMode::Blend);
    for item in &strip.items {
        let (fill, edge, ink) = match (item.hit, item.on) {
            (None, _) => (None, None, Color::RGB(200, 200, 210)),
            (Some(_), false) => (
                Some(Color::RGBA(40, 40, 52, 220)),
                Some(Color::RGB(72, 72, 88)),
                Color::RGB(190, 190, 200),
            ),
            (Some(_), true) => (
                Some(Color::RGBA(96, 80, 32, 230)),
                Some(Color::RGB(255, 220, 120)),
                Color::RGB(255, 220, 120),
            ),
        };
        if let Some(fill) = fill {
            canvas.set_draw_color(fill);
            canvas.fill_rect(item.rect)?;
        }
        if let Some(edge) = edge {
            canvas.set_draw_color(edge);
            canvas.draw_rect(item.rect)?;
        }
        if let Some(icon) = item.icon {
            draw_icon(canvas, icon, item.rect, ink)?;
            continue;
        }
        let x = item.rect.x + (item.rect.w - small.width(&item.label)) / 2.0;
        let y = item.rect.y + (item.rect.h - small.line_height()) / 2.0;
        small.draw(canvas, &item.label, x, y, ink)?;
    }
    if let Some(seek) = strip.seek {
        draw_seek(canvas, seek, controls)?;
    }
    canvas.set_blend_mode(BlendMode::None);
    Ok(())
}

/// Draws `icon` centered in `rect`, in `ink`: filled shapes, a triangle as a stack of rows.
fn draw_icon(
    canvas: &mut WindowCanvas,
    icon: Icon,
    rect: FRect,
    ink: Color,
) -> Result<(), sdl3::Error> {
    let side = (rect.h * 0.55).round().max(4.0);
    let x0 = (rect.x + (rect.w - side) / 2.0).round();
    let y0 = (rect.y + (rect.h - side) / 2.0).round();
    canvas.set_draw_color(ink);
    match icon {
        Icon::Stop => {
            let s = (side * 0.85).round();
            let inset = ((side - s) / 2.0).round();
            canvas.fill_rect(FRect::new(x0 + inset, y0 + inset, s, s))?;
        }
        Icon::Pause => {
            let bar = (side * 0.34).round().max(1.0);
            canvas.fill_rect(FRect::new(x0, y0, bar, side))?;
            canvas.fill_rect(FRect::new(x0 + side - bar, y0, bar, side))?;
        }
        Icon::Play => {
            // Rows a pixel high, each as long as the triangle is wide there; nudged right so it
            // looks centered rather than measures it.
            let x = x0 + (side * 0.1).round();
            let rows = side as u32;
            for i in 0..rows {
                let mid = (i as f32 + 0.5) / side;
                let w = (1.0 - (2.0 * mid - 1.0).abs()) * side * 0.9;
                canvas.fill_rect(FRect::new(x, y0 + i as f32, w.round().max(1.0), 1.0))?;
            }
        }
    }
    Ok(())
}

/// The seek bar: the track, what has played, the loop, and a knob at the position.
fn draw_seek(
    canvas: &mut WindowCanvas,
    seek: FRect,
    controls: &Controls,
) -> Result<(), sdl3::Error> {
    let track = seek_track(seek);
    let x_of = |us: u64| {
        let fraction = if controls.duration_us == 0 {
            0.0
        } else {
            (us as f64 / controls.duration_us as f64).clamp(0.0, 1.0) as f32
        };
        track.x + fraction * track.w
    };
    canvas.set_draw_color(Color::RGB(52, 52, 64));
    canvas.fill_rect(track)?;
    let now = x_of(controls.now_us);
    canvas.set_draw_color(Color::RGB(130, 130, 150));
    canvas.fill_rect(FRect::new(track.x, track.y, now - track.x, track.h))?;
    let amber = Color::RGB(255, 220, 120);
    if let Some(a) = controls.loop_a {
        let b = controls.loop_b.map_or(x_of(a) + 2.0, x_of);
        canvas.set_draw_color(Color::RGBA(255, 220, 120, 90));
        canvas.fill_rect(FRect::new(x_of(a), seek.y + 3.0, b - x_of(a), seek.h - 6.0))?;
        canvas.set_draw_color(amber);
        for x in [Some(x_of(a)), controls.loop_b.map(x_of)]
            .into_iter()
            .flatten()
        {
            canvas.fill_rect(FRect::new(x - 1.0, seek.y + 2.0, 2.0, seek.h - 4.0))?;
        }
    }
    canvas.set_draw_color(Color::RGB(235, 235, 240));
    canvas.fill_rect(FRect::new(now - 3.0, seek.y + 2.0, 6.0, seek.h - 4.0))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn english() -> &'static Catalog {
        crate::words::messages(pm_locale::Locale::English)
    }

    fn controls() -> Controls {
        Controls {
            speed: 100,
            count_in: true,
            duration_us: 100_000_000,
            ..Controls::default()
        }
    }

    fn center(r: FRect) -> (f32, f32) {
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    }

    /// The strip's area, from y 50, for rows 20 pixels high in a window `width` wide.
    fn area(width: f32) -> FRect {
        FRect::new(8.0, 50.0, width - 16.0, strip_height(20.0))
    }

    /// The hits of the items in the row starting at `y`.
    fn row_hits(strip: &Strip, y: f32) -> Vec<Option<ControlHit>> {
        strip
            .items
            .iter()
            .filter(|i| i.rect.y == y)
            .map(|i| i.hit)
            .collect()
    }

    #[test]
    fn a_click_finds_the_button_under_it() {
        let text = Text::debug();
        let controls = controls();
        let strip = layout(&text, english(), area(1280.0), &controls);
        let hits: Vec<ControlHit> = strip.items.iter().filter_map(|i| i.hit).collect();
        assert_eq!(hits.len(), 26, "every button fits a common window");
        assert!(
            !hits.contains(&ControlHit::ByChannel),
            "a loose file has none"
        );
        assert!(
            !hits.contains(&ControlHit::MidiIn),
            "an app without MIDI has no port lists"
        );
        for item in &strip.items {
            let (x, y) = center(item.rect);
            assert_eq!(strip.hit(&controls, x, y), item.hit, "{}", item.label);
        }
        assert_eq!(strip.hit(&controls, 4.0, 60.0), None, "left of the strip");
        assert_eq!(strip.hit(&controls, 20.0, 72.0), None, "between the rows");
        assert_eq!(strip.hit(&controls, 20.0, 100.0), None, "below them");
        let on: Vec<&str> = strip
            .items
            .iter()
            .filter(|i| i.on)
            .map(|i| i.label.as_str())
            .collect();
        assert_eq!(on, ["Count-in", "Pitch"], "the scheme's button is lit");
    }

    #[test]
    fn the_first_row_is_the_sound_and_the_second_the_screen() {
        let text = Text::debug();
        let controls = Controls {
            by_channel: Some(false),
            midi: true,
            ..controls()
        };
        let strip = layout(&text, english(), area(1280.0), &controls);
        let hit = Some;
        assert_eq!(
            row_hits(&strip, 50.0),
            [
                hit(ControlHit::PlayPause),
                hit(ControlHit::Stop),
                hit(ControlHit::Slower),
                None,
                hit(ControlHit::Faster),
                hit(ControlHit::TransposeDown),
                None,
                hit(ControlHit::TransposeUp),
                hit(ControlHit::Metronome),
                hit(ControlHit::CountIn),
                hit(ControlHit::LoopA),
                hit(ControlHit::LoopB),
                hit(ControlHit::ClearLoop),
            ]
        );
        let seek = strip.seek.expect("the seek bar ends the first row");
        assert_eq!(seek.y, 50.0);
        assert_eq!(
            row_hits(&strip, 74.0),
            [
                hit(ControlHit::Views),
                hit(ControlHit::Settings),
                hit(ControlHit::Lyrics),
                hit(ControlHit::Chords),
                hit(ControlHit::Names),
                hit(ControlHit::Repeats),
                hit(ControlHit::AutoFit),
                hit(ControlHit::Scheme(Scheme::PitchClass)),
                hit(ControlHit::Scheme(Scheme::Part)),
                hit(ControlHit::ByChannel),
                hit(ControlHit::FewerRolls),
                None,
                hit(ControlHit::MoreRolls),
                hit(ControlHit::RotateRolls),
                hit(ControlHit::DrumLanes),
                hit(ControlHit::MidiIn),
                hit(ControlHit::MidiOut),
            ],
            "a packaged song's By channel and the MIDI lists fit a common window, before              what is experimental"
        );
        let wide = layout(&text, english(), area(1600.0), &controls);
        assert_eq!(
            row_hits(&wide, 74.0)[17..],
            [hit(ControlHit::RollChords), hit(ControlHit::BeatLines)],
            "and then what is experimental"
        );
    }

    #[test]
    fn the_transport_shows_pause_while_playing_and_play_while_not() {
        let text = Text::debug();
        let icons = |playing| {
            let controls = Controls {
                playing,
                ..controls()
            };
            let strip = layout(&text, english(), area(1280.0), &controls);
            strip.items[..2]
                .iter()
                .map(|i| (i.icon, i.label.clone()))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            icons(false),
            [
                (Some(Icon::Play), String::new()),
                (Some(Icon::Stop), String::new())
            ]
        );
        assert_eq!(icons(true)[0].0, Some(Icon::Pause));
    }

    #[test]
    fn the_roll_chords_button_says_the_choice_and_is_lit_unless_none() {
        let text = Text::debug();
        let button = |roll_chords| {
            let controls = Controls {
                roll_chords,
                ..controls()
            };
            let strip = layout(&text, english(), area(1280.0), &controls);
            let item = strip
                .items
                .into_iter()
                .find(|i| i.hit == Some(ControlHit::RollChords))
                .expect("the roll chords button");
            (item.label, item.on)
        };
        assert_eq!(button(RollChords::Off), ("Roll chords".into(), false));
        assert_eq!(button(RollChords::Chart), ("Chart chords".into(), true));
        assert_eq!(button(RollChords::Struck), ("Struck chords".into(), true));
    }

    #[test]
    fn the_seek_bar_maps_its_width_onto_the_song() {
        let text = Text::debug();
        let controls = controls();
        let strip = layout(&text, english(), area(1280.0), &controls);
        let seek = strip.seek.expect("seek bar");
        let track = seek_track(seek);
        assert_eq!(
            strip.hit(&controls, track.x + track.w / 2.0, 60.0),
            Some(ControlHit::Seek(50_000_000))
        );
        assert!(
            !matches!(
                strip.hit(&controls, track.x + track.w / 2.0, 84.0),
                Some(ControlHit::Seek(_))
            ),
            "not under it, on the second row"
        );
        assert_eq!(
            seek_position(seek, &controls, -100.0),
            0,
            "clamped at the start"
        );
        assert_eq!(
            seek_position(seek, &controls, 10_000.0),
            100_000_000,
            "and at the end"
        );
    }

    #[test]
    fn a_narrow_window_leaves_groups_off_but_keeps_the_seek_bar() {
        let text = Text::debug();
        let controls = controls();
        let strip = layout(&text, english(), area(500.0), &controls);
        let seek = strip.seek.expect("seek bar");
        assert!(seek.w >= SEEK_MIN, "{seek:?}");
        let first = row_hits(&strip, 50.0);
        assert!(first.len() < 13, "{first:?}");
        assert_eq!(
            first[..2],
            [Some(ControlHit::PlayPause), Some(ControlHit::Stop)],
            "the transport first"
        );
        let second = row_hits(&strip, 74.0);
        assert_eq!(
            second[..2],
            [Some(ControlHit::Views), Some(ControlHit::Settings)],
            "the views and the settings first"
        );
        assert!(
            !second.contains(&Some(ControlHit::RotateRolls)),
            "the rolls left off"
        );
        for item in &strip.items {
            assert!(item.rect.x + item.rect.w <= 492.0, "{item:?}");
            if item.rect.y == 50.0 {
                assert!(item.rect.x + item.rect.w <= seek.x, "{item:?}");
            }
        }
    }
}
