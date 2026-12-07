//! Windows: the window's two icons, read out of the executable's own resources.

use tao::platform::windows::{IconExtWindows, WindowBuilderExtWindows};
use tao::window::{Icon, WindowBuilder};

/// Which resource holds the icon: `winresource`'s default icon id, which `build.rs`'s `set_icon`
/// writes.
const ICON_ORDINAL: u16 = 1;

/// Gives the window its icons. **Windows keeps two, and both have to be filled**, as
/// KaraokeMachine found: the small one for the title bar and the big one for the taskbar, both
/// read out of the executable's own icon; without one there (no `rc.exe`), the icon is drawn.
pub(super) fn with_icons(builder: WindowBuilder) -> WindowBuilder {
    let from_resource = |size| Icon::from_resource(ICON_ORDINAL, size).ok();
    let small = from_resource(Some(tao::dpi::PhysicalSize::new(16, 16)));
    let big = from_resource(None);
    let drawn = || {
        const SIZE: u32 = 32;
        Icon::from_rgba(crate::icon::rgba(SIZE), SIZE, SIZE)
            .map_err(|e| tracing::debug!("cannot draw the icon: {e}"))
            .ok()
    };
    builder
        .with_window_icon(small.or_else(drawn))
        .with_taskbar_icon(big.or_else(drawn))
}
