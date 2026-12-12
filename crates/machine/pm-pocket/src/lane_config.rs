//! The Lanes configuration dialog: what each lane shows (notes, the song's chord chart, or
//! detected chords) and, for a chord lane, its instrument (keys, guitar, ukulele or staff), slash
//! chord bass and clef.
//!
//! **One card per lane**, over the notes as the Parts dialog and the menu's panels lie, at most
//! [`Sheet::MOST_PT`] wide, and scrolling when taller than the window. Controls that apply only to
//! a chord lane or to one instrument show only then.

use pm_display::chord_lane::{LaneBass, LaneType};
use pm_display::color::{mix, text_on};
use pm_display::fretted::LaneInstrument;
use pm_display::staff_lane::LaneClef;
use pm_display::ui::{Align, Glyph, Kind, Layer, Scale, SidePanel, Size, Style, theme};
use pm_display::{Screen, Sheet, Text};
use sdl3::render::{FRect, WindowCanvas};
use sm_locale::Catalog;

use crate::lanes::{LANES, Setup};

/// What a press on the Lanes configuration dialog hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaneConfigHit {
    /// The header's close button.
    Close,
    /// Show or hide `lane` (from 0) on the stage without removing its parts.
    ToggleHidden(u8),
    /// Mute or unmute every part on `lane` (from 0).
    Mute(u8),
    /// Solo or unsolo every part on `lane` (from 0).
    Solo(u8),
    /// What `lane` (from 0) shows.
    Type(u8, LaneType),
    /// What chord `lane` (from 0) is drawn as.
    Instrument(u8, LaneInstrument),
    /// Whether chord `lane` (from 0) on keys shows a slash chord's bass.
    Bass(u8, LaneBass),
    /// Which clef staff chord `lane` (from 0) uses.
    Clef(u8, LaneClef),
    /// The dialog off its buttons: nothing.
    Inside,
}

/// What the dialog shows.
pub struct LaneConfigView<'a> {
    /// Its title.
    pub title: &'a str,
    /// Label for the lane mode choice.
    pub mode_label: &'a str,
    /// Label for the chord instrument choice.
    pub instrument_label: &'a str,
    /// Label for the slash chord bass choice.
    pub bass_label: &'a str,
    /// Label for the staff clef choice.
    pub clef_label: &'a str,
    /// Whether the song has a chord chart.
    pub has_chart: bool,
    /// The lanes' setup.
    pub setup: &'a Setup,
    /// `pm-display`'s words.
    pub words: &'a Catalog,
    /// Points to pixels, and whether the screen is touched.
    pub scale: Scale,
}

/// The dialog laid out.
pub struct LaneConfigLayout {
    /// Its frame: the background, the title and the close button.
    pub chrome: Layer<LaneConfigHit>,
    /// Its lane cards, drawn clipped to [`LaneConfigLayout::body`].
    pub rows: Layer<LaneConfigHit>,
    /// Where it lies.
    pub panel: SidePanel,
    /// Where the cards show, under the header.
    pub body: FRect,
    /// How tall the cards are together: more than the body, and the dialog scrolls.
    pub content_h: f32,
}

impl LaneConfigLayout {
    /// Lays the dialog out over `area` (the window less its safe area), scrolled down by
    /// `scroll` pixels, its text in `text`.
    #[must_use]
    pub fn new(text: &Text, view: &LaneConfigView, area: FRect, scroll: f32) -> Self {
        let s = view.scale;
        let width = s.pt(Sheet::MOST_PT).min(area.w);
        let panel = SidePanel::at_right(area, width, s, true);
        let mut rows = Layer::new(s, pm_display::ui::THEME);
        let t = s.target();
        let pad = s.pt(12.0);
        let gap = s.gap();
        let small = text.small().line_height();
        let (x, w) = (panel.body.x, panel.body.w);
        let inner_w = (w - 2.0 * pad).max(1.0);
        let top = panel.body.y - scroll;
        let mut y = top;

        for lane in 0..LANES {
            let idx = usize::from(lane);
            let hidden = view.setup.lane_hidden[idx];
            let muted = view.setup.lane_muted(lane);
            let solo = view.setup.lane_solo(lane);
            let kind = view.setup.lane_types[idx];
            let instrument = view.setup.lane_instruments[idx];
            let bass = view.setup.lane_bass[idx];
            let clef = view.setup.lane_clefs[idx];

            let card_top = y;
            let bg_index = rows.widgets.len();
            rows.fill(FRect::new(x, card_top, w, 0.0), theme::STAGE, s.pt(10.0));

            // Card header: colored lane number badge + "Lane N", and Show/Hide, Mute, Solo buttons.
            let head_h = small.max(t) + s.pt(12.0);
            let btn_y = y + (head_h - t) / 2.0;
            let btn_gap = s.pt(4.0);
            let mut right = x + w - pad;

            // Solo
            right -= t;
            rows.button(
                FRect::new(right, btn_y, t, t),
                ("", Some(Glyph::Solo)),
                Style::Mini,
                solo,
                LaneConfigHit::Solo(lane),
            );
            right -= btn_gap;

            // Mute
            right -= t;
            rows.button(
                FRect::new(right, btn_y, t, t),
                ("", Some(Glyph::Off)),
                if muted {
                    Style::SegmentTint(theme::OFF)
                } else {
                    Style::Mini
                },
                muted,
                LaneConfigHit::Mute(lane),
            );
            right -= btn_gap;

            // Show / Hide
            right -= t;
            let visible = !hidden;
            rows.button(
                FRect::new(right, btn_y, t, t),
                ("", Some(Glyph::View)),
                if visible {
                    Style::SegmentTint(theme::SHOWN)
                } else {
                    Style::Mini
                },
                visible,
                LaneConfigHit::ToggleHidden(lane),
            );
            right -= gap;

            let badge_side = s.pt(24.0);
            let badge = FRect::new(
                x + pad,
                y + (head_h - badge_side) / 2.0,
                badge_side,
                badge_side,
            );
            let color = Screen::lane_color(lane, LANES);
            let fill = if hidden {
                mix(color, theme::STAGE, 0.7)
            } else {
                color
            };
            rows.fill(badge, fill, s.pt(6.0));
            rows.label(
                badge,
                &(u32::from(lane) + 1).to_string(),
                Size::Small,
                text_on(fill),
                Align::Center,
            );
            if hidden {
                rows.push(
                    badge,
                    Kind::Picture {
                        glyph: Glyph::Close,
                        color: theme::OFF,
                    },
                    None,
                );
            }
            let lane_title = view
                .words
                .msg_with("panel-lane", &[("lane", (u32::from(lane) + 1).into())])
                .into_owned();
            let title_x = badge.x + badge.w + gap;
            rows.label(
                FRect::new(title_x, y, (right - title_x).max(1.0), head_h),
                &lane_title,
                Size::Small,
                if hidden { theme::DIM } else { theme::INK },
                Align::Left,
            );
            y += head_h;

            // Mode row: Notes / Chart (if song has a chart) / Chords / Chord part.
            let types: Vec<LaneType> = if view.has_chart {
                vec![
                    LaneType::Notes,
                    LaneType::Chart,
                    LaneType::Parts,
                    LaneType::ChordPart,
                ]
            } else {
                vec![LaneType::Notes, LaneType::Parts, LaneType::ChordPart]
            };
            let type_labels: Vec<String> = types
                .iter()
                .map(|&lt| view.words.msg(type_key(lt)).into_owned())
                .collect();
            let chosen_type = types.iter().position(|&lt| lt == kind);
            let type_hits: Vec<LaneConfigHit> = types
                .iter()
                .map(|&lt| LaneConfigHit::Type(lane, lt))
                .collect();
            y = choice_row(
                &mut rows,
                text,
                (x + pad, y, inner_w),
                view.mode_label,
                (&type_labels, chosen_type, &type_hits),
            );

            // Chord-only settings: instrument, and then bass (Keys) or clef (Staff).
            if kind.chords() {
                let instruments = LaneInstrument::ALL;
                let inst_labels: Vec<String> = instruments
                    .iter()
                    .map(|&i| view.words.msg(instrument_key(i)).into_owned())
                    .collect();
                let chosen_inst = instruments.iter().position(|&i| i == instrument);
                let inst_hits: Vec<LaneConfigHit> = instruments
                    .iter()
                    .map(|&i| LaneConfigHit::Instrument(lane, i))
                    .collect();
                y = choice_row(
                    &mut rows,
                    text,
                    (x + pad, y, inner_w),
                    view.instrument_label,
                    (&inst_labels, chosen_inst, &inst_hits),
                );

                match instrument {
                    LaneInstrument::Keys => {
                        let basses = LaneBass::ALL;
                        let bass_labels: Vec<String> = basses
                            .iter()
                            .map(|&b| view.words.msg(bass_key(b)).into_owned())
                            .collect();
                        let chosen_bass = basses.iter().position(|&b| b == bass);
                        let bass_hits: Vec<LaneConfigHit> = basses
                            .iter()
                            .map(|&b| LaneConfigHit::Bass(lane, b))
                            .collect();
                        y = choice_row(
                            &mut rows,
                            text,
                            (x + pad, y, inner_w),
                            view.bass_label,
                            (&bass_labels, chosen_bass, &bass_hits),
                        );
                    }
                    LaneInstrument::Staff => {
                        let clefs = LaneClef::ALL;
                        let clef_labels: Vec<String> = clefs
                            .iter()
                            .map(|&c| view.words.msg(clef_key(c)).into_owned())
                            .collect();
                        let chosen_clef = clefs.iter().position(|&c| c == clef);
                        let clef_hits: Vec<LaneConfigHit> = clefs
                            .iter()
                            .map(|&c| LaneConfigHit::Clef(lane, c))
                            .collect();
                        y = choice_row(
                            &mut rows,
                            text,
                            (x + pad, y, inner_w),
                            view.clef_label,
                            (&clef_labels, chosen_clef, &clef_hits),
                        );
                    }
                    LaneInstrument::Guitar | LaneInstrument::Ukulele | LaneInstrument::Names => {}
                }
            }

            y += s.pt(4.0);
            rows.widgets[bg_index].rect.h = y - card_top;
            y += s.pt(12.0);
        }

        let content_h = (y - top - s.pt(12.0)).max(0.0);
        let panel = panel.fit(content_h, s);
        let held = scroll.min((content_h - panel.body.h).max(0.0));
        rows.shift(scroll - held);

        let mut chrome = Layer::new(s, pm_display::ui::THEME);
        let close = panel.header.x + panel.header.w - t;
        panel.lay_out(&mut chrome, view.title, panel.header.w - t);
        chrome.button(
            FRect::new(close, panel.header.y, t, t),
            ("", Some(Glyph::Close)),
            Style::Plain,
            false,
            LaneConfigHit::Close,
        );
        chrome.push(
            panel.rect,
            Kind::Label {
                text: String::new(),
                size: Size::Small,
                color: theme::INK,
                align: Align::Left,
            },
            None,
        );

        Self {
            chrome,
            rows,
            panel,
            body: panel.body,
            content_h,
        }
    }

    /// The farthest the rows scroll, in pixels.
    #[must_use]
    pub fn max_scroll(&self) -> f32 {
        (self.content_h - self.body.h).max(0.0)
    }

    /// Whether `(x, y)` is on the dialog.
    #[must_use]
    pub fn covers(&self, x: f32, y: f32) -> bool {
        pm_display::ui::inside(self.panel.rect, x, y)
    }

    /// What a press at `(x, y)` hit; `None` off the dialog.
    #[must_use]
    pub fn hit(&self, x: f32, y: f32) -> Option<LaneConfigHit> {
        if let Some(hit) = self.chrome.hit(x, y) {
            return Some(hit);
        }
        if pm_display::ui::inside(self.body, x, y)
            && let Some(hit) = self.rows.hit(x, y)
        {
            return Some(hit);
        }
        self.covers(x, y).then_some(LaneConfigHit::Inside)
    }

    /// Draws the dialog; `pointer` lights the button under it.
    pub fn draw(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        pointer: Option<(f32, f32)>,
    ) -> Result<(), sdl3::Error> {
        self.chrome.draw(canvas, text, pointer)?;
        let previous = canvas.clip_rect();
        canvas.set_clip_rect(sdl3::rect::Rect::new(
            self.body.x as i32,
            self.body.y as i32,
            self.body.w.max(1.0) as u32,
            self.body.h.max(1.0) as u32,
        ));
        let drawn = self.rows.draw(canvas, text, pointer);
        canvas.set_clip_rect(previous);
        drawn
    }
}

/// Lays out a divider, a label, and a full-width segmented choice under it; returns the next `y`.
fn choice_row(
    layer: &mut Layer<LaneConfigHit>,
    text: &Text,
    (x, y, w): (f32, f32, f32),
    label: &str,
    (options, chosen, hits): (&[String], Option<usize>, &[LaneConfigHit]),
) -> f32 {
    let s = layer.scale;
    let t = s.target();
    let small = text.small().line_height();
    layer.fill(FRect::new(x, y, w, s.pt(1.0)), theme::LINE, 0.0);
    let label_y = y + s.pt(6.0);
    layer.label(
        FRect::new(x, label_y, w, small),
        label,
        Size::Small,
        theme::DIM,
        Align::Left,
    );
    let choice_y = label_y + small + s.pt(4.0);
    let choice_h = t + s.pt(4.0);
    layer.choice(
        text,
        FRect::new(x, choice_y, w, choice_h),
        (options, chosen),
        |_| false,
        |i| hits[i],
    );
    choice_y + choice_h + s.pt(8.0)
}

fn type_key(kind: LaneType) -> &'static str {
    match kind {
        LaneType::Notes => "lanes-type-notes",
        LaneType::Chart => "lanes-type-chart",
        LaneType::Parts | LaneType::Detected => "lanes-type-parts",
        LaneType::ChordPart => "lanes-type-chord-part",
    }
}

fn instrument_key(instrument: LaneInstrument) -> &'static str {
    match instrument {
        LaneInstrument::Keys => "lanes-instrument-keys",
        LaneInstrument::Guitar => "lanes-instrument-guitar",
        LaneInstrument::Ukulele => "lanes-instrument-ukulele",
        LaneInstrument::Staff => "lanes-instrument-staff",
        LaneInstrument::Names => "lanes-instrument-names",
    }
}

fn bass_key(bass: LaneBass) -> &'static str {
    match bass {
        LaneBass::Auto => "lanes-bass-auto",
        LaneBass::On => "lanes-bass-on",
        LaneBass::Off => "lanes-bass-off",
    }
}

fn clef_key(clef: LaneClef) -> &'static str {
    match clef {
        LaneClef::Auto => "lanes-clef-auto",
        LaneClef::Treble => "lanes-clef-treble",
        LaneClef::Bass => "lanes-clef-bass",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lay_out(setup: &Setup, has_chart: bool) -> LaneConfigLayout {
        let view = LaneConfigView {
            title: "Lane settings",
            mode_label: "Mode",
            instrument_label: "Instrument",
            bass_label: "Slash chord bass",
            clef_label: "Clef",
            has_chart,
            setup,
            words: pm_display::words::messages(sm_locale::Locale::English),
            scale: Scale::touch(3.0),
        };
        LaneConfigLayout::new(
            &Text::debug(),
            &view,
            FRect::new(0.0, 0.0, 1179.0, 2400.0),
            0.0,
        )
    }

    fn find(layout: &LaneConfigLayout, hit: LaneConfigHit) -> Option<FRect> {
        layout
            .rows
            .widgets
            .iter()
            .chain(&layout.chrome.widgets)
            .find(|w| w.hit == Some(hit))
            .map(|w| w.rect)
    }

    #[test]
    fn chord_instrument_bass_and_clef_show_only_when_applicable() {
        let mut setup = Setup::new(2);
        let notes = lay_out(&setup, true);
        // Every lane has touch-sized Show/Hide, Mute and Solo header buttons.
        for hit in [
            LaneConfigHit::ToggleHidden(0),
            LaneConfigHit::Mute(0),
            LaneConfigHit::Solo(0),
        ] {
            let r = find(&notes, hit).unwrap();
            assert!(r.w >= 132.0 - 0.5 && r.h >= 132.0 - 0.5, "{hit:?}: {r:?}");
            assert_eq!(notes.hit(r.x + r.w / 2.0, r.y + r.h / 2.0), Some(hit));
        }
        assert!(find(&notes, LaneConfigHit::Type(0, LaneType::Chart)).is_some());
        assert!(find(&notes, LaneConfigHit::Instrument(0, LaneInstrument::Guitar)).is_none());

        // Without a song chart, the Chart mode button is omitted.
        let no_chart = lay_out(&setup, false);
        assert!(find(&no_chart, LaneConfigHit::Type(0, LaneType::Chart)).is_none());

        // Chord lane on Keys shows Instrument and Bass, not Clef.
        setup.set_lane_type(0, LaneType::Parts);
        let keys = lay_out(&setup, true);
        let guitar = find(&keys, LaneConfigHit::Instrument(0, LaneInstrument::Guitar)).unwrap();
        assert!(guitar.h >= 132.0 - 0.5, "touch target height: {guitar:?}");
        assert_eq!(
            keys.hit(guitar.x + guitar.w / 2.0, guitar.y + guitar.h / 2.0),
            Some(LaneConfigHit::Instrument(0, LaneInstrument::Guitar))
        );
        assert!(find(&keys, LaneConfigHit::Bass(0, LaneBass::Off)).is_some());
        assert!(find(&keys, LaneConfigHit::Clef(0, LaneClef::Treble)).is_none());

        // Staff shows Clef, not Bass.
        setup.set_lane_instrument(0, LaneInstrument::Staff);
        let staff = lay_out(&setup, true);
        assert!(find(&staff, LaneConfigHit::Clef(0, LaneClef::Bass)).is_some());
        assert!(find(&staff, LaneConfigHit::Bass(0, LaneBass::Off)).is_none());
    }
}
