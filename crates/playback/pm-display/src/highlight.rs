//! The highlight a television's remote moves: which of a screen's buttons the arrows are on, and
//! the ring drawn round it.
//!
//! The highlight is a hit (a [`crate::FrameHit`], a [`crate::SideHit`], a
//! [`crate::BrowserHit`]), not an index, so it outlives the layout it was found in: every screen
//! is laid out again each frame, and a button may come and go under it (the loop's Start becoming
//! End and Clear). The arrows move it with `sm-ui`'s own D-pad focus ([`Layer::move_focus`]) over
//! the buttons a screen lets the remote reach ([`step`]); [`draw`] rings it, whatever the widget is
//! (a seek bar or a search field draws no focus of its own). See [the
//! decision](../../../docs/decisions/interface.md#on-a-television-the-remote-plays-the-song-and-reaches-practice-and-the-views).

use sdl3::render::{FRect, WindowCanvas};

use crate::ui::{Direction, Layer, Scale, Shapes, inside};

/// Where the highlight goes from `from` one step `direction`, among the pressable widgets of
/// `layers` that `allowed` lets the remote reach and that lie in `room` (a panel's rows scrolled
/// out of it are not reached); `None` where there is nothing that way, or `from` is not among
/// them. The nearest in that direction wins, a widget on the same row or column before one on a
/// slant, as `sm-ui`'s focus moves.
#[must_use]
pub fn step<H: Copy + PartialEq>(
    layers: &[&Layer<H>],
    room: Option<FRect>,
    from: H,
    direction: Direction,
    allowed: impl Fn(H) -> bool,
) -> Option<H> {
    let scale = layers.first().map_or_else(Scale::default, |l| l.scale);
    let mut reached: Layer<H> = Layer::new(scale, crate::ui::THEME);
    for widget in layers.iter().flat_map(|l| &l.widgets) {
        let Some(hit) = widget.hit.filter(|&h| allowed(h)) else {
            continue;
        };
        let r = widget.rect;
        if room.is_some_and(|room| !inside(room, r.x + r.w / 2.0, r.y + r.h / 2.0)) {
            continue;
        }
        // Each hit once: the first widget that answers it, as a click finds it.
        if reached.widgets.iter().any(|w| w.hit == Some(hit)) {
            continue;
        }
        reached.push(r, widget.kind.clone(), Some(hit));
    }
    let at = reached.widgets.iter().position(|w| w.hit == Some(from))?;
    reached.restore_focus(Some(at));
    if reached.move_focus(direction) {
        reached.activate()
    } else {
        None
    }
}

/// Where the first widget of `layers` that answers `hit` lies; `None` where none does.
#[must_use]
pub fn rect_of<H: Copy + PartialEq>(layers: &[&Layer<H>], hit: H) -> Option<FRect> {
    layers
        .iter()
        .flat_map(|l| &l.widgets)
        .find(|w| w.hit == Some(hit))
        .map(|w| w.rect)
}

/// The widget of `layers` that `allowed` lets the remote reach nearest `at`: where the highlight
/// goes when the button it was on has gone.
#[must_use]
pub fn nearest<H: Copy + PartialEq>(
    layers: &[&Layer<H>],
    at: (f32, f32),
    allowed: impl Fn(H) -> bool,
) -> Option<H> {
    let distance = |r: FRect| {
        let (dx, dy) = (r.x + r.w / 2.0 - at.0, r.y + r.h / 2.0 - at.1);
        dx * dx + dy * dy
    };
    layers
        .iter()
        .flat_map(|l| &l.widgets)
        .filter_map(|w| w.hit.filter(|&h| allowed(h)).map(|h| (h, distance(w.rect))))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(hit, _)| hit)
}

/// Rings `rect`, the widget highlighted, in the theme's focus color; `taken`, a seek bar the
/// arrows move along, in a heavier ring.
pub fn draw(
    canvas: &mut WindowCanvas,
    rect: FRect,
    scale: Scale,
    taken: bool,
) -> Result<(), sdl3::Error> {
    let width = scale.pt(if taken { 5.0 } else { 3.0 });
    let out = scale.pt(2.0);
    let ring = FRect::new(
        rect.x - out,
        rect.y - out,
        rect.w + 2.0 * out,
        rect.h + 2.0 * out,
    );
    let mut pen = Shapes::default();
    pen.rounded_outline(ring, scale.pt(8.0), width, crate::ui::THEME.focus);
    pen.draw(canvas)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::{Glyph, Style};

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Hit {
        A,
        B,
        C,
        Skipped,
        Below,
    }

    /// Three buttons in a row, one passed over between the first two, and one under the row.
    fn row() -> Layer<Hit> {
        let mut layer = Layer::new(Scale::mouse(1.0), crate::ui::THEME);
        for (x, hit) in [
            (0.0, Hit::A),
            (50.0, Hit::Skipped),
            (100.0, Hit::B),
            (200.0, Hit::C),
        ] {
            let rect = FRect::new(x, 0.0, 40.0, 30.0);
            layer.button(rect, ("", Some(Glyph::Play)), Style::Plain, false, hit);
        }
        let under = FRect::new(190.0, 100.0, 40.0, 30.0);
        layer.button(
            under,
            ("", Some(Glyph::Play)),
            Style::Plain,
            false,
            Hit::Below,
        );
        layer
    }

    #[test]
    fn the_arrows_pass_over_what_the_remote_does_not_reach() {
        let layer = row();
        let reached = |h: Hit| h != Hit::Skipped;
        let go = |from, direction| step(&[&layer], None, from, direction, reached);
        assert_eq!(go(Hit::A, Direction::Right), Some(Hit::B));
        assert_eq!(go(Hit::B, Direction::Right), Some(Hit::C));
        assert_eq!(go(Hit::C, Direction::Right), None, "no wrapping");
        assert_eq!(go(Hit::B, Direction::Left), Some(Hit::A));
        assert_eq!(go(Hit::C, Direction::Down), Some(Hit::Below));
        assert_eq!(go(Hit::Below, Direction::Up), Some(Hit::C));
        assert_eq!(go(Hit::Skipped, Direction::Right), None, "not reached");
    }

    #[test]
    fn a_widget_out_of_the_room_is_not_reached() {
        let layer = row();
        let room = FRect::new(0.0, 0.0, 400.0, 50.0);
        let reached = step(&[&layer], Some(room), Hit::C, Direction::Down, |_| true);
        assert_eq!(reached, None);
    }

    #[test]
    fn a_button_gone_gives_the_highlight_to_the_nearest() {
        let layer = row();
        let reached = |h: Hit| h != Hit::Skipped;
        assert_eq!(nearest(&[&layer], (60.0, 10.0), reached), Some(Hit::A));
        assert_eq!(nearest(&[&layer], (210.0, 90.0), reached), Some(Hit::Below));
        assert_eq!(rect_of(&[&layer], Hit::B).map(|r| r.x), Some(100.0));
    }
}
