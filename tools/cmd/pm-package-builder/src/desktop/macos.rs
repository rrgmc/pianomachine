//! macOS: the bundle's icon is the window's, so there is nothing to give it.

use tao::window::WindowBuilder;

pub(super) fn with_icons(builder: WindowBuilder) -> WindowBuilder {
    builder
}
