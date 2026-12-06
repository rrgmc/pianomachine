//! PianoMachine Pocket: a second, simpler app for picking a song and playing along, on phones and
//! on the desktops.
//!
//! ```text
//! pianomachine-pocket [--packages DIR]... [--song-folder DIR] [--locale TAG]
//!                     [--window WxH] [--touch on|off] [--phone portrait|landscape]
//! pianomachine-pocket --screenshot OUT.png|OUT.bmp [--search TEXT] [--song-language TAG]
//!                     [--song-language-list] [--song-folder-list] [--language-list] [--table] ...
//! ```
//!
//! **It opens on the song list, the full app's own** ([`pm_machine_core::song_list`]): the search,
//! the filters, the language chip, Open file and Folder, Recent and Favorites, laid out for the
//! window's width, one column of songs on a phone in portrait. A song chosen opens on the next
//! screen, All, which is a placeholder for now: its title and the way back.
//!
//! **Its screens are a [`Screen`] each**, the song list first: the loop hands each event to the
//! screen showing, and draws it. All and the lanes come as screens of their own.
//!
//! **Its settings are its own** (`pocket-settings.json`, beside the full app's `settings.json`):
//! the window, the language, Recent and the favorites folders. The data folder, with the packages
//! and the banks, is the full app's.
//!
//! `--window WxH`, `--touch on|off` and `--phone portrait|landscape` open the window at a size and
//! with the touch sizes for the run ([`pm_machine_core::form`]), a screenshot's too: `--phone
//! portrait` is an iPhone 15's screen.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use pm_display::icon::Program;
use pm_display::ui::Scale;
use pm_display::{BrowserHit, BrowserLayout, ChoiceHit, ChoiceList, Text};
use pm_machine_core::browser::Grid;
use pm_machine_core::form::Form;
use pm_machine_core::language::LanguageList;
use pm_machine_core::settings::{self, Settings, WindowRect};
use pm_machine_core::song_list::{self, ON_SCREEN_KEYBOARD, SongList, Told};
use pm_machine_core::window::{WINDOW_IS_FIXED, plain_window_rect};
use pm_machine_core::words::{self, say};
use pm_machine_core::{install_logging, opened, pacing, song_language, touch};
use sdl3::event::{Event, WindowEvent};
use sdl3::keyboard::{Keycode, Mod};
use sdl3::mouse::MouseButton;
use sdl3::pixels::Color;
use sdl3::render::WindowCanvas;

/// Pocket's settings file, beside the full app's `settings.json`.
pub const SETTINGS_FILE: &str = "pocket-settings.json";

/// The product's name, at the top left of the song list: not translated.
const PRODUCT: &str = "PianoMachine Pocket";

/// What the title bar says: the name and the version it was built from.
const WINDOW_TITLE: &str = concat!("PianoMachine Pocket ", env!("CARGO_PKG_VERSION"));

/// The text size, in points; multiplied by the display's scale.
const TEXT_PT: f32 = 20.0;

/// How long a notice stays on the screen.
const NOTICE_FOR: Duration = Duration::from_millis(2_500);

/// The `which` of a mouse event SDL made from a touch.
const TOUCH_MOUSE: u32 = u32::MAX;

const USAGE: &str = "usage: pianomachine-pocket [--packages DIR]... [--song-folder DIR] [--locale TAG]\n       \
                     pianomachine-pocket --screenshot OUT.png|OUT.bmp [--packages DIR]... [--search TEXT] \
                     [--song-language TAG] [--song-language-list] [--song-folder-list] [--language-list] [--table]\n       \
                     window, for a run or a screenshot: ";

/// The command line.
#[derive(Debug, Default)]
struct Args {
    /// Package folders from `--packages`, before `PM_PACKAGES` and the data folder's.
    packages: Vec<PathBuf>,
    /// The folder of loose MIDI and KAR files from `--song-folder`, for this run.
    song_folder: Option<PathBuf>,
    /// The language spoken for this run (`--locale`).
    locale: Option<String>,
    /// The window's size and touch sizes, when chosen for this run.
    form: Form,
    /// Where `--screenshot` writes the frame it draws.
    screenshot: Option<PathBuf>,
    /// The search a screenshot shows.
    search: String,
    /// The songs' language a screenshot shows (`--song-language`).
    song_language: Option<String>,
    /// Whether a screenshot shows the list of the songs' languages open.
    song_language_list: bool,
    /// Whether a screenshot shows the folders list open.
    song_folder_list: bool,
    /// Whether a screenshot shows the list of the languages spoken open.
    language_list: bool,
    /// Whether a screenshot shows the songs as a table.
    table: bool,
}

fn parse_args(arguments: impl IntoIterator<Item = std::ffi::OsString>) -> Result<Args> {
    let mut args = Args::default();
    let mut it = arguments.into_iter();
    while let Some(arg) = it.next() {
        let Some(option) = arg.to_str() else {
            bail!("an argument is not text: {}", arg.to_string_lossy());
        };
        if args.form.option(option, || it.next())? {
            continue;
        }
        let mut value = |what: &str| -> Result<String> {
            it.next()
                .and_then(|v| v.into_string().ok())
                .with_context(|| format!("{option} needs {what}"))
        };
        match option {
            "--packages" => args.packages.push(value("a folder")?.into()),
            "--song-folder" => args.song_folder = Some(value("a folder")?.into()),
            "--locale" => args.locale = Some(value("a language, such as pt-BR")?),
            "--screenshot" => args.screenshot = Some(value("a file")?.into()),
            "--search" => args.search = value("the text to search")?,
            "--song-language" => args.song_language = Some(value("a language, such as pt")?),
            "--song-language-list" => args.song_language_list = true,
            "--song-folder-list" => args.song_folder_list = true,
            "--language-list" => args.language_list = true,
            "--table" => args.table = true,
            "-h" | "--help" => {
                println!("{USAGE}{}", pm_machine_core::form::USAGE);
                std::process::exit(0);
            }
            _ => bail!("unknown option {option}"),
        }
    }
    Ok(args)
}

/// A song chosen from the list: what All shows.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Chosen {
    /// Its title, or a loose file's name.
    title: String,
    /// Its artist, when known.
    artist: Option<String>,
}

/// The screen showing. Each has its own events and its own picture; All and the lanes are added
/// here as they are built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Screen {
    /// The song list, where Pocket opens.
    Songs,
    /// The song chosen, in one lane: for now a placeholder with its title and the way back.
    All,
}

/// Pocket's state.
struct Pocket {
    /// The screen showing.
    screen: Screen,
    /// The song chosen last, which All shows.
    chosen: Option<Chosen>,
    /// The song list.
    songs: SongList,
    /// What the person chose, written when they change it.
    settings: Settings,
    /// The font.
    text: Text,
    /// Points to pixels, and whether the screen is touched.
    scale: Scale,
    /// Problems to show on the song list: the folders, the font.
    problems: Vec<String>,
    /// Why the last song did not open, until one does.
    song_problem: Option<String>,
    /// A short notice and when it was given, shown for [`NOTICE_FOR`].
    notice: Option<(String, Instant)>,
    /// The list of languages spoken open (Ctrl+L), if it is.
    language_list: Option<LanguageList>,
    /// Where the mouse is, in pixels; `None` once it leaves the window.
    pointer: Option<(f32, f32)>,
    /// A finger down over the song list, until it is lifted: see [`touch`].
    touch: Option<touch::Press>,
    /// What a finger flung keeps scrolling, until it stops.
    fling: Option<touch::Fling>,
    /// The window's size in pixels as last seen.
    size: (f32, f32),
}

impl Pocket {
    /// Does what the song list told since it was last asked.
    fn heed(&mut self) {
        for told in self.songs.take_told() {
            match told {
                Told::Notice(text) => self.notify(text),
                Told::Problem(why) => self.song_problem = Some(why),
                Told::Fine => self.song_problem = None,
                Told::Problems(problems) => self.problems.extend(problems),
                Told::Browse => self.screen = Screen::Songs,
                Told::Back if self.chosen.is_some() => self.screen = Screen::All,
                Told::Back => {}
                Told::Open => self.open_selected(),
                Told::Load(path) => self.load(&path),
            }
        }
    }

    /// Shows `text` briefly.
    fn notify(&mut self, text: String) {
        self.notice = Some((text, Instant::now()));
    }

    /// Opens the song selected in the list in All, and puts it first in Recent.
    fn open_selected(&mut self) {
        let Some(index) = self.songs.browser.selected_song() else {
            return;
        };
        let song = &self.songs.catalog.songs[index];
        self.chosen = Some(Chosen {
            title: song.title.clone(),
            artist: song.artist.clone(),
        });
        tracing::info!(title = song.title, "song chosen");
        self.songs.opened(index, &mut self.settings);
        self.song_problem = None;
        self.songs.added = None;
        self.screen = Screen::All;
    }

    /// Opens a loose MIDI or KAR file in All.
    fn load(&mut self, path: &Path) {
        let title = path.file_stem().map_or_else(
            || path.display().to_string(),
            |n| n.to_string_lossy().into(),
        );
        tracing::info!(file = %path.display(), "file chosen");
        self.chosen = Some(Chosen {
            title,
            artist: None,
        });
        self.song_problem = None;
        self.songs.added = None;
        self.screen = Screen::All;
    }

    /// Opens a file handed to Pocket from outside: a package is added to the list, anything else
    /// opened as a loose song.
    fn open(&mut self, path: &Path) {
        if opened::is_package(path) {
            self.songs.add_package(path, &self.settings);
            self.heed();
        } else {
            self.load(path);
        }
    }

    /// Whether typing is wanted now: always on a computer; on a device only while the search was
    /// tapped or a folder is named, as the on-screen keyboard covers half the screen.
    fn wants_text(&self) -> bool {
        !ON_SCREEN_KEYBOARD
            || self.songs.naming_folder()
            || (self.screen == Screen::Songs
                && self.songs.search_typing
                && self.language_list.is_none()
                && !self.songs.list_open())
    }

    /// Whether a list is open over the screen.
    fn list_open(&self) -> bool {
        self.language_list.is_some() || self.songs.list_open()
    }

    /// The list open to pick from, as the screen draws it: the languages spoken over the song
    /// list's own.
    fn choices(&self) -> Option<ChoiceList> {
        match &self.language_list {
            Some(list) => Some(list.view()),
            None => self.songs.choices(),
        }
    }

    /// The song list's layout in the window.
    fn layout(&self) -> BrowserLayout {
        self.songs.layout(
            &self.text,
            self.size,
            self.scale,
            self.settings.display.song_table,
            self.chosen.is_some(),
        )
    }

    /// The songs in view.
    fn grid(&self) -> Grid {
        let layout = self.layout();
        Grid {
            cols: layout.cols,
            rows: layout.rows,
        }
    }

    /// Every problem to show on the song list.
    fn messages(&self) -> Vec<String> {
        let mut messages = self.problems.clone();
        messages.extend(self.song_problem.clone());
        messages
    }

    // -- Input -----------------------------------------------------------------------------------

    /// A key pressed, with `keymod` held. Returns `false` to quit.
    fn key(&mut self, key: Keycode, keymod: Mod) -> bool {
        if self.language_key(key, keymod) {
            return true;
        }
        let taken = self.songs.favorites_key(key, &mut self.settings);
        self.heed();
        if taken {
            return true;
        }
        match self.screen {
            Screen::Songs => {
                let grid = self.grid();
                let back = self.chosen.is_some();
                let going = self.songs.key(key, keymod, grid, back, &mut self.settings);
                self.heed();
                going
            }
            Screen::All => {
                if matches!(key, Keycode::Escape | Keycode::Backspace | Keycode::Tab) {
                    self.screen = Screen::Songs;
                }
                true
            }
        }
    }

    /// A key while the language list may be open on the song list, or Ctrl+L to open it. Returns
    /// whether the key was taken: the open list takes every key.
    fn language_key(&mut self, key: Keycode, keymod: Mod) -> bool {
        let ctrl = keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD);
        let Some(list) = &mut self.language_list else {
            if key == Keycode::L && ctrl && self.screen == Screen::Songs {
                self.language_list = Some(LanguageList::new(self.settings.locale.as_deref()));
                return true;
            }
            return false;
        };
        match key {
            Keycode::Up => list.move_by(-1),
            Keycode::Down => list.move_by(1),
            Keycode::PageUp | Keycode::Home => list.move_by(isize::MIN / 2),
            Keycode::PageDown | Keycode::End => list.move_by(isize::MAX / 2),
            Keycode::Return | Keycode::KpEnter => {
                let line = list.selected();
                self.pick_language(line);
            }
            Keycode::Escape => self.language_list = None,
            Keycode::L if ctrl => self.language_list = None,
            _ => {}
        }
        true
    }

    /// Chooses line `line` of the language list, remembers it and closes the list.
    fn pick_language(&mut self, line: usize) {
        self.language_list = None;
        let Some(choice) = LanguageList::choice(line) else {
            return;
        };
        let tag = choice.map(|locale| locale.tag().to_owned());
        words::set_locale(words::chosen_or_system(tag.as_deref()));
        self.settings.locale = tag;
        self.settings.save();
        self.notify(say("language-chosen"));
    }

    /// A left click, or a tap, at `(x, y)` in pixels.
    fn left_press(&mut self, (x, y): (f32, f32)) {
        match self.screen {
            Screen::Songs => {
                if let Some(list) = &self.language_list {
                    let view = list.view();
                    let hit = pm_display::browser_choice_hit(
                        &self.text,
                        (self.size, self.scale),
                        &view,
                        x,
                        y,
                    );
                    match hit {
                        ChoiceHit::Item(line) => self.pick_language(line),
                        ChoiceHit::Outside => self.language_list = None,
                        ChoiceHit::Inside => {}
                    }
                } else if let Some(menu) = &self.songs.favorites_menu {
                    let view = menu.view(&self.songs.browser.folders);
                    let hit = pm_display::browser_choice_hit(
                        &self.text,
                        (self.size, self.scale),
                        &view,
                        x,
                        y,
                    );
                    self.songs.favorites_click(hit, &mut self.settings);
                } else {
                    let layout = self.layout();
                    self.songs
                        .click(&self.text, &layout, (x, y), &mut self.settings);
                }
                self.heed();
            }
            // Anywhere on the placeholder goes back to the songs.
            Screen::All => self.screen = Screen::Songs,
        }
    }

    /// The mouse wheel turned `steps`, up positive.
    fn wheel(&mut self, steps: isize) {
        if let Some(list) = &mut self.language_list {
            list.move_by(-steps);
        } else if self.songs.choices_wheel(steps) {
            // An open list took it.
        } else if self.screen == Screen::Songs {
            let grid = self.grid();
            self.songs.browser.scroll_by(-steps, grid);
        }
    }

    /// The pixels a dragging finger moves for one line of what it scrolls.
    fn drag_line(&self) -> f32 {
        if self.screen == Screen::Songs && !self.list_open() {
            self.layout().row_height()
        } else {
            self.text.line_height() + 8.0
        }
    }

    /// A finger dragged `lines` lines, down when positive: scrolls the open list or the songs.
    fn drag_scroll(&mut self, lines: isize) {
        self.wheel(lines);
    }

    // -- Drawing ---------------------------------------------------------------------------------

    /// Draws the screen showing.
    fn draw(&self, canvas: &mut WindowCanvas) -> Result<(), sdl3::Error> {
        match self.screen {
            Screen::Songs => {
                let layout = self.layout();
                let notice = self
                    .notice
                    .as_ref()
                    .filter(|(_, at)| at.elapsed() < NOTICE_FOR)
                    .map(|(notice, _)| notice.as_str());
                let typing = self.wants_text() && self.language_list.is_none() && {
                    let s = &self.songs;
                    s.language_list.is_none() && s.folder_list.is_none() && s.preview.is_none()
                };
                let shown = song_list::Shown {
                    product: PRODUCT,
                    scale: self.scale,
                    back: self.chosen.is_some(),
                    typing,
                    messages: self.messages(),
                    notice,
                    choices: self.choices(),
                    pointer: self.pointer,
                    battery: None,
                };
                self.songs.draw(canvas, &self.text, &layout, shown)
            }
            Screen::All => self.draw_all(canvas),
        }
    }

    /// All, for now: the song's title and artist in the middle, and how to go back.
    fn draw_all(&self, canvas: &mut WindowCanvas) -> Result<(), sdl3::Error> {
        canvas.set_draw_color(Color::RGB(14, 16, 22));
        canvas.clear();
        let (w, h) = self.size;
        let pad = self.scale.pt(24.0);
        let mut lines: Vec<(&str, Color, &Text)> = Vec::new();
        let chosen = self.chosen.as_ref();
        if let Some(chosen) = chosen {
            lines.push((&chosen.title, Color::RGB(235, 238, 245), &self.text));
            if let Some(artist) = &chosen.artist {
                lines.push((artist, Color::RGB(150, 156, 170), self.text.small()));
            }
        }
        let soon = say("pocket-all-soon");
        lines.push((&soon, Color::RGB(150, 156, 170), self.text.small()));
        let gap = self.scale.pt(12.0);
        let total: f32 = lines
            .iter()
            .map(|(_, _, t)| t.line_height() + gap)
            .sum::<f32>()
            - gap;
        let mut y = (h - total) / 2.0;
        for (line, color, text) in lines {
            // A line too wide for the window is drawn smaller rather than cut.
            let width = text.width(line);
            let room = (w - 2.0 * pad).max(1.0);
            let shrink = (room / width.max(1.0)).min(1.0);
            let x = (w - width * shrink) / 2.0;
            text.draw_scaled(canvas, line, x, y, color, shrink)?;
            y += text.line_height() * shrink + gap;
        }
        Ok(())
    }
}

/// Runs Pocket on the process's command line: what both executables do.
pub fn main() -> Result<()> {
    install_logging();
    settings::use_file_name(SETTINGS_FILE);
    let args = parse_args(std::env::args_os().skip(1))?;
    // A screenshot draws what a new install would, whatever this person has chosen.
    let settings = if args.screenshot.is_some() {
        Settings::default()
    } else {
        Settings::load()
    };
    run(settings, args)
}

/// Where Pocket's window opens: where it was left, or, the first time, at an iPhone 15's size in
/// portrait, the phone it is made for.
fn first_rect(settings: &Settings) -> WindowRect {
    let saved = settings.display.window_rect();
    if saved == Settings::default().display.window_rect() {
        let (width, height) = pm_machine_core::form::IPHONE_15;
        return WindowRect {
            position: None,
            width,
            height,
        };
    }
    saved
}

/// Runs Pocket with `settings` and the switches in `args`, until it is closed.
fn run(mut settings: Settings, args: Args) -> Result<()> {
    words::set_locale(words::chosen_or_system(
        args.locale.as_deref().or(settings.locale.as_deref()),
    ));
    let started = pm_machine_core::window::start(
        WINDOW_TITLE,
        Program::Pocket,
        first_rect(&settings),
        &args.form,
        // A phone turns: the layout is taken from the window's shape.
        "Portrait LandscapeLeft LandscapeRight",
    )?;
    let video = started.video;
    let mut canvas = started.canvas;
    let mut events = started.events;
    let mut windowed = started.windowed;
    let (text, font_problem) = pm_display::text::system(TEXT_PT * started.scale);
    let (songs, mut problems) =
        SongList::open(&mut settings, &args.packages, args.song_folder.clone());
    problems.extend(font_problem.map(|problem| {
        pm_display::text::said(&problem, pm_display::words::messages(words::locale()))
    }));
    let size = canvas
        .output_size()
        .map_or((393.0, 852.0), |(w, h)| (w as f32, h as f32));
    let mut pocket = Pocket {
        screen: Screen::Songs,
        chosen: None,
        songs,
        settings,
        text,
        scale: Scale::new(started.scale, args.form.touch()),
        problems,
        song_problem: None,
        notice: None,
        language_list: None,
        pointer: None,
        touch: None,
        fling: None,
        size,
    };

    if let Some(out) = &args.screenshot {
        return screenshot(&mut canvas, &mut pocket, &args, out);
    }
    pocket.songs.check_songs();

    let text_input = video.text_input();
    let mut pacing = pacing::Pacing::default();
    'running: loop {
        let wants_text = pocket.wants_text();
        if wants_text != text_input.is_active(canvas.window()) {
            if wants_text {
                text_input.start(canvas.window());
            } else {
                text_input.stop(canvas.window());
            }
        }
        let mut had_events = false;
        for event in events.poll_iter() {
            had_events = true;
            if let Ok((w, h)) = canvas.output_size() {
                pocket.size = (w as f32, h as f32);
            }
            // Mouse positions are in window points; the screens lay out in pixels.
            let (points_w, _) = canvas.window().size();
            let px = pocket.size.0 / points_w.max(1) as f32;
            match event {
                Event::Quit { .. } => break 'running,
                Event::KeyDown {
                    keycode: Some(key),
                    keymod,
                    ..
                } => {
                    if !pocket.key(key, keymod) {
                        break 'running;
                    }
                }
                Event::TextInput { text, .. } if pocket.songs.naming_folder() => {
                    pocket.songs.type_folder_name(&text);
                }
                Event::TextInput { text, .. }
                    if pocket.screen == Screen::Songs && !pocket.list_open() =>
                {
                    pocket.songs.type_text(&text);
                }
                Event::MouseWheel { y, .. } => pocket.wheel(y.round() as isize),
                Event::MouseButtonDown {
                    mouse_btn: MouseButton::Left,
                    which,
                    x,
                    y,
                    ..
                } => {
                    let at = (x * px, y * px);
                    pocket.fling = None;
                    // A finger on the scroll bar drags it, as the mouse does.
                    let on_bar = pocket.screen == Screen::Songs
                        && !pocket.list_open()
                        && pocket.layout().hit(0, at.0, at.1) == Some(BrowserHit::Scrollbar);
                    if which == TOUCH_MOUSE && !on_bar && pocket.screen == Screen::Songs {
                        pocket.touch = Some(touch::Press::new(at, Instant::now()));
                    } else {
                        pocket.left_press(at);
                    }
                }
                Event::MouseMotion { x, y, .. } => {
                    pocket.pointer = Some((x * px, y * px));
                    let line = pocket.drag_line();
                    let slop = touch::SLOP_POINTS * px;
                    let lines = pocket
                        .touch
                        .as_mut()
                        .map_or(0, |p| p.moved(y * px, Instant::now(), line, slop));
                    if lines != 0 {
                        pocket.drag_scroll(lines);
                    }
                    if pocket.songs.scroll_grab.is_some() && pocket.screen == Screen::Songs {
                        let layout = pocket.layout();
                        pocket.songs.drag_scrollbar(&layout, y * px);
                    }
                }
                Event::MouseButtonUp {
                    mouse_btn: MouseButton::Left,
                    ..
                } => {
                    // A touch that did not become a drag is the tap it waited to be.
                    if let Some(press) = pocket.touch.take() {
                        if press.dragged {
                            let line = pocket.drag_line();
                            pocket.fling = press.fling(Instant::now(), line, pocket.scale.pt(1.0));
                        } else {
                            pocket.left_press(press.start);
                        }
                    }
                    pocket.songs.scroll_grab = None;
                }
                Event::Window {
                    win_event: WindowEvent::MouseLeave,
                    ..
                } => pocket.pointer = None,
                Event::Window {
                    win_event: WindowEvent::Moved(..) | WindowEvent::Resized(..),
                    ..
                } => {
                    if let Some(rect) = plain_window_rect(&canvas) {
                        windowed = rect;
                    }
                }
                Event::DropFile { filename, .. } => {
                    pocket.open(&opened::dropped_path(&filename));
                }
                _ => {}
            }
        }
        pocket.songs.ask(canvas.window(), &mut pocket.settings);
        pocket.heed();
        pocket.songs.collect_checks();
        if let Some(fling) = &mut pocket.fling {
            match fling.step(Instant::now()) {
                Some(0) => {}
                Some(lines) => pocket.drag_scroll(lines),
                None => pocket.fling = None,
            }
        }
        let busy = had_events || pocket.fling.is_some() || pocket.touch.is_some();
        let shown = pacing::Shown {
            position_us: 0,
            playing: false,
            held: (0, 0),
        };
        if !pacing.draw(Instant::now(), busy, shown) {
            std::thread::sleep(pacing::REST);
            continue;
        }
        if let Ok((w, h)) = canvas.output_size() {
            pocket.size = (w as f32, h as f32);
        }
        pocket.draw(&mut canvas).context("drawing")?;
        if !canvas.present() {
            // Without vsync, keep the loop from spinning.
            std::thread::sleep(Duration::from_millis(8));
        }
    }
    // Where the window was, written down so it opens there next time; not a size given for the
    // run, nor a device's, which fills the screen.
    if !WINDOW_IS_FIXED && args.form.size.is_none() {
        if let Some(rect) = plain_window_rect(&canvas) {
            windowed = rect;
        }
        if pocket.settings.display.window_rect() != windowed {
            pocket.settings.display.set_window_rect(windowed);
            pocket.settings.save();
        }
    }
    Ok(())
}

/// Draws one frame of the song list into `out`, with the lists asked for open, and returns.
fn screenshot(
    canvas: &mut WindowCanvas,
    pocket: &mut Pocket,
    args: &Args,
    out: &Path,
) -> Result<()> {
    // Every song checked first, so the screenshot shows those that do not play.
    pocket.songs.check_songs_now();
    let catalog = &pocket.songs.catalog;
    pocket.songs.browser.set_query(catalog, args.search.clone());
    pocket
        .songs
        .browser
        .set_language(&pocket.songs.catalog, args.song_language.clone());
    if args.song_folder_list {
        pocket.songs.open_folder_list(&pocket.settings);
    }
    if args.song_language_list {
        pocket.songs.language_list = Some(song_language::SongLanguageList::new(
            pocket.songs.catalog.languages(),
            pocket.songs.browser.language.as_deref(),
        ));
    }
    if args.language_list {
        pocket.language_list = Some(LanguageList::new(args.locale.as_deref()));
    }
    pocket.settings.display.song_table = args.table;
    pocket.draw(canvas).context("drawing")?;
    pm_machine_core::window::save_frame(canvas, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(line: &[&str]) -> Result<Args> {
        parse_args(line.iter().map(std::ffi::OsString::from))
    }

    #[test]
    fn the_command_line_reads_the_song_list_and_the_window() {
        let a = args(&[
            "--phone",
            "landscape",
            "--search",
            "bach",
            "--packages",
            "p",
        ])
        .unwrap();
        assert_eq!(a.form.size, Some((852, 393)));
        assert!(a.form.touch());
        assert_eq!(a.search, "bach");
        assert_eq!(a.packages, vec![PathBuf::from("p")]);
        assert!(args(&["--nothing"]).is_err());
        assert!(args(&["--search"]).is_err());
    }

    #[test]
    fn pocket_opens_phone_sized_the_first_time_and_where_it_was_left_after() {
        let mut settings = Settings::default();
        assert_eq!(first_rect(&settings).width, 393);
        settings.display.set_window_rect(WindowRect {
            position: Some((10, 20)),
            width: 500,
            height: 900,
        });
        assert_eq!(first_rect(&settings).width, 500);
    }
}
