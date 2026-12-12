//! The Parts dialog: where each part goes, and whether it is heard.
//!
//! **A row a part**: its kind's picture in its part color and its name, then where it goes (lane
//! 1, lane 2 or none, a choice of three) and its role, a button that mutes it or makes it heard
//! again: in a lane *Play* (muted, for the player to play) or *View* (heard, falling as a guide),
//! in none *Hear* or *Off*: the full app's four roles ([`Role`]), with their pictures and words.
//! A song with lyrics has a row before the parts with the switch for the lyrics' strip under the
//! lanes.
//!
//! **It lies over the notes** as the menu's panels do, as wide as a phone's screen
//! ([`Sheet::MOST_PT`]), and scrolls when its rows are taller than the window. A row is one line
//! where the dialog is wide enough, and two (the name over the choices) on a phone in portrait;
//! nothing to press is smaller than the touch target.

use pm_display::ui::{Align, Glyph, Kind, Layer, Scale, SidePanel, Size, Style, theme};
use pm_display::{PartKind, PartLine, Role, Screen, Sheet, Text};
use sdl3::render::{FRect, WindowCanvas};
use sm_locale::Catalog;

use crate::lanes::{LANES, Setup};

/// What a press on the Parts dialog hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartsHit {
    /// The header's close button.
    Close,
    /// A part put in a lane, from 0, or in none.
    Lane(usize, Option<u8>),
    /// A part's role: muted, or heard again.
    Mute(usize),
    /// The lyrics' strip on or off.
    Lyrics,
    /// The dialog off its buttons: nothing.
    Inside,
}

/// What the dialog shows.
pub struct PartsView<'a> {
    /// Its title.
    pub title: &'a str,
    /// The words of the place no lane, under the choice.
    pub no_lane: &'a str,
    /// The words of the lyrics' row, and the switch's state; `None` for a song with no lyrics.
    pub lyrics: Option<(&'a str, bool)>,
    /// Each part's line: its name, kind and part color.
    pub lines: &'a [PartLine],
    /// Each part's lane and switches.
    pub setup: &'a Setup,
    /// `pm-display`'s words, the roles'.
    pub words: &'a Catalog,
    /// Points to pixels, and whether the screen is touched.
    pub scale: Scale,
}

/// The dialog laid out.
pub struct PartsLayout {
    /// Its frame: the background, the title and the close button.
    pub chrome: Layer<PartsHit>,
    /// Its rows, drawn clipped to [`PartsLayout::body`].
    pub rows: Layer<PartsHit>,
    /// The parts' pictures: where, which and in what color.
    kinds: Vec<(FRect, PartKind, pm_display::color::Rgb)>,
    /// Where it lies.
    pub panel: SidePanel,
    /// Where the rows show, under the header.
    pub body: FRect,
    /// How tall the rows are together: more than the body, and the dialog scrolls.
    pub content_h: f32,
}

/// The widest a part's name is let be before it shares its row with the choices, in points.
const NAME_LEAST_PT: f32 = 120.0;

impl PartsLayout {
    /// Lays the dialog out over `area` (the window less its safe area), scrolled down by
    /// `scroll` pixels, its text in `text`.
    #[must_use]
    pub fn new(text: &Text, view: &PartsView, area: FRect, scroll: f32) -> Self {
        let s = view.scale;
        let width = s.pt(Sheet::MOST_PT).min(area.w);
        let panel = SidePanel::at_right(area, width, s, true);
        let mut rows = Layer::new(s, pm_display::ui::THEME);
        let mut kinds = Vec::new();
        let t = s.target();
        let pad = s.pt(12.0);
        let gap = s.gap();
        let small = text.small().line_height();
        let (x, w) = (panel.body.x, panel.body.w);
        let top = panel.body.y - scroll;
        let mut y = top;
        if let Some((words, on)) = view.lyrics {
            let h = t + s.pt(12.0);
            rows.fill(FRect::new(x, y, w, h), theme::STAGE, s.pt(10.0));
            let inner = FRect::new(x + pad, y, w - 2.0 * pad, h);
            rows.switch(inner, on, PartsHit::Lyrics);
            // The whole row takes the press, as a finger means it.
            rows.push(
                FRect::new(x, y, w, h),
                Kind::Label {
                    text: String::new(),
                    size: Size::Small,
                    color: theme::INK,
                    align: Align::Left,
                },
                Some(PartsHit::Lyrics),
            );
            let switch_w = rows.switch_size().0;
            rows.label(
                FRect::new(inner.x, y, (inner.w - switch_w - gap).max(1.0), h),
                words,
                Size::Small,
                theme::INK,
                Align::Left,
            );
            y += h + s.pt(12.0);
        }
        let places: Vec<String> = (1..=LANES)
            .map(|l| l.to_string())
            .chain(std::iter::once(view.no_lane.to_owned()))
            .collect();
        let place_items: Vec<(&str, Option<Glyph>)> =
            places.iter().map(|p| (p.as_str(), None)).collect();
        // The segments share what is over evenly, so the narrowest ("1") gets the target when
        // each gets what it lacks of it.
        let narrowest = place_items
            .iter()
            .map(|&item| rows.segments_width(text, &[item]) - s.pt(4.0))
            .fold(f32::INFINITY, f32::min);
        let places_w = rows.segments_width(text, &place_items)
            + places.len() as f32 * (t - narrowest).max(0.0)
            + s.pt(4.0);
        let role_w = Role::ALL
            .iter()
            .map(|r| {
                pm_display::ui::button_width(text, s, &view.words.msg(r.key()), Some(r.glyph()))
            })
            .fold(t, f32::max);
        let controls_w = places_w + gap + role_w;
        let inner_w = w - 2.0 * pad;
        let side = s.pt(18.0);
        let one_line = inner_w - controls_w - gap - side - gap >= s.pt(NAME_LEAST_PT);
        let row_h = if one_line {
            t + s.pt(16.0)
        } else {
            small + t + s.pt(20.0)
        };
        if !view.lines.is_empty() {
            let group = FRect::new(x, y, w, row_h * view.lines.len() as f32);
            rows.fill(group, theme::STAGE, s.pt(10.0));
        }
        for (part, line) in view.lines.iter().enumerate() {
            let inner = FRect::new(x + pad, y, inner_w, row_h);
            if part > 0 {
                rows.fill(FRect::new(inner.x, y, inner.w, s.pt(1.0)), theme::LINE, 0.0);
            }
            let name_h = if one_line { row_h } else { small + s.pt(12.0) };
            let name_y = if one_line { y } else { y + s.pt(4.0) };
            kinds.push((
                FRect::new(inner.x, name_y + (name_h - side) / 2.0, side, side),
                line.kind,
                line.icon_color,
            ));
            let name_x = inner.x + side + gap;
            let name_w = if one_line {
                inner.w - controls_w - gap - side - gap
            } else {
                inner.w - side - gap
            };
            rows.label(
                FRect::new(name_x, name_y, name_w.max(1.0), name_h),
                &line.name,
                Size::Small,
                theme::INK,
                Align::Left,
            );
            let controls_y = if one_line {
                y + (row_h - t) / 2.0
            } else {
                y + name_h + s.pt(2.0)
            };
            let right = inner.x + inner.w;
            let lane = view.setup.lane_of(part);
            let chosen = Some(lane.map_or(usize::from(LANES), usize::from));
            let places_x = right - role_w - gap - places_w;
            rows.segments(
                text,
                FRect::new(places_x, controls_y - s.pt(2.0), places_w, t + s.pt(4.0)),
                (&place_items, chosen),
                |i| {
                    u8::try_from(i)
                        .ok()
                        .filter(|l| *l < LANES)
                        .map(|l| Screen::lane_color(l, LANES))
                },
                |i| {
                    let lane = u8::try_from(i).ok().filter(|l| *l < LANES);
                    PartsHit::Lane(part, lane)
                },
            );
            let role = view.setup.role(part).unwrap_or(Role::Heard);
            let style = match role {
                Role::Play => Style::Chip,
                Role::Shown => Style::PlainTint(theme::SHOWN),
                Role::Heard => Style::Chip,
                Role::Off => Style::PlainTint(theme::OFF),
            };
            rows.button(
                FRect::new(right - role_w, controls_y, role_w, t),
                (&view.words.msg(role.key()), Some(role.glyph())),
                style,
                matches!(role, Role::Play | Role::Shown | Role::Off),
                PartsHit::Mute(part),
            );
            y += row_h;
        }
        let content_h = y - top;
        let panel = panel.fit(content_h, s);
        let held = scroll.min((content_h - panel.body.h).max(0.0));
        rows.shift(scroll - held);
        for (rect, _, _) in &mut kinds {
            rect.y += scroll - held;
        }
        let mut chrome = Layer::new(s, pm_display::ui::THEME);
        let close = panel.header.x + panel.header.w - t;
        panel.lay_out(&mut chrome, view.title, panel.header.w - t);
        chrome.button(
            FRect::new(close, panel.header.y, t, t),
            ("", Some(Glyph::Close)),
            Style::Plain,
            false,
            PartsHit::Close,
        );
        // The rest of the dialog takes a press, so it does not fall to the notes under it.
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
            kinds,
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
    pub fn hit(&self, x: f32, y: f32) -> Option<PartsHit> {
        if let Some(hit) = self.chrome.hit(x, y) {
            return Some(hit);
        }
        if pm_display::ui::inside(self.body, x, y)
            && let Some(hit) = self.rows.hit(x, y)
        {
            return Some(hit);
        }
        self.covers(x, y).then_some(PartsHit::Inside)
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
        let drawn = (|| {
            self.rows.draw(canvas, text, pointer)?;
            for &(rect, kind, color) in &self.kinds {
                pm_display::draw_part_kind(canvas, rect, kind, color)?;
            }
            Ok(())
        })();
        canvas.set_clip_rect(previous);
        drawn
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(name: &str) -> PartLine {
        PartLine {
            name: name.into(),
            key: None,
            played: false,
            muted: false,
            solo: false,
            lane: 0,
            off_lane: false,
            color: None,
            icon_color: (200, 100, 100),
            sounding: None,
            sings: false,
            chords: false,
            kind: PartKind::Keys,
        }
    }

    fn lay_out(width: f32, setup: &Setup, scroll: f32) -> PartsLayout {
        let lines: Vec<PartLine> = (0..setup.len())
            .map(|i| line(&format!("Part {i}")))
            .collect();
        let view = PartsView {
            title: "Parts",
            no_lane: "None",
            lyrics: Some(("Lyrics", true)),
            lines: &lines,
            setup,
            words: pm_display::words::messages(sm_locale::Locale::English),
            scale: Scale::touch(3.0),
        };
        PartsLayout::new(
            &Text::debug(),
            &view,
            FRect::new(0.0, 0.0, width, 2400.0),
            scroll,
        )
    }

    fn find(layout: &PartsLayout, hit: PartsHit) -> FRect {
        layout
            .rows
            .widgets
            .iter()
            .chain(&layout.chrome.widgets)
            .find(|w| w.hit == Some(hit) && !matches!(w.kind, Kind::Label { .. }))
            .map(|w| w.rect)
            .unwrap_or_else(|| panic!("no {hit:?}"))
    }

    #[test]
    fn every_part_has_its_places_and_its_role_each_a_finger_s_size() {
        let mut setup = Setup::new(3);
        setup.put(1, Some(1));
        for width in [1179.0, 2556.0] {
            let layout = lay_out(width, &setup, 0.0);
            for part in 0..3 {
                for hit in [
                    PartsHit::Lane(part, Some(0)),
                    PartsHit::Lane(part, Some(1)),
                    PartsHit::Lane(part, None),
                    PartsHit::Mute(part),
                ] {
                    let r = find(&layout, hit);
                    assert!(r.h >= 132.0 - 0.5 && r.w >= 132.0 - 0.5, "{hit:?} is {r:?}");
                    assert_eq!(layout.hit(r.x + r.w / 2.0, r.y + r.h / 2.0), Some(hit));
                }
            }
            let r = find(&layout, PartsHit::Lyrics);
            assert_eq!(
                layout.hit(r.x + 2.0, r.y + r.h / 2.0),
                Some(PartsHit::Lyrics)
            );
        }
    }

    #[test]
    fn many_parts_scroll_and_a_press_on_the_dialog_stays_on_it() {
        let setup = Setup::new(30);
        let layout = lay_out(1179.0, &setup, 0.0);
        assert!(layout.max_scroll() > 0.0);
        let scrolled = lay_out(1179.0, &setup, 1.0e6);
        let last = find(&scrolled, PartsHit::Mute(29));
        assert!(last.y + last.h <= scrolled.body.y + scrolled.body.h + 0.5);
        let p = layout.panel.rect;
        assert_eq!(
            layout.hit(p.x + 4.0, p.y + p.h - 4.0),
            Some(PartsHit::Inside)
        );
        assert_eq!(layout.hit(p.x - 4.0, p.y + 4.0), None);
    }
}
