//! PianoMachine's widgets: buttons, switches, choices of several, steppers, chips, a panel that
//! opens at the side, the pictures on them, and the text they are written in, drawn with SDL3's
//! 2D renderer in one set of colors.
//!
//! **Kept apart from the app as a library would be**: nothing here knows a song, a part or a
//! language. Labels arrive worded, the app adds the colors of its own meanings beside
//! [`widget::theme`], and an app's own pictures are its own [`Picture`] type. The look is fixed:
//! the theme is constants, not a value passed in.
//!
//! - [`widget`]: [`Scale`], the [`Layer`] widgets are laid out into, which draws them and answers
//!   clicks, and [`SidePanel`].
//! - [`glyph`]: the [`Glyph`]s, drawn on a 24-unit [`Grid`], and the [`Picture`] trait.
//! - [`shapes`]: the triangles everything is drawn from, in one call.
//! - [`text`]: [`Text`], a system font with fallbacks for other scripts, its strings kept as
//!   textures.
//! - [`color`]: [`Rgb`] and the arithmetic on it.

pub mod color;
pub mod glyph;
pub mod shapes;
pub mod text;
pub mod widget;

pub use crate::color::Rgb;
pub use crate::glyph::{Glyph, Grid, Picture};
pub use crate::shapes::Shapes;
pub use crate::text::{FontProblem, Text};
pub use crate::widget::{
    Align, Kind, Layer, Scale, SidePanel, Size, Style, Widget, button_width, chip_more_width,
    draw_debug_text_scaled, draw_label, fit, glyph_side, inside, stepper_width, theme, wrap,
    wrap_hints,
};
