//! An icon in the OS icon bar — the Windows notification area, the macOS menu bar — for a program
//! that starts a web server and then gets out of the way.
//!
//! **KaraokeMachine's `km-tray`, cut to the one menu PianoMachine needs**: the song library's
//! (`pm-library`'s `desktop` feature), which serves one page. So there is no `Pages`: the menu is
//! the address, *Show window* when there is one, *Open in browser*, and *Quit*.
//!
//! # The shape of it
//!
//! The caller owns the event loop; this crate owns the icon. [`build`] takes a plain closure and
//! calls it when somebody picks something, so **nothing here depends on `tao` or `wry`**: the shell
//! wires the closure to its own `EventLoopProxy`.
//!
//! Four things about the platforms are not obvious, as `km-tray` records:
//!
//! - **The icon must be created after the event loop is running**, not before it: `tray-icon` says
//!   so for macOS, where the earliest safe moment is `StartCause::Init`.
//! - **On Windows the picture comes out of the executable's own resources**, the ordinal
//!   `winresource` wrote (the program's `build.rs`). No decoder, and no second copy of the picture.
//! - **On macOS it is decoded** from a PNG, because a Mach-O has no resources to read back; that is
//!   the only reason for the `image` dependency, under a `cfg(target_os = "macos")` table.
//! - **A full-bleed tile is not a template image**, so the macOS menu bar draws it in color.
//!
//! Linux has no tray here, on the same terms as it has no window: `tray-icon`'s only backend there
//! links `libayatana-appindicator` at load time. [`build`] is still *present* on every platform and
//! answers with an error, so a caller needs no `#[cfg]` of its own.
//!
//! # The application menu
//!
//! **macOS also wants an application menu, and a shell without one has no ⌘Q**, nor ⌘C and ⌘V in
//! the page's own fields: `tao` sets no menu at all. [`install_app_menu`] is that menu, on macOS
//! only. It is in this crate because `muda`'s `MenuEvent::set_event_handler` takes one handler per
//! process and silently drops a second, so the tray and the menu share the one this crate installs,
//! and the menu's Quit is the same [`Command::Quit`] the tray sends.

// `id_of`, `command_for`, `tooltip` and `left_click` are reached only from the real `build` and from
// the tests, so on a platform with no icon bar they are dead in a non-test build; they are not moved
// inside a `#[cfg]` with `build` because they are the part worth testing on every platform.

/// What somebody asked the tray for.
///
/// Each maps onto something the shell can already do. `Quit` is the *same* shutdown the shell's
/// other exits take, not a second one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// Bring the window to the front. Only ever offered when there is one.
    Show,
    /// Open the served page in the platform's browser.
    OpenInBrowser,
    /// Stop the server and end the process.
    Quit,
}

/// One line of the menu, decided before any of it is built, so its shape is tested on a machine
/// with no icon bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    /// The address, drawn but not clickable: a label saying where the thing is.
    Address,
    /// A rule between groups.
    Separator,
    /// Something to pick.
    Command(Command),
}

/// The icon resource a program with one icon has: `winresource`'s `DEFAULT_APPLICATION_ICON_ID`,
/// which `set_icon` writes.
pub const ICON_ORDINAL: u16 = 1;

/// What to put in the bar.
#[derive(Debug, Clone)]
pub struct Spec {
    /// The product's name, as the tooltip says it.
    pub title: &'static str,
    /// Where the server is reached, shown at the top of the menu and in the tooltip.
    pub url: String,
    /// The product's own mark, as a PNG. Read on macOS and ignored on Windows, which has the same
    /// picture compiled into the executable already (resource [`ICON_ORDINAL`]).
    pub icon_png: &'static [u8],
    /// Whether this run has a window, and therefore whether `Show` is worth offering.
    pub has_a_window: bool,
}

/// The icon, for as long as it should be in the bar.
///
/// Dropping it takes the icon away, so a caller holds it for the life of the event loop. Not
/// `Send`: the icon belongs to the thread whose event loop created it.
pub struct Tray {
    _held: bar::Held,
}

/// The menu this spec asks for, top to bottom.
///
/// `Show` is **absent** rather than disabled when there is no window: a command that cannot work is
/// better missing than grayed out.
pub fn items_for(spec: &Spec) -> Vec<Item> {
    let mut items = vec![Item::Address, Item::Separator];
    if spec.has_a_window {
        items.push(Item::Command(Command::Show));
    }
    items.push(Item::Command(Command::OpenInBrowser));
    items.push(Item::Separator);
    items.push(Item::Command(Command::Quit));
    items
}

/// What a plain left click on the icon asks for, where the platform lets us say: the window when
/// there is one, else the page in the browser. Always something [`items_for`] offers.
#[cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]
fn left_click(spec: &Spec) -> Command {
    if spec.has_a_window {
        Command::Show
    } else {
        Command::OpenInBrowser
    }
}

/// One line of the macOS application menu bar, decided before any of it is built.
///
/// All but [`BarItem::Command`] are the platform's own actions, which AppKit routes to whatever has
/// focus, so none of them ends the process behind the event loop's back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarItem {
    /// A rule between groups.
    Separator,
    /// `About <product>`, which AppKit fills in from the bundle.
    About,
    /// `Hide <product>`.
    Hide,
    /// `Hide Others`.
    HideOthers,
    /// `Show All`.
    ShowAll,
    /// `Undo`.
    Undo,
    /// `Redo`.
    Redo,
    /// `Cut`.
    Cut,
    /// `Copy`.
    Copy,
    /// `Paste`.
    Paste,
    /// `Select All`.
    SelectAll,
    /// The one line that is this program's rather than the platform's.
    Command(Command),
}

/// The application submenu, top to bottom.
///
/// **It ends in [`Command::Quit`], not `muda`'s predefined Quit**: that one is `terminate:`, which
/// never asks the server to stop. A command routed the ordinary way makes ⌘Q the same exit as the
/// tray's Quit.
pub fn app_menu_items() -> Vec<BarItem> {
    vec![
        BarItem::About,
        BarItem::Separator,
        BarItem::Hide,
        BarItem::HideOthers,
        BarItem::ShowAll,
        BarItem::Separator,
        BarItem::Command(Command::Quit),
    ]
}

/// The Edit submenu, top to bottom: the platform's own editing actions, so ⌘C and ⌘V work in the
/// page's fields.
pub fn edit_menu_items() -> Vec<BarItem> {
    vec![
        BarItem::Undo,
        BarItem::Redo,
        BarItem::Separator,
        BarItem::Cut,
        BarItem::Copy,
        BarItem::Paste,
        BarItem::SelectAll,
    ]
}

/// A command's label in the macOS menu bar, where Quit names the product as macOS's own do.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn menu_bar_label(command: Command, app_name: &str) -> String {
    match command {
        Command::Quit => format!("Quit {app_name}"),
        Command::Show | Command::OpenInBrowser => label_of(command).to_owned(),
    }
}

/// A command's id in `muda`, which a picked item comes back with.
#[cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]
fn id_of(command: Command) -> &'static str {
    match command {
        Command::Show => "pm-tray.show",
        Command::OpenInBrowser => "pm-tray.browser",
        Command::Quit => "pm-tray.quit",
    }
}

/// Every command, for [`command_for`] and the tests.
#[cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]
const EVERY_COMMAND: [Command; 3] = [Command::Show, Command::OpenInBrowser, Command::Quit];

/// The command an id names; `None` for one neither menu made.
#[cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]
fn command_for(id: &str) -> Option<Command> {
    EVERY_COMMAND
        .into_iter()
        .find(|command| id_of(*command) == id)
}

/// The tooltip: what this is and where.
#[cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]
fn tooltip(title: &str, url: &str) -> String {
    format!("{title} — {url}")
}

/// A command's label in the tray's menu.
#[cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]
fn label_of(command: Command) -> &'static str {
    match command {
        Command::Show => "Show window",
        Command::OpenInBrowser => "Open in browser",
        Command::Quit => "Quit",
    }
}

#[cfg(any(windows, target_os = "macos"))]
#[path = "platform/bar.rs"]
mod bar;

#[cfg(not(any(windows, target_os = "macos")))]
#[path = "platform/no_bar.rs"]
mod bar;

#[cfg(windows)]
#[path = "platform/windows.rs"]
mod os;

#[cfg(target_os = "macos")]
#[path = "platform/macos.rs"]
mod os;

#[cfg(not(any(windows, target_os = "macos")))]
#[path = "platform/other.rs"]
mod os;

pub use bar::build;
pub use os::install_app_menu;

/// The macOS application menu, for as long as it should be there. Hold it for the life of the
/// event loop.
pub struct AppMenu {
    _menu: os::MenuHeld,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(has_a_window: bool) -> Spec {
        Spec {
            title: "PM Library",
            url: "http://192.168.1.42:7372/admin/".to_owned(),
            icon_png: &[],
            has_a_window,
        }
    }

    #[test]
    fn show_is_offered_only_when_there_is_something_to_show() {
        assert_eq!(
            items_for(&spec(true)),
            vec![
                Item::Address,
                Item::Separator,
                Item::Command(Command::Show),
                Item::Command(Command::OpenInBrowser),
                Item::Separator,
                Item::Command(Command::Quit),
            ]
        );
        assert!(!items_for(&spec(false)).contains(&Item::Command(Command::Show)));
    }

    #[test]
    fn a_left_click_asks_for_something_the_menu_offers() {
        for has_a_window in [true, false] {
            let spec = spec(has_a_window);
            assert!(items_for(&spec).contains(&Item::Command(left_click(&spec))));
        }
    }

    #[test]
    fn every_id_maps_back_to_the_command_that_carries_it() {
        for command in EVERY_COMMAND {
            assert_eq!(command_for(id_of(command)), Some(command));
        }
        assert_eq!(command_for(""), None);
        assert_eq!(command_for("km-tray.quit"), None);
    }

    #[test]
    fn the_application_menu_quits_the_way_the_tray_does() {
        let commands: Vec<Command> = app_menu_items()
            .into_iter()
            .chain(edit_menu_items())
            .filter_map(|item| match item {
                BarItem::Command(command) => Some(command),
                _ => None,
            })
            .collect();
        assert_eq!(commands, vec![Command::Quit]);
        assert_eq!(
            menu_bar_label(Command::Quit, "PM Library"),
            "Quit PM Library"
        );
        assert_eq!(label_of(Command::Quit), "Quit");
    }

    #[test]
    fn the_tooltip_says_what_this_is_and_where() {
        assert_eq!(
            tooltip("PM Library", "http://192.168.1.42:7372/admin/"),
            "PM Library — http://192.168.1.42:7372/admin/"
        );
    }
}
