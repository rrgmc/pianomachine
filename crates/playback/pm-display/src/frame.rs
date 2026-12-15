//! The song screen's frame: a title row at the top, a bar along the bottom, and between them the
//! stage, where the notes fall, with a panel beside it.
//!
//! - **The title row**: ‹ Songs, the song's title and artist, the MIDI ports' state, Show every
//!   part, and the five panel buttons (Lanes, Parts, Practice, View, Settings), pictures only on a
//!   touch screen or where a narrow window has no room for their words.
//! - **The bottom bar**: back to the start, play and pause, the time, the seek bar with the loop
//!   on it, the loop button and the speed, which opens Practice; on a device, the battery at the
//!   right end.
//! - **Notices** lie at the top of the stage, each in the person's words with buttons to act on
//!   it.
//!
//! [`SongFrame::new`] lays it all out with no drawing, so a click is found from the same layout
//! that draws it ([`SongFrame::hit`]). The stage it leaves is where [`crate::Screen`] draws.

use sdl3::render::{FRect, WindowCanvas};
use sm_locale::Catalog;

use crate::battery::{self, Battery};
use crate::color::Rgb;
use crate::parts_band::BandShape;
use crate::text::Text;
use crate::ui::{self, Align, Glyph, Kind, Layer, Scale, Size, Style, theme};

/// The panels that open at the side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelId {
    /// The lanes: where a song is played, each lane's parts and switches.
    Lanes,
    /// The parts: the song's configuration, each part's own switches.
    Parts,
    /// The practice aids: speed, transpose, metronome, count-in, the loop.
    Practice,
    /// What the screen shows.
    View,
    /// The app's settings.
    Settings,
}

impl PanelId {
    /// Every panel, in the order of their buttons.
    pub const ALL: [Self; 5] = [
        Self::Lanes,
        Self::Parts,
        Self::Practice,
        Self::View,
        Self::Settings,
    ];

    /// The panel's name, its button's label and its header's title.
    #[must_use]
    pub fn name(self, words: &Catalog) -> String {
        words
            .msg(match self {
                Self::Parts => "frame-parts",
                Self::Lanes => "frame-lanes",
                Self::Practice => "frame-practice",
                Self::View => "frame-view",
                Self::Settings => "frame-settings",
            })
            .into_owned()
    }

    /// The picture on its button.
    #[must_use]
    pub fn glyph(self) -> Glyph {
        match self {
            Self::Parts => Glyph::Parts,
            Self::Lanes => Glyph::Lanes,
            Self::Practice => Glyph::Practice,
            Self::View => Glyph::View,
            Self::Settings => Glyph::Settings,
        }
    }
}

/// What a click on the frame hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameHit {
    /// ‹ Songs: back to the song list, as Esc.
    Back,
    /// A panel's button: open it, or close it when open.
    Panel(PanelId),
    /// Views, on a television's title row: the song's saved views, to put one back
    /// ([`FrameView::views`]).
    Views,
    /// The admin page's QR card, left of the rule when the home network is listened to
    /// ([`FrameView::page`]).
    Page,
    /// All parts, left of the rule (F1): `true` turns it on, the whole song in place of the
    /// Stage; `false` turns it off.
    Every(bool),
    /// The parts band's button, after All parts (F2): shows or hides [the parts
    /// band](crate::parts_band) over the Stage.
    Band,
    /// One of the MIDI ports' tags in the title row, by its index.
    Midi(usize),
    /// The star after Songs: star the song, or take its star away.
    Favorite,
    /// Back to the start (the loop's start, if set), as Home.
    Restart,
    /// Play, or pause while playing, as Space.
    PlayPause,
    /// The seek bar: [`SongFrame::seek_at`] gives the place.
    Seek,
    /// The loop button: start the loop here, end it here, or take it away.
    Loop,
    /// The speed: opens Practice.
    Speed,
    /// A notice's button: the notice, and the button, by their indexes.
    Notice(usize, usize),
}

/// Where the song is and how it plays, as the bottom bar shows it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Transport {
    /// Whether it is playing: the main button shows Pause, else Play.
    pub playing: bool,
    /// The position, in microseconds.
    pub now_us: u64,
    /// The song's length, in microseconds.
    pub duration_us: u64,
    /// The loop's start, in microseconds.
    pub loop_a: Option<u64>,
    /// The loop's end, in microseconds.
    pub loop_b: Option<u64>,
    /// The speed, in percent.
    pub speed: u16,
}

/// A notice over the top of the stage: what happened, in the person's words, and what can be done
/// about it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Notice {
    /// What it says.
    pub text: String,
    /// Its buttons' labels; a click on one is [`FrameHit::Notice`].
    pub actions: Vec<String>,
    /// Whether it tells of a problem: drawn in the problem's color.
    pub problem: bool,
}

/// What the frame shows.
#[derive(Debug, Clone, Default)]
pub struct FrameView<'a> {
    /// The song's title.
    pub title: &'a str,
    /// Its artist, under the title.
    pub artist: Option<&'a str>,
    /// Whether the song is starred; `None` for one that cannot be, a file opened on its own.
    pub favorite: Option<bool>,
    /// The MIDI ports' tags, each with whether a click on it lists ports: empty without MIDI.
    pub midi: &'a [(String, bool)],
    /// Whether a MIDI port is open: its light is green.
    pub midi_connected: bool,
    /// The panel open, its button lit.
    pub panel: Option<PanelId>,
    /// Whether the title row has a Views button, left of the rule before the panels: on a
    /// television, whose remote reaches the song's saved views there.
    pub views: bool,
    /// Whether the title row has the admin page's QR button, left of the rule before the panels:
    /// whenever the home network is listened to.
    pub page: bool,
    /// Whether All parts is shown instead of the Stage, the selected lanes: its button lit, and
    /// the stage edged in the accent while it is on.
    pub every: bool,
    /// Whether the stage holds every part while [`FrameView::every`] is on, and is edged in the
    /// accent so the whole song never passes for the Stage: the app's own. A remote's stage keeps
    /// its lanes whatever the app it controls shows, and is not edged.
    pub every_edge: bool,
    /// Whether [the parts band](crate::parts_band) shows over the Stage: its button lit.
    pub band: bool,
    /// Where the song is.
    pub transport: Transport,
    /// The notices, top first.
    pub notices: &'a [Notice],
    /// The language of the frame's own words.
    pub locale: sm_locale::Locale,
    /// Points to pixels, and whether the screen is touched.
    pub scale: Scale,
    /// The panel at the side, when one is open: its width in pixels, taken from the stage.
    pub side: Option<f32>,
    /// The device's battery, at the bottom bar's right end; `None` on a computer.
    pub battery: Option<Battery>,
    /// Combined timeline of the parts on the lanes, drawn under the seek bar; `None` when hidden.
    pub seek_timeline: Option<&'a [f32]>,
    /// On a compact screen, the room to lay out in, in pixels (the window less its safe area):
    /// no title row, and the compact bar at the foot, the folding menu's button at its left end
    /// ([`SongFrame::new`]). `None` lays out the whole frame.
    pub compact: Option<FRect>,
    /// On a compact screen, the height in pixels of the lyrics' strip kept at the foot, over the
    /// bar or beside it ([`SongFrame::lyrics`]); `None` keeps none, as when the lyrics are off or
    /// sit at the top, in the screen's own row.
    pub lyrics_foot: Option<f32>,
    /// How many parts [the parts band](crate::parts_band) has rows for, across the top of the
    /// stage; `None` shows no band. A compact screen never shows one.
    pub parts_band: Option<usize>,
}

/// The frame laid out.
#[derive(Debug, Clone)]
pub struct SongFrame {
    /// The title row, the bottom bar and their widgets.
    pub layer: Layer<FrameHit>,
    /// The notices, drawn over the stage.
    pub notices: Layer<FrameHit>,
    /// Where the notes fall: between the bars, less a panel beside it.
    pub stage: FRect,
    /// Between the bars, the whole width: a panel lies at its right.
    pub body: FRect,
    /// The folding menu's button at the bar's left end, on a compact screen
    /// ([`FrameView::compact`]); the menu ([`crate::menu`]) draws it and finds its clicks.
    pub menu_button: Option<FRect>,
    /// Where a press takes the menu's button: the bar's whole height under it, to the window's
    /// foot, and halfway to play. A thumb lands low, and the button is smaller than the bar.
    pub menu_reach: Option<FRect>,
    /// The lyrics' strip at the foot of a compact screen ([`FrameView::lyrics_foot`]): beside
    /// the bar in landscape when it is no taller than the bar, else across the room over it, the
    /// stage ending above it. The app draws the lyrics in it.
    pub lyrics: Option<FRect>,
    /// [The parts band](crate::parts_band) across the top of the stage, which ends under it,
    /// and how its rows stand: see [`FrameView::parts_band`].
    pub parts_band: Option<(FRect, BandShape)>,
    /// The seek bar's track, for [`SongFrame::seek_at`].
    seek: FRect,
    /// The song's length, in microseconds.
    duration_us: u64,
}

/// `us` as m:ss.
#[must_use]
pub fn clock(us: u64) -> String {
    let s = us / 1_000_000;
    format!("{}:{:02}", s / 60, s % 60)
}

/// `color` laid over `under` at `alpha`, from 0 to 1.
fn over(color: Rgb, under: Rgb, alpha: f32) -> Rgb {
    let mix = |a: u8, b: u8| (f32::from(a) * alpha + f32::from(b) * (1.0 - alpha)).round() as u8;
    (
        mix(color.0, under.0),
        mix(color.1, under.1),
        mix(color.2, under.2),
    )
}

impl SongFrame {
    /// The title row's height, in pixels.
    #[must_use]
    pub fn title_h(scale: Scale) -> f32 {
        scale.target() + scale.pt(16.0)
    }

    /// The bottom bar's height, in pixels.
    #[must_use]
    pub fn bar_h(scale: Scale) -> f32 {
        Self::play_side(scale) + scale.pt(16.0)
    }

    /// The side of the play button, in pixels.
    fn play_side(scale: Scale) -> f32 {
        scale.pt(if scale.is_touch() { 56.0 } else { 48.0 })
    }

    /// How many timeline bars fit across the seek bar in a window `width` pixels wide at `scale`:
    /// one bar per logical point (at least 1.5 physical pixels so no bar rounds away), adapting to
    /// both tablets and wide desktop monitors.
    #[must_use]
    pub fn seek_timeline_bins(width: f32, scale: Scale) -> usize {
        let seek_w = (width - scale.pt(380.0)).max(scale.pt(96.0));
        let bar_px = scale.pt(1.0).max(1.5);
        ((seek_w / bar_px).floor() as usize).clamp(96, 2048)
    }

    /// The least room the title row needs, in pixels, at `scale`: ‹ Songs and
    /// the star as pictures, a word or two of the title, both sides of the view switch as pictures,
    /// the rule and the five panel buttons as pictures, as [`SongFrame::new`] lays them out. A
    /// narrower window can only squeeze it, so the app lays itself out compact there
    /// (`pm_machine_core::compact`).
    #[must_use]
    pub fn least_width(text: &Text, scale: Scale) -> f32 {
        let s = scale;
        let (pad, gap, t) = (s.pt(12.0), s.gap(), s.target());
        let panels: f32 = PanelId::ALL
            .iter()
            .map(|id| ui::button_width(text, s, "", Some(id.glyph())) + s.pt(4.0))
            .sum();
        let separator_w = gap * 2.0 + s.pt(1.0);
        // All parts alone: the band's button gives way first.
        let toggles_w = ui::button_width(text, s, "", Some(Glyph::Every)) + s.pt(4.0);
        let back_w = ui::button_width(text, s, "", Some(Glyph::Back));
        pad + back_w
            + gap * 2.0
            + t
            + s.pt(Self::SQUEEZED_TITLE_PT)
            + gap
            + toggles_w
            + separator_w
            + s.pt(4.0)
            + panels
            + pad
    }

    /// The room All parts' and the band's buttons take, each followed by a little room: with
    /// `words` (All parts', the band's), or as pictures alone.
    fn toggles_width(text: &Text, s: Scale, words: Option<(&str, &str)>) -> f32 {
        let (every, band) = words.unwrap_or(("", ""));
        ui::button_width(text, s, every, Some(Glyph::Every))
            + ui::button_width(text, s, band, Some(Glyph::Band))
            + 2.0 * s.pt(4.0)
    }

    /// The least room the song's title keeps on the title row, in points, before All parts'
    /// and the band's buttons give up their words.
    const LEAST_TITLE_PT: f32 = 160.0;

    /// The room the song's title keeps in the narrowest title row, in points: a word or two of
    /// it, cut short ([`SongFrame::least_width`]).
    const SQUEEZED_TITLE_PT: f32 = 96.0;

    /// Lays out the frame of a window `size` (width, height) in pixels, its text in `text`.
    #[must_use]
    pub fn new(text: &Text, view: &FrameView, size: (f32, f32)) -> Self {
        if let Some(room) = view.compact {
            return Self::compact(text, view, size, room);
        }
        let s = view.scale;
        let words = crate::words::messages(view.locale);
        let (width, height) = size;
        let mut layer = Layer::new(s, crate::ui::THEME);
        let title_h = Self::title_h(s);
        let bar_h = Self::bar_h(s);
        let pad = s.pt(12.0);
        let gap = s.gap();
        let t = s.target();

        // The title row.
        layer.fill(FRect::new(0.0, 0.0, width, title_h), theme::PANEL, 0.0);
        layer.fill(
            FRect::new(0.0, title_h - s.pt(1.0), width, s.pt(1.0)),
            theme::LINE,
            0.0,
        );
        let y = (title_h - t) / 2.0;
        let songs = words.msg("frame-songs");
        let favorite_w = view.favorite.map_or(0.0, |_| t);
        // What the buttons on the right take, with or without the panels' words, the view switch
        // its pictures alone: where a narrow window has no room for the words, the panel buttons
        // are pictures alone, as on a touch screen, and narrower still ‹ Songs loses its word too,
        // so nothing on the row lies over anything else.
        // The rule between All parts' and the band's buttons and the panel buttons: they change
        // the Stage in place, where the buttons right of the rule open panels.
        let separator_w = gap * 2.0 + s.pt(1.0);
        let views_words = words.msg("frame-views");
        let views_w = if view.views {
            ui::button_width(text, s, &views_words, Some(Glyph::Views)) + s.pt(4.0)
        } else {
            0.0
        };
        let page_w = if view.page {
            ui::button_width(text, s, "", Some(Glyph::Qr)) + s.pt(4.0)
        } else {
            0.0
        };
        let names: Vec<String> = PanelId::ALL.iter().map(|id| id.name(words)).collect();
        let mut pictures_w = Self::toggles_width(text, s, None);
        let panels_w = |worded: bool| -> f32 {
            let panels: f32 = PanelId::ALL
                .iter()
                .zip(&names)
                .map(|(id, name)| {
                    let label = if worded { name.as_str() } else { "" };
                    ui::button_width(text, s, label, Some(id.glyph())) + s.pt(4.0)
                })
                .sum();
            panels + separator_w + s.pt(4.0) + views_w + page_w
        };
        let left_w = |back_label: &str| {
            pad + ui::button_width(text, s, back_label, Some(Glyph::Back)) + gap * 2.0 + favorite_w
        };
        // The narrowest window has no room for both pictures: there the band's button gives way
        // (F2 still shows or hides the band), and All parts stays.
        let band_button = width - pad - panels_w(false) - pictures_w
            >= left_w("") + s.pt(Self::SQUEEZED_TITLE_PT);
        if !band_button {
            pictures_w -= ui::button_width(text, s, "", Some(Glyph::Band)) + s.pt(4.0);
        }
        let right_w = |worded: bool| panels_w(worded) + pictures_w;
        let panel_words = !s.is_touch() && width - pad - right_w(true) >= left_w(&songs);
        let back_label = if panel_words || width - pad - right_w(false) >= left_w(&songs) {
            songs.as_ref()
        } else {
            ""
        };
        let back_w = ui::button_width(text, s, back_label, Some(Glyph::Back));
        layer.button(
            FRect::new(pad, y, back_w, t),
            (back_label, Some(Glyph::Back)),
            Style::Plain,
            false,
            FrameHit::Back,
        );
        // The panel buttons from the right.
        let mut right = width - pad;
        for (id, name) in PanelId::ALL.iter().zip(&names).rev() {
            let label = if panel_words { name.as_str() } else { "" };
            let w = ui::button_width(text, s, label, Some(id.glyph()));
            right -= w;
            layer.button(
                FRect::new(right, y, w, t),
                (label, Some(id.glyph())),
                Style::PlainAccent,
                view.panel == Some(*id),
                FrameHit::Panel(*id),
            );
            right -= s.pt(4.0);
        }
        // A rule left of Parts: the view switch changes the lanes in place, where the buttons right
        // of the rule open panels.
        right -= gap + s.pt(1.0);
        layer.fill(
            FRect::new(right, y + t * 0.25, s.pt(1.0), t * 0.5),
            theme::DIM,
            0.0,
        );
        right -= gap;
        // The admin page's QR card, whenever the home network is listened to: left of the rule,
        // as it opens a card rather than a panel.
        if view.page {
            let w = page_w - s.pt(4.0);
            right -= w;
            layer.button(
                FRect::new(right, y, w, t),
                ("", Some(Glyph::Qr)),
                Style::PlainAccent,
                false,
                FrameHit::Page,
            );
            right -= s.pt(4.0);
        }
        // Views, on a television: left of the rule, as it opens a list rather than a panel.
        if view.views {
            let w = views_w - s.pt(4.0);
            right -= w;
            layer.button(
                FRect::new(right, y, w, t),
                (views_words.as_ref(), Some(Glyph::Views)),
                Style::PlainAccent,
                false,
                FrameHit::Views,
            );
            right -= s.pt(4.0);
        }
        // The band and All parts, left of the rule, each a button lit while it is on, in the order
        // of F1 and F2, with Lanes' F3 after them. With their words and pictures wherever the
        // title keeps its room, even where the panel buttons are pictures alone (a touch screen, a
        // narrow window); then All parts with its words and the band its picture; then both
        // pictures alone.
        let every_words = words.msg("frame-every");
        let band_words = words.msg("frame-band");
        let title_left = pad + back_w + gap * 2.0 + favorite_w;
        let (every_label, band_label) = [
            (every_words.as_ref(), band_words.as_ref()),
            (every_words.as_ref(), ""),
        ]
        .into_iter()
        .find(|&(every, band)| {
            let w = Self::toggles_width(text, s, Some((every, band)));
            right - w > title_left + s.pt(Self::LEAST_TITLE_PT)
        })
        .unwrap_or(("", ""));
        // From the right: All parts by the rule, the band's button left of it.
        for (label, glyph, on, hit) in [
            (
                every_label,
                Glyph::Every,
                view.every,
                FrameHit::Every(!view.every),
            ),
            (band_label, Glyph::Band, view.band, FrameHit::Band),
        ] {
            if hit == FrameHit::Band && !band_button {
                continue;
            }
            let w = ui::button_width(text, s, label, Some(glyph));
            right -= w;
            layer.button(
                FRect::new(right, y, w, t),
                (label, Some(glyph)),
                Style::PlainAccent,
                on,
                hit,
            );
            right -= s.pt(4.0);
        }
        // The MIDI ports' tags, left of the panel buttons, as long as the title keeps some room.
        let small = text.small();
        let mut title_x = pad + back_w + gap * 2.0;
        if let Some(favorite) = view.favorite {
            let glyph = if favorite {
                Glyph::StarFilled
            } else {
                Glyph::Star
            };
            layer.button(
                FRect::new(title_x - gap, y, t, t),
                ("", Some(glyph)),
                Style::PlainAccent,
                favorite,
                FrameHit::Favorite,
            );
            title_x += t;
        }
        // The tags come after the title and the artist: they take only the room those leave
        // whole, cut short or dropped before either is.
        let title_need = text
            .width(view.title)
            .max(view.artist.map_or(0.0, |a| small.width(a)))
            .max(s.pt(Self::LEAST_TITLE_PT));
        if !view.midi.is_empty() {
            right -= gap;
            let dot = s.pt(8.0);
            let tag_pad = s.pt(16.0);
            let room = right - (title_x + title_need + gap) - dot - gap;
            // Where they all do not fit, the last tags go first; the first, the output, which
            // opens the list of ports, stays, cut short, while it keeps a few letters.
            let mut tags: Vec<(f32, String, bool)> = view
                .midi
                .iter()
                .map(|(tag, clickable)| (small.width(tag) + tag_pad, tag.clone(), *clickable))
                .collect();
            while tags.len() > 1 && tags.iter().map(|t| t.0).sum::<f32>() > room {
                tags.pop();
            }
            if let Some(first) = tags.first_mut()
                && first.0 > room
            {
                first.1 = ui::fit(small, &first.1, room - tag_pad);
                first.0 = small.width(&first.1) + tag_pad;
            }
            let fits = tags
                .first()
                .is_some_and(|t| t.0 <= room && t.0 >= s.pt(56.0));
            let total: f32 = tags.iter().map(|t| t.0).sum::<f32>() + dot + gap;
            if fits {
                let mut x = right - total;
                let light = if view.midi_connected {
                    theme::CONNECTED
                } else {
                    theme::DIM
                };
                layer.push(
                    FRect::new(x, title_h / 2.0 - dot / 2.0, dot, dot),
                    Kind::Dot { color: light },
                    None,
                );
                x += dot + gap / 2.0;
                for (i, (w, tag, clickable)) in tags.into_iter().enumerate() {
                    let rect = FRect::new(x, y, w, t);
                    if clickable {
                        layer.button(rect, (&tag, None), Style::Plain, false, FrameHit::Midi(i));
                    } else {
                        layer.label(rect, &tag, Size::Small, theme::DIM, Align::Center);
                    }
                    x += w;
                }
                right -= total;
            }
        }
        // The title and the artist, in what is left.
        let title_w = (right - gap - title_x).max(0.0);
        let large_h = text.line_height();
        let lines_h = large_h + view.artist.map_or(0.0, |_| small.line_height());
        let top = (title_h - lines_h) / 2.0;
        layer.label(
            FRect::new(title_x, top, title_w, large_h),
            view.title,
            Size::Large,
            theme::INK,
            Align::Left,
        );
        if let Some(artist) = view.artist {
            layer.label(
                FRect::new(title_x, top + large_h, title_w, small.line_height()),
                artist,
                Size::Small,
                theme::DIM,
                Align::Left,
            );
        }

        // The bottom bar.
        let bar_y = height - bar_h;
        layer.fill(FRect::new(0.0, bar_y, width, bar_h), theme::PANEL, 0.0);
        layer.fill(FRect::new(0.0, bar_y, width, s.pt(1.0)), theme::LINE, 0.0);
        let bar = BarView {
            transport: view.transport,
            restart: true,
            practice: true,
            battery: view.battery,
            seek_timeline: view.seek_timeline,
        };
        let seek = Bar::lay_out(
            &mut layer,
            text,
            words,
            &bar,
            FRect::new(pad + s.pt(4.0), bar_y, width - 2.0 * pad - s.pt(4.0), bar_h),
        );

        let body = FRect::new(0.0, title_h, width, (bar_y - title_h).max(1.0));
        let stage = match view.side {
            Some(w) => FRect::new(body.x, body.y, (body.w - w).max(1.0), body.h),
            None => body,
        };
        // The parts band takes its rows off the top of the stage, which ends under it.
        let parts_band = view.parts_band.and_then(|count| {
            let shape = BandShape::of(count, (stage.w, stage.h), text.small().line_height(), s)?;
            let h = shape.height().min(stage.h - 1.0).max(0.0).round();
            Some((FRect::new(stage.x, stage.y, stage.w, h), shape))
        });
        let stage = match parts_band {
            Some((band, _)) => FRect::new(stage.x, stage.y + band.h, stage.w, stage.h - band.h),
            None => stage,
        };

        Self {
            parts_band,
            ..Self::finish(text, view, layer, (stage, body, None), seek.seek)
        }
    }

    /// Lays out the frame of a compact screen, `size` pixels, in `room` ([`FrameView::compact`]):
    /// no title row; the bar at the foot of the room, its background to the window's edges, the
    /// folding menu's button at its left end, and play, the time and the seek bar after it. Its
    /// stage is the room over the bar, with no panel beside it: a compact screen's panels are
    /// sheets over the notes. A strip of lyrics at the foot ([`FrameView::lyrics_foot`]): in
    /// landscape, one no taller than the bar takes the bar's right part, the bar keeping 45% of the
    /// room (320 points at least); else it lies across the room over the bar, and the stage ends
    /// above it.
    fn compact(text: &Text, view: &FrameView, size: (f32, f32), room: FRect) -> Self {
        let s = view.scale;
        let words = crate::words::messages(view.locale);
        let (width, height) = size;
        let mut layer = Layer::new(s, crate::ui::THEME);
        let bar_h = Self::bar_h(s);
        let pad = s.pt(8.0);
        let t = s.target();
        let bar_y = room.y + room.h - bar_h;
        layer.fill(
            FRect::new(0.0, bar_y, width, (height - bar_y).max(bar_h)),
            theme::PANEL,
            0.0,
        );
        layer.fill(FRect::new(0.0, bar_y, width, s.pt(1.0)), theme::LINE, 0.0);
        let menu_button = FRect::new(room.x + pad, bar_y + (bar_h - t) / 2.0, t, t);
        let start = menu_button.x + t + s.gap() * 1.5;
        let beside = view
            .lyrics_foot
            .is_some_and(|h| room.w > room.h && h <= bar_h);
        let bar_w = if beside {
            (room.w * 0.45).max(s.pt(320.0)).min(room.w)
        } else {
            room.w
        };
        let lyrics = view.lyrics_foot.map(|h| {
            if beside {
                FRect::new(
                    room.x + bar_w,
                    bar_y + (bar_h - h) / 2.0,
                    (room.w - bar_w).max(1.0),
                    h,
                )
            } else {
                FRect::new(room.x, bar_y - h, room.w, h)
            }
        });
        let bar = BarView {
            transport: view.transport,
            restart: false,
            practice: false,
            battery: view.battery,
            seek_timeline: view.seek_timeline,
        };
        let seek = Bar::lay_out(
            &mut layer,
            text,
            words,
            &bar,
            FRect::new(start, bar_y, (room.x + bar_w - pad - start).max(1.0), bar_h),
        );
        let body = FRect::new(room.x, room.y, room.w, (bar_y - room.y).max(1.0));
        let stage = match lyrics {
            Some(strip) if !beside => {
                FRect::new(body.x, body.y, body.w, (strip.y - body.y).max(1.0))
            }
            _ => body,
        };
        let menu_reach = FRect::new(
            0.0,
            bar_y,
            start - s.gap() * 0.75,
            (height - bar_y).max(bar_h),
        );
        Self {
            lyrics,
            menu_reach: Some(menu_reach),
            ..Self::finish(
                text,
                view,
                layer,
                (stage, body, Some(menu_button)),
                seek.seek,
            )
        }
    }

    /// The rest of the frame, the same whole or compact: All parts' edge round the stage, and the
    /// notices at its top.
    fn finish(
        text: &Text,
        view: &FrameView,
        mut layer: Layer<FrameHit>,
        (stage, body, menu_button): (FRect, FRect, Option<FRect>),
        seek: FRect,
    ) -> Self {
        let s = view.scale;
        let gap = s.gap();
        let t = s.target();
        let small = text.small();
        // All parts edges the stage in the accent, so the whole song never passes for the Stage.
        if view.every && view.every_edge {
            let edge = s.pt(2.0);
            for rect in [
                FRect::new(stage.x, stage.y, stage.w, edge),
                FRect::new(stage.x, stage.y + stage.h - edge, stage.w, edge),
                FRect::new(stage.x, stage.y, edge, stage.h),
                FRect::new(stage.x + stage.w - edge, stage.y, edge, stage.h),
            ] {
                layer.fill(rect, theme::ACCENT, 0.0);
            }
        }

        // The notices, at the top of the stage, centered on it.
        let mut notices = Layer::new(s, crate::ui::THEME);
        let mut y = stage.y + s.pt(12.0);
        let line_h = small.line_height();
        for (n, notice) in view.notices.iter().enumerate() {
            let buttons: Vec<f32> = notice
                .actions
                .iter()
                .map(|a| ui::button_width(text, s, a, None))
                .collect();
            let buttons_w: f32 = buttons.iter().map(|w| w + gap).sum();
            let card_pad = s.pt(14.0);
            let room = stage.w - 2.0 * s.pt(16.0);
            let text_w = small
                .width(&notice.text)
                .min(room - buttons_w - 2.0 * card_pad);
            let card_h = if notice.actions.is_empty() {
                line_h + 2.0 * s.pt(10.0)
            } else {
                t + 2.0 * s.pt(6.0)
            };
            let card_w = text_w + buttons_w + 2.0 * card_pad;
            let card = FRect::new(stage.x + (stage.w - card_w) / 2.0, y, card_w, card_h);
            notices.fill(card, theme::NOTICE, s.pt(10.0));
            notices.push(
                card,
                Kind::Outline {
                    color: if notice.problem {
                        theme::PROBLEM
                    } else {
                        theme::NOTICE_LINE
                    },
                    radius: s.pt(10.0),
                },
                None,
            );
            notices.label(
                FRect::new(card.x + card_pad, card.y, text_w, card_h),
                &notice.text,
                Size::Small,
                theme::INK,
                Align::Left,
            );
            let mut bx = card.x + card_pad + text_w + gap;
            for (i, (action, w)) in notice.actions.iter().zip(&buttons).enumerate() {
                notices.button(
                    FRect::new(bx, card.y + (card_h - t) / 2.0, *w, t),
                    (action, None),
                    Style::Chip,
                    false,
                    FrameHit::Notice(n, i),
                );
                bx += w + gap;
            }
            y += card_h + gap;
        }

        Self {
            layer,
            notices,
            stage,
            body,
            menu_button,
            menu_reach: None,
            lyrics: None,
            parts_band: None,
            seek,
            duration_us: view.transport.duration_us,
        }
    }

    /// What a click at `(x, y)` hit: a notice's button over the bars' widgets.
    #[must_use]
    pub fn hit(&self, x: f32, y: f32) -> Option<FrameHit> {
        self.notices.hit(x, y).or_else(|| self.layer.hit(x, y))
    }

    /// Whether `(x, y)` is on the title row, the bottom bar or a notice, rather than the stage.
    #[must_use]
    pub fn covers(&self, x: f32, y: f32) -> bool {
        !ui::inside(self.body, x, y) || self.notices.covers(x, y)
    }

    /// The place in the song the seek bar gives at `x`, clamped to its ends: for a click on it and
    /// for dragging along it.
    #[must_use]
    pub fn seek_at(&self, x: f32) -> u64 {
        Bar {
            seek: self.seek,
            duration_us: self.duration_us,
        }
        .seek_at(x)
    }

    /// Draws the title row and the bottom bar; `pointer`, where the mouse is, lights the button
    /// under it.
    pub fn draw(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        pointer: Option<(f32, f32)>,
    ) -> Result<(), sdl3::Error> {
        self.layer.draw(canvas, text, pointer)
    }

    /// Draws the notices, over the stage.
    pub fn draw_notices(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        pointer: Option<(f32, f32)>,
    ) -> Result<(), sdl3::Error> {
        self.notices.draw(canvas, text, pointer)
    }
}

/// What [the bottom bar](Bar::lay_out) shows.
#[derive(Debug, Clone, Copy, Default)]
pub struct BarView<'a> {
    /// Where the song is.
    pub transport: Transport,
    /// Whether the bar starts with the button back to the start.
    pub restart: bool,
    /// Whether the loop button and the speed are at its right end.
    pub practice: bool,
    /// The device's battery, at the right end; `None` on a computer.
    pub battery: Option<Battery>,
    /// Combined timeline of the parts on the lanes, drawn under the seek bar; `None` when hidden.
    pub seek_timeline: Option<&'a [f32]>,
}

/// The bottom bar's seek bar, laid out: what a place on it stands for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bar {
    /// The seek bar's track.
    pub seek: FRect,
    /// The song's length, in microseconds.
    pub duration_us: u64,
}

impl Bar {
    /// Lays out the bottom bar's widgets across `rect` into `layer`, its words in `words`: back
    /// to the start, play and pause, the time, and the seek bar taking what the loop button, the
    /// speed and the battery leave at the right. The song frame's bar, and any other screen's.
    pub fn lay_out(
        layer: &mut Layer<FrameHit>,
        text: &Text,
        words: &Catalog,
        view: &BarView,
        rect: FRect,
    ) -> Self {
        let s = layer.scale;
        let gap = s.gap();
        let t = s.target();
        let small = text.small();
        let (bar_y, bar_h) = (rect.y, rect.h);
        let play = SongFrame::play_side(s);
        let round = s.pt(if s.is_touch() { 46.0 } else { 40.0 });
        let mid = bar_y + bar_h / 2.0;
        let mut x = rect.x;
        if view.restart {
            layer.button(
                FRect::new(x, mid - round / 2.0, round, round),
                ("", Some(Glyph::Restart)),
                Style::Round,
                false,
                FrameHit::Restart,
            );
            x += round + gap * 1.5;
        }
        let tr = view.transport;
        layer.button(
            FRect::new(x, mid - play / 2.0, play, play),
            (
                "",
                Some(if tr.playing {
                    Glyph::Pause
                } else {
                    Glyph::Play
                }),
            ),
            Style::Primary,
            false,
            FrameHit::PlayPause,
        );
        x += play + gap * 2.0;
        // The time, as wide as the longest it can be, so the bar does not jump as it plays.
        let time = format!("{} / {}", clock(tr.now_us), clock(tr.duration_us));
        let time_w = small.width(&format!(
            "{} / {}",
            clock(tr.duration_us),
            clock(tr.duration_us)
        ));
        layer.label(
            FRect::new(x, mid - t / 2.0, time_w, t),
            &time,
            Size::Small,
            theme::DIM,
            Align::Left,
        );
        x += time_w + gap * 2.0;
        // The battery, the speed and the loop from the right.
        let mut right = rect.x + rect.w;
        if let Some(battery) = view.battery {
            battery::push(layer, text, s, battery, (right, mid));
            right -= battery::width(text, s, battery) + gap * 2.0;
        }
        if view.practice {
            let speed = words.msg_with("frame-speed", &[("percent", tr.speed.into())]);
            let speed_w = ui::button_width(text, s, &speed, None);
            right -= speed_w;
            layer.button(
                FRect::new(right, mid - t / 2.0, speed_w, t),
                (&speed, None),
                Style::Chip,
                tr.speed != 100,
                FrameHit::Speed,
            );
            right -= gap;
            let looped = match (tr.loop_a, tr.loop_b) {
                (Some(a), Some(b)) => words
                    .msg_with(
                        "frame-loop-span",
                        &[("from", clock(a).into()), ("to", clock(b).into())],
                    )
                    .into_owned(),
                (Some(a), None) => words
                    .msg_with("frame-loop-from", &[("from", clock(a).into())])
                    .into_owned(),
                _ => words.msg("frame-loop").into_owned(),
            };
            let loop_w = ui::button_width(text, s, &looped, Some(Glyph::Loop));
            right -= loop_w;
            layer.button(
                FRect::new(right, mid - t / 2.0, loop_w, t),
                (&looped, Some(Glyph::Loop)),
                Style::Chip,
                tr.loop_a.is_some(),
                FrameHit::Loop,
            );
            right -= gap * 2.0;
        }
        // The seek bar takes the rest: a track, the loop on it, how far the song has gone, and a
        // knob where it is. With the combined timeline on, the slider sits a little higher and the
        // chart fills the room under it, aligned with the track.
        let knob = s.pt(16.0);
        let seek_mid = if view.seek_timeline.is_some() {
            mid - s.pt(8.0)
        } else {
            mid
        };
        let seek_top = (seek_mid - t / 2.0).max(bar_y);
        let seek_h = if view.seek_timeline.is_some() {
            (bar_y + bar_h - seek_top).max(t)
        } else {
            t
        };
        let seek = FRect::new(x, seek_top, (right - x).max(0.0), seek_h);
        let duration = tr.duration_us.max(1);
        let at = |us: u64| seek.x + seek.w * (us.min(duration) as f32 / duration as f32);
        let track_h = s.pt(4.0);
        let track = FRect::new(seek.x, seek_mid - track_h / 2.0, seek.w, track_h);
        layer.push(
            seek,
            Kind::Fill {
                color: theme::PANEL,
                radius: 0.0,
            },
            Some(FrameHit::Seek),
        );
        layer.fill(track, theme::LINE, track_h / 2.0);
        if let Some(a) = tr.loop_a {
            let b = tr.loop_b.unwrap_or(a);
            let loop_h = s.pt(12.0);
            let (from, to) = (at(a), at(b).max(at(a) + s.pt(2.0)));
            let band = FRect::new(from, seek_mid - loop_h / 2.0, to - from, loop_h);
            layer.fill(band, over(theme::ACCENT, theme::PANEL, 0.25), s.pt(3.0));
            layer.push(
                band,
                Kind::Outline {
                    color: over(theme::ACCENT, theme::PANEL, 0.6),
                    radius: s.pt(3.0),
                },
                None,
            );
        }
        let now_x = at(tr.now_us);
        layer.fill(
            FRect::new(track.x, track.y, now_x - track.x, track.h),
            theme::INK,
            track_h / 2.0,
        );
        layer.push(
            FRect::new(now_x - knob / 2.0, seek_mid - knob / 2.0, knob, knob),
            Kind::Dot { color: theme::INK },
            None,
        );
        if let Some(heights) = view.seek_timeline {
            let chart_top = seek_mid + knob / 2.0 + s.pt(3.0);
            let chart_bottom = bar_y + bar_h - s.pt(6.0);
            let chart_h = (chart_bottom - chart_top).max(s.pt(4.0));
            let progress = (tr.now_us.min(duration) as f32 / duration as f32).clamp(0.0, 1.0);
            layer.push(
                FRect::new(track.x, chart_top, track.w, chart_h),
                Kind::Bars {
                    heights: heights.to_vec(),
                    color: over(theme::ACCENT, theme::PANEL, 0.55),
                    // None before the song starts, as on the parts' timelines.
                    mark: (progress > 0.0)
                        .then_some((progress, crate::parts::mark_color(theme::PANEL))),
                },
                None,
            );
        }

        Self {
            seek: track,
            duration_us: tr.duration_us,
        }
    }

    /// The place in the song the seek bar gives at `x`, clamped to its ends: for a click on it and
    /// for dragging along it.
    #[must_use]
    pub fn seek_at(&self, x: f32) -> u64 {
        let share = ((x - self.seek.x) / self.seek.w.max(1.0)).clamp(0.0, 1.0);
        (self.duration_us as f64 * f64::from(share)) as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(touch: bool) -> FrameView<'static> {
        FrameView {
            title: "(I Can't Get no) Satisfaction",
            artist: Some("Rolling Stones"),
            favorite: Some(false),
            midi: &[],
            midi_connected: false,
            panel: Some(PanelId::Parts),
            views: false,
            page: false,
            every: false,
            every_edge: true,
            transport: Transport {
                playing: false,
                now_us: 30_000_000,
                duration_us: 214_000_000,
                loop_a: None,
                loop_b: None,
                speed: 100,
            },
            notices: &[],
            locale: sm_locale::Locale::English,
            scale: if touch {
                Scale::touch(2.0)
            } else {
                Scale::mouse(2.0)
            },
            side: None,
            battery: None,
            seek_timeline: None,
            compact: None,
            lyrics_foot: None,
            parts_band: None,
            band: false,
        }
    }

    #[test]
    fn the_parts_band_takes_the_top_of_the_stage() {
        let text = crate::text::debug();
        let size = (2400.0, 1400.0);
        let plain = SongFrame::new(&text, &view(false), size);
        let banded = SongFrame::new(
            &text,
            &FrameView {
                parts_band: Some(8),
                ..view(false)
            },
            size,
        );
        let (band, shape) = banded.parts_band.expect("a band");
        assert_eq!(shape.columns, 1);
        assert_eq!(
            (band.x, band.y, band.w),
            (plain.stage.x, plain.stage.y, plain.stage.w)
        );
        assert_eq!(banded.stage.y, band.y + band.h);
        assert_eq!(
            banded.stage.y + banded.stage.h,
            plain.stage.y + plain.stage.h
        );
        assert!(band.h <= plain.stage.h * crate::parts_band::SHARE + 0.5);
    }

    #[test]
    fn a_television_has_views_between_the_view_switch_and_the_panels() {
        let text = Text::debug();
        // A television's window: 1,280 × 720 points at 1.5 pixels a point, laid out as a tablet.
        for locale in [
            sm_locale::Locale::English,
            sm_locale::Locale::BrazilianPortuguese,
        ] {
            let view = FrameView {
                locale,
                views: true,
                scale: Scale::touch(1.5),
                ..view(true)
            };
            let frame = SongFrame::new(&text, &view, (1920.0, 1080.0));
            let (views, _) = center(&frame, FrameHit::Views);
            assert!(
                center(&frame, FrameHit::Every(true)).0 < views,
                "{locale:?}"
            );
            assert!(views < center(&frame, FrameHit::Panel(PanelId::Lanes)).0);
            let row: Vec<FRect> = frame
                .layer
                .widgets
                .iter()
                .filter(|w| w.hit.is_some() && w.rect.y < SongFrame::title_h(view.scale))
                .map(|w| w.rect)
                .collect();
            for (i, a) in row.iter().enumerate() {
                for b in &row[i + 1..] {
                    let apart = a.x + a.w <= b.x + 0.01 || b.x + b.w <= a.x + 0.01;
                    assert!(apart, "{locale:?}: {a:?} {b:?}");
                }
            }
        }
        // Elsewhere there is none.
        let frame = SongFrame::new(&text, &view(true), (1920.0, 1080.0));
        assert!(
            frame
                .layer
                .widgets
                .iter()
                .all(|w| w.hit != Some(FrameHit::Views))
        );
    }

    #[test]
    fn the_page_qr_button_sits_left_of_the_panels_when_home_network_is_on() {
        let text = Text::debug();
        for (views, scale, size) in [
            (false, Scale::mouse(1.0), (1280.0, 720.0)),
            (true, Scale::touch(1.5), (1920.0, 1080.0)),
        ] {
            let view = FrameView {
                views,
                page: true,
                scale,
                ..view(true)
            };
            let frame = SongFrame::new(&text, &view, size);
            let (page_x, _) = center(&frame, FrameHit::Page);
            assert!(center(&frame, FrameHit::Every(true)).0 < page_x);
            assert!(page_x < center(&frame, FrameHit::Panel(PanelId::Lanes)).0);
            if views {
                assert!(center(&frame, FrameHit::Views).0 < page_x);
            }
            let row: Vec<FRect> = frame
                .layer
                .widgets
                .iter()
                .filter(|w| w.hit.is_some() && w.rect.y < SongFrame::title_h(view.scale))
                .map(|w| w.rect)
                .collect();
            for (i, a) in row.iter().enumerate() {
                for b in &row[i + 1..] {
                    let apart = a.x + a.w <= b.x + 0.01 || b.x + b.w <= a.x + 0.01;
                    assert!(apart, "{a:?} {b:?}");
                }
            }
        }
        let frame = SongFrame::new(&text, &view(true), (1280.0, 720.0));
        assert!(
            frame
                .layer
                .widgets
                .iter()
                .all(|w| w.hit != Some(FrameHit::Page))
        );
    }

    fn center(frame: &SongFrame, hit: FrameHit) -> (f32, f32) {
        let w = frame
            .layer
            .widgets
            .iter()
            .chain(&frame.notices.widgets)
            .find(|w| w.hit == Some(hit))
            .unwrap_or_else(|| panic!("no {hit:?}"));
        (w.rect.x + w.rect.w / 2.0, w.rect.y + w.rect.h / 2.0)
    }

    #[test]
    fn every_button_of_the_frame_finds_its_click() {
        let text = Text::debug();
        let frame = SongFrame::new(&text, &view(false), (2560.0, 1600.0));
        for hit in [
            FrameHit::Back,
            FrameHit::Favorite,
            FrameHit::Every(true),
            FrameHit::Band,
            FrameHit::Panel(PanelId::Parts),
            FrameHit::Panel(PanelId::Settings),
            FrameHit::Restart,
            FrameHit::PlayPause,
            FrameHit::Loop,
            FrameHit::Speed,
        ] {
            let (x, y) = center(&frame, hit);
            assert_eq!(frame.hit(x, y), Some(hit));
        }
    }

    #[test]
    fn the_stage_lies_between_the_bars_and_beside_a_docked_panel() {
        let text = Text::debug();
        let size = (2560.0, 1600.0);
        let alone = SongFrame::new(&text, &view(false), size);
        let s = Scale::mouse(2.0);
        assert!((alone.stage.y - SongFrame::title_h(s)).abs() < 0.01);
        assert!((alone.stage.y + alone.stage.h - (1600.0 - SongFrame::bar_h(s))).abs() < 0.01);
        assert!((alone.stage.w - 2560.0).abs() < 0.01);
        let docked = SongFrame::new(
            &text,
            &FrameView {
                side: Some(720.0),
                ..view(false)
            },
            size,
        );
        assert!((docked.stage.w - 1840.0).abs() < 0.01);
        assert!(docked.covers(10.0, 10.0));
        assert!(!docked.covers(100.0, 800.0));
    }

    #[test]
    fn the_battery_takes_the_bottom_bars_right_end() {
        let text = Text::debug();
        let size = (2560.0, 1600.0);
        let speed = |frame: &SongFrame| {
            let w = frame
                .layer
                .widgets
                .iter()
                .find(|w| w.hit == Some(FrameHit::Speed))
                .expect("the speed");
            w.rect.x + w.rect.w
        };
        let without = SongFrame::new(&text, &view(true), size);
        let battery = Battery {
            percent: 84,
            plugged_in: true,
        };
        let with = SongFrame::new(
            &text,
            &FrameView {
                battery: Some(battery),
                ..view(true)
            },
            size,
        );
        let s = Scale::touch(2.0);
        let room = battery::width(&text, s, battery);
        assert!(
            speed(&with) <= speed(&without) - room,
            "the speed moves left of it"
        );
        let bolt = with
            .layer
            .widgets
            .iter()
            .find(|w| {
                matches!(
                    w.kind,
                    Kind::Picture {
                        glyph: Glyph::Bolt,
                        ..
                    }
                )
            })
            .expect("a bolt while plugged in");
        assert!(bolt.rect.x >= speed(&with) && bolt.rect.y > 1600.0 - SongFrame::bar_h(s));
    }

    #[test]
    fn the_seek_bar_gives_the_place_under_the_pointer_clamped_to_its_ends() {
        let text = Text::debug();
        let frame = SongFrame::new(&text, &view(false), (2560.0, 1600.0));
        let (x, y) = center(&frame, FrameHit::Seek);
        assert_eq!(frame.hit(x, y), Some(FrameHit::Seek));
        let middle = frame.seek_at(x);
        assert!(middle.abs_diff(107_000_000) < 2_000_000, "{middle}");
        assert_eq!(frame.seek_at(0.0), 0);
        assert_eq!(frame.seek_at(10_000.0), 214_000_000);
    }

    #[test]
    fn the_title_rows_buttons_never_lie_over_one_another_however_narrow_the_window() {
        let text = Text::debug();
        // Down to 320 points with a mouse: the row's seven pictures alone need about that, and
        // their fingertip targets need 480, which a device's app, held landscape, always has.
        for locale in [
            sm_locale::Locale::English,
            sm_locale::Locale::BrazilianPortuguese,
        ] {
            for touch in [false, true] {
                for width in [320.0, 480.0, 600.0, 800.0, 1280.0, 2560.0] {
                    if touch && width < 480.0 {
                        continue;
                    }
                    let view = FrameView {
                        locale,
                        scale: if touch {
                            Scale::touch(1.0)
                        } else {
                            Scale::mouse(1.0)
                        },
                        ..view(touch)
                    };
                    let frame = SongFrame::new(&text, &view, (width, 800.0));
                    let row: Vec<FRect> = frame
                        .layer
                        .widgets
                        .iter()
                        .filter(|w| w.hit.is_some() && w.rect.y < SongFrame::title_h(view.scale))
                        .map(|w| w.rect)
                        .collect();
                    assert!(row.len() >= 8, "{locale:?} {width}: {row:?}");
                    for (i, a) in row.iter().enumerate() {
                        for b in &row[i + 1..] {
                            let apart = a.x + a.w <= b.x + 0.01 || b.x + b.w <= a.x + 0.01;
                            assert!(apart, "{locale:?} touch {touch} {width}: {a:?} {b:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_compact_frame_has_no_title_row_and_the_menus_button_at_the_bars_left_end() {
        let text = Text::debug();
        let room = FRect::new(0.0, 59.0, 393.0, 852.0 - 59.0 - 34.0);
        let compact = FrameView {
            compact: Some(room),
            side: Some(300.0),
            ..view(true)
        };
        let frame = SongFrame::new(&text, &compact, (393.0, 852.0));
        let has = |hit| frame.layer.widgets.iter().any(|w| w.hit == Some(hit));
        assert!(!has(FrameHit::Back), "no title row");
        assert!(!has(FrameHit::Panel(PanelId::Lanes)));
        assert!(has(FrameHit::PlayPause) && has(FrameHit::Seek));
        assert!(
            !has(FrameHit::Restart) && !has(FrameHit::Speed),
            "the compact bar"
        );
        // The stage is the room over the bar, a panel beside it or not: sheets lie over it.
        assert_eq!(frame.stage, frame.body);
        assert!((frame.stage.y - room.y).abs() < 0.01);
        let bar_top = room.y + room.h - SongFrame::bar_h(compact.scale);
        assert!((frame.stage.y + frame.stage.h - bar_top).abs() < 0.01);
        let button = frame.menu_button.expect("the menu's button");
        assert!(button.x < room.x + compact.scale.target() && button.y > bar_top);
        // A press anywhere in the bar under it takes it, down to the window's foot, short of play.
        let reach = frame.menu_reach.expect("the button's reach");
        let play = frame
            .layer
            .widgets
            .iter()
            .find(|w| w.hit == Some(FrameHit::PlayPause))
            .expect("play")
            .rect;
        assert!((reach.y - bar_top).abs() < 0.01 && (reach.y + reach.h - 852.0).abs() < 0.01);
        assert!(reach.x <= button.x && reach.x + reach.w >= button.x + button.w);
        assert!(reach.x + reach.w <= play.x, "short of play");
        assert!(
            SongFrame::new(&text, &view(true), (393.0, 852.0))
                .menu_button
                .is_none()
        );
        assert!(frame.lyrics.is_none(), "no strip unless asked for");
    }

    #[test]
    fn a_compact_frame_keeps_the_lyrics_at_its_foot_over_the_bar_or_beside_it() {
        let text = Text::debug();
        let s = Scale::touch(2.0);
        let bar_h = SongFrame::bar_h(s);
        // Portrait: across the room over the bar, the stage ending above it.
        let room = FRect::new(0.0, 0.0, 786.0, 1704.0);
        let tall = FrameView {
            compact: Some(room),
            lyrics_foot: Some(bar_h * 0.75),
            ..view(true)
        };
        let frame = SongFrame::new(&text, &tall, (786.0, 1704.0));
        let strip = frame.lyrics.expect("the strip");
        let bar_top = room.h - bar_h;
        assert!((strip.y + strip.h - bar_top).abs() < 0.01 && (strip.w - room.w).abs() < 0.01);
        assert!((frame.stage.y + frame.stage.h - strip.y).abs() < 0.01);
        assert!(
            (frame.body.y + frame.body.h - bar_top).abs() < 0.01,
            "sheets reach the bar"
        );
        // Landscape: one no taller than the bar shares its row, and the stage keeps the room.
        let room = FRect::new(0.0, 0.0, 1704.0, 786.0);
        let wide = FrameView {
            compact: Some(room),
            ..tall
        };
        let frame = SongFrame::new(&text, &wide, (1704.0, 786.0));
        let strip = frame.lyrics.expect("the strip");
        assert!(strip.y > room.h - bar_h && strip.x >= room.w * 0.45 - 0.01);
        assert_eq!(frame.stage, frame.body);
        let seek = center(&frame, FrameHit::Seek);
        assert!(seek.0 < strip.x, "the bar stops where the lyrics start");
        // Taller than the bar, it lies over the bar in landscape too.
        let two = FrameView {
            lyrics_foot: Some(bar_h * 1.5),
            ..wide
        };
        let frame = SongFrame::new(&text, &two, (1704.0, 786.0));
        assert!(frame.lyrics.expect("the strip").w > room.w - 0.01);
    }

    #[test]
    fn at_its_least_width_the_title_row_keeps_all_parts_and_some_title() {
        let text = Text::debug();
        for touch in [false, true] {
            let view = view(touch);
            let least = SongFrame::least_width(&text, view.scale);
            let frame = SongFrame::new(&text, &view, (least, 2000.0));
            let has = |hit| frame.layer.widgets.iter().any(|w| w.hit == Some(hit));
            assert!(has(FrameHit::Every(true)), "{touch}");
            let title = frame
                .layer
                .widgets
                .iter()
                .find(|w| matches!(&w.kind, Kind::Label { text, .. } if text == view.title))
                .expect("the title");
            // ‹ Songs takes its word where it has room, out of the title's.
            assert!(
                title.rect.w >= view.scale.pt(48.0),
                "{touch}: {:?}",
                title.rect
            );
        }
    }

    #[test]
    fn a_narrow_window_shows_the_panel_buttons_as_pictures_and_a_wide_one_names_them() {
        let text = Text::debug();
        let label = |width: f32, hit: FrameHit| {
            let frame = SongFrame::new(&text, &view(false), (width, 1600.0));
            frame
                .layer
                .widgets
                .iter()
                .find_map(|w| match (&w.kind, w.hit) {
                    (Kind::Button { label, .. }, Some(h)) if h == hit => Some(label.clone()),
                    _ => None,
                })
                .expect("the button")
        };
        let parts = FrameHit::Panel(PanelId::Parts);
        assert_eq!(label(2560.0, parts), "Parts");
        assert_eq!(label(2560.0, FrameHit::Back), "Songs");
        assert_eq!(label(800.0, parts), "", "no room for the words");
        assert_eq!(label(800.0, FrameHit::Back), "Songs", "it keeps its own");
        assert_eq!(label(400.0, FrameHit::Back), "", "narrower still");
    }

    #[test]
    fn all_parts_keeps_its_name_where_the_panel_buttons_lose_theirs_while_the_title_has_room() {
        let text = Text::debug();
        let label = |touch: bool, width: f32, hit: FrameHit| {
            let frame = SongFrame::new(&text, &view(touch), (width, 1600.0));
            frame
                .layer
                .widgets
                .iter()
                .find_map(|w| match (&w.kind, w.hit) {
                    (Kind::Button { label, .. }, Some(h)) if h == hit => Some(label.clone()),
                    _ => None,
                })
                .expect("the button")
        };
        let parts = FrameHit::Panel(PanelId::Parts);
        assert_eq!(label(true, 2360.0, parts), "", "a touch screen");
        assert_eq!(label(true, 2360.0, FrameHit::Every(true)), "All parts");
        assert_eq!(label(true, 2360.0, FrameHit::Band), "Parts band");
        // The widest window whose panel buttons are pictures alone still names All parts.
        let narrow = (800..2560)
            .rev()
            .step_by(10)
            .map(|w| w as f32)
            .find(|w| label(false, *w, parts).is_empty())
            .expect("a window too narrow for the panels' words");
        assert_eq!(label(false, narrow, FrameHit::Every(true)), "All parts");
        assert_eq!(label(false, 2560.0, FrameHit::Band), "Parts band");
        assert_eq!(
            label(false, 800.0, FrameHit::Every(true)),
            "",
            "the title would be squeezed"
        );
    }

    #[test]
    fn all_parts_and_the_band_light_while_on_and_all_parts_edges_the_stage() {
        let text = Text::debug();
        let size = (2560.0, 1600.0);
        let lit = |frame: &SongFrame, hit: FrameHit| {
            frame
                .layer
                .widgets
                .iter()
                .find_map(|w| match (&w.kind, w.hit) {
                    (Kind::Button { on, .. }, Some(h)) if h == hit => Some(*on),
                    _ => None,
                })
                .expect("the button")
        };
        let edges = |frame: &SongFrame| {
            frame
                .layer
                .widgets
                .iter()
                .filter(|w| {
                    matches!(w.kind, Kind::Fill { color, .. } if color == theme::ACCENT)
                        && w.rect.y >= frame.stage.y
                })
                .count()
        };
        let stage = SongFrame::new(&text, &view(false), size);
        assert!(!lit(&stage, FrameHit::Every(true)) && !lit(&stage, FrameHit::Band));
        assert_eq!(edges(&stage), 0, "the Stage has no edge");
        let every = SongFrame::new(
            &text,
            &FrameView {
                every: true,
                band: true,
                ..view(false)
            },
            size,
        );
        assert!(lit(&every, FrameHit::Every(false)) && lit(&every, FrameHit::Band));
        assert_eq!(edges(&every), 4, "All parts is edged on its four sides");
        let (x, _) = center(&every, FrameHit::Every(false));
        let (band_x, _) = center(&every, FrameHit::Band);
        assert!(band_x < x, "the band, F1, left of All parts, F2");
    }

    #[test]
    fn a_touch_screen_shows_the_panel_buttons_as_pictures_as_big_as_a_fingertip() {
        let text = Text::debug();
        let touch = SongFrame::new(&text, &view(true), (2360.0, 1640.0));
        let s = Scale::touch(2.0);
        for w in touch.layer.widgets.iter().filter(|w| w.hit.is_some()) {
            assert!(w.rect.h >= s.pt(Scale::TOUCH_TARGET) - 0.01, "{w:?}");
            if let (Some(FrameHit::Panel(_)), Kind::Button { label, .. }) = (w.hit, &w.kind) {
                assert!(label.is_empty());
            }
        }
    }

    #[test]
    fn a_notice_button_is_found_over_the_stage() {
        let text = Text::debug();
        let notices = [Notice {
            text: "The sound stopped".into(),
            actions: vec!["Try again".into()],
            problem: true,
        }];
        let frame = SongFrame::new(
            &text,
            &FrameView {
                notices: &notices,
                ..view(false)
            },
            (2560.0, 1600.0),
        );
        let (x, y) = center(&frame, FrameHit::Notice(0, 0));
        assert_eq!(frame.hit(x, y), Some(FrameHit::Notice(0, 0)));
        assert!(frame.covers(x, y));
    }

    #[test]
    fn the_seek_timeline_draws_bars_under_the_seek_bar_and_stays_clickable() {
        let text = Text::debug();
        let size = (2560.0, 1600.0);
        let without = SongFrame::new(&text, &view(false), size);
        assert!(
            !without
                .layer
                .widgets
                .iter()
                .any(|w| matches!(w.kind, Kind::Bars { .. })),
            "no chart when off"
        );

        let heights = [0.5f32; 96];
        let with = SongFrame::new(
            &text,
            &FrameView {
                seek_timeline: Some(&heights),
                ..view(false)
            },
            size,
        );
        let bars = with
            .layer
            .widgets
            .iter()
            .find(|w| matches!(w.kind, Kind::Bars { .. }))
            .expect("combined timeline bars");
        let knob = with
            .layer
            .widgets
            .iter()
            .find(|w| matches!(w.kind, Kind::Dot { .. }))
            .expect("seek knob");
        assert!(
            bars.rect.y > knob.rect.y + knob.rect.h,
            "chart sits below the knob: bars={:?} knob={:?}",
            bars.rect,
            knob.rect
        );
        assert!(
            (bars.rect.x - with.seek.x).abs() < 0.01 && (bars.rect.w - with.seek.w).abs() < 0.01,
            "chart aligns with the seek track"
        );
        assert!(
            bars.rect.y + bars.rect.h <= size.1,
            "chart stays inside the bottom bar"
        );
        // Clicking directly on the chart under the slider still seeks.
        let cx = bars.rect.x + bars.rect.w / 2.0;
        let cy = bars.rect.y + bars.rect.h / 2.0;
        assert_eq!(with.hit(cx, cy), Some(FrameHit::Seek));
        assert!(with.seek_at(cx).abs_diff(107_000_000) < 2_000_000);
    }

    #[test]
    fn the_clock_reads_minutes_and_seconds() {
        assert_eq!(clock(0), "0:00");
        assert_eq!(clock(214_500_000), "3:34");
        assert_eq!(clock(3_725_000_000), "62:05");
    }

    #[test]
    fn the_output_tag_stays_where_the_midi_tags_do_not_all_fit() {
        let text = Text::debug();
        let midi = [
            ("Out: Yamaha P-125 Bluetooth MIDI".to_owned(), true),
            ("In: Yamaha P-125 Bluetooth MIDI".to_owned(), true),
            ("Thru".to_owned(), false),
        ];
        let tags = |size: (f32, f32)| {
            let frame = SongFrame::new(
                &text,
                &FrameView {
                    midi: &midi,
                    ..view(true)
                },
                size,
            );
            let mut hits: Vec<FrameHit> = frame
                .layer
                .widgets
                .iter()
                .filter_map(|w| w.hit.filter(|hit| matches!(hit, FrameHit::Midi(_))))
                .collect();
            hits.dedup();
            hits
        };
        assert_eq!(
            tags((2560.0, 1600.0)),
            [FrameHit::Midi(0), FrameHit::Midi(1)],
            "all fit on a wide screen"
        );
        assert!(
            (1600..2560)
                .step_by(10)
                .any(|w| tags((w as f32, 1600.0)) == [FrameHit::Midi(0)]),
            "a narrower screen keeps the output's alone"
        );
    }

    #[test]
    fn the_midi_tags_give_way_to_the_whole_title() {
        let text = Text::debug();
        let midi = [
            ("Out: Yamaha P-125 Bluetooth MIDI".to_owned(), true),
            ("In: Yamaha P-125 Bluetooth MIDI".to_owned(), true),
        ];
        let v = FrameView {
            midi: &midi,
            ..view(false)
        };
        let whole = text.width(v.title);
        let mut shown = 0;
        for width in (1200..2600).step_by(20) {
            let frame = SongFrame::new(&text, &v, (width as f32, 1600.0));
            let tags = frame
                .layer
                .widgets
                .iter()
                .any(|w| matches!(w.hit, Some(FrameHit::Midi(_))));
            let title_w = frame
                .layer
                .widgets
                .iter()
                .find_map(|w| match &w.kind {
                    Kind::Label { text: t, .. } if t == v.title => Some(w.rect.w),
                    _ => None,
                })
                .expect("the title");
            if tags {
                shown += 1;
                assert!(title_w >= whole, "{width}: the title is cut for the tags");
            }
        }
        assert!(shown > 0, "a wide window shows the tags");
    }
}
