//! The remote's song list: the other app's, laid out and drawn by `pm-display`'s own
//! [`BrowserLayout`] and [`draw_browser`], as this app's own song list is, from what the API says.
//!
//! **Not `SongList`**: that one is the whole of this app's list over its catalog (the songs as
//! indices into `Catalog::songs`, Recent and the favorites in the shared file, the settings, the
//! system's dialogs). Here the songs are the other app's, a page at a time, so this keeps what the
//! screen needs and borrows the pieces that are only views: the layout and its hits, the
//! favorites folders' lists ([`Menu`]), the language and the filter lists.
//!
//! - **Paged**: `GET /songs` a hundred at a time ([`PAGE`]), the page in view and the next one a
//!   little before it is reached, never the whole list. A page answered for a list since changed
//!   (another search, filter or language) is dropped by its generation.
//! - **The search** is typed here and sent as `q` once it rests ([`SEARCH_REST`]), so typing does
//!   not send a request a letter.
//! - **The filters** are the app's chips: All, Recent, each package and the folder of loose files
//!   (`GET /packages`), each favorites folder (`library.folders`), and the language
//!   (`GET /songs/languages`).
//! - **A tap opens the song** on the other app (`POST /songs/open`), shown at once through the
//!   copy; *Back to the song* is `PUT /song/browsing`; the title row's Leave leaves.
//! - **A star** opens the song's folders list, as on the app; putting it in a folder or taking it
//!   out shows on its row at once and is sent (`POST /favorites/folders/{folder}/songs`); the row
//!   keeps it until a page asked after the copy reached the reply's version has it. A folder's own
//!   list offers Rename and Delete, nothing of this device's files or codes.
//! - **The `library` event** (a star, a folder, Recent, a package) asks again for the pages in view,
//!   keeping the place.
//!
//! What the app's list does that a remote must not (open a file, choose a folder of files, install,
//! import or export favorites, show a folder's QR code) is not offered.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::time::{Duration, Instant};

use pm_api::dto::{LanguageDto, LibraryDto, PackageDto, SongDto, SongPageDto, SongRowDto};
use pm_display::{
    BrowserFrame, BrowserHit, BrowserLayout, BrowserRow, BrowserView, ChoiceHit, ChoiceList,
    SongFilter, browser_choice_hit, draw_browser,
};
use sdl3::keyboard::{Keycode, Mod};
use sdl3::render::WindowCanvas;
use serde_json::json;
use sm_locale::FluentValue;

use super::client::{Answer, Answered, Failure, Reply, Request};
use super::{Look, Outcome, Remote, Shown};
use crate::favorites_menu::{Line, Menu, Naming};
use crate::settings::FavoriteFolder;
use crate::song_filter::{FilterList, Group};
use crate::song_language::{self, SongLanguageList};
use crate::song_list::ON_SCREEN_KEYBOARD;
use crate::words::{self, say, say_with};

/// How many songs a page of `GET /songs` asks for: the admin page's.
pub const PAGE: usize = 100;

/// How long the search rests after the last letter before it is sent.
pub const SEARCH_REST: Duration = Duration::from_millis(300);

/// How long a notice (what a star or a folder came to) stays over the list.
const NOTICE_FOR: Duration = Duration::from_secs(4);

/// How far a finger moves, in points, before a press on a song is a drag rather than a tap.
const SLOP_PT: f32 = 10.0;

/// The list as the app answered it.
#[derive(Debug, Default)]
struct Listed {
    /// How many songs match; `None` until the first page answers.
    total: Option<usize>,
    /// The pages answered, by number, each with the generation it was asked in: one of an
    /// earlier generation is shown until its page of this one comes.
    pages: BTreeMap<usize, (u64, Vec<SongRowDto>)>,
    /// Which list the pages are of: raised by a new search, filter or language, and by the
    /// `library` event.
    generation: u64,
    /// The pages asked for and not answered, oldest first: their answers come in that order.
    flying: Vec<Flying>,
}

/// A page asked for.
#[derive(Debug, Clone)]
struct Flying {
    path: String,
    page: usize,
    generation: u64,
    /// The copy's version when it was asked: the page has every change up to it.
    version: u64,
}

/// A star given or taken on a row, shown before the list has it.
#[derive(Debug, Clone)]
struct Star {
    /// The press it went out with.
    tag: u64,
    /// The song.
    key: String,
    /// The folders it is in now.
    folders: Vec<usize>,
    /// The version the change is in by, once the reply says.
    version: Option<u64>,
}

/// A press on a song, until it lifts: a tap opens it, a drag scrolls.
#[derive(Debug, Clone, Copy)]
struct Touch {
    /// The song pressed, among the list's.
    index: usize,
    /// Where it came down.
    start_y: f32,
    /// Where the lines scrolled so far were counted from.
    anchor_y: f32,
    /// Whether it moved far enough to be a drag.
    dragged: bool,
}

/// What the song list keeps between frames: the search, the filter, the pages, the scroll, the
/// lists open over it.
#[derive(Debug, Default)]
pub(super) struct Songs {
    /// What has been typed.
    query: String,
    /// What the list shows: the search as last sent.
    sent_query: String,
    /// When the search was last typed, while it waits to rest.
    typed: Option<Instant>,
    filter: SongFilter,
    language: Option<String>,
    /// The songs as a table rather than a grid: this screen's own.
    table: bool,
    /// On a touch screen, whether the search was tapped, showing the keyboard.
    search_typing: bool,
    list: Listed,
    /// Which of the list's songs is first in view: always the first of a line.
    first: usize,
    /// Which is selected.
    selected: usize,
    /// The songs in view as last laid out: songs a line, lines.
    grid: Cell<(usize, usize)>,
    /// The library as last seen, to notice the `library` event.
    library: Option<LibraryDto>,
    /// Whether the list changed on the app and the pages in view are to be asked again.
    stale: bool,
    /// Whether the packages and the languages are to be asked again.
    lists_wanted: bool,
    packages: Vec<PackageDto>,
    languages: Vec<LanguageDto>,
    language_list: Option<SongLanguageList>,
    filter_list: Option<FilterList>,
    /// A favorites folders' list: a song's, by its star, or a folder's, by its chip.
    menu: Option<Menu>,
    stars: Vec<Star>,
    /// What the app said a star or a folder came to.
    notice: Option<(String, Instant)>,
    /// While the scroll bar is dragged, how far below the thumb's top it was taken.
    scroll_grab: Option<f32>,
    touch: Option<Touch>,
}

impl Songs {
    /// Starts the list again for a new search, filter or language: from the top, nothing kept.
    fn restart(&mut self) {
        self.list.generation += 1;
        self.list.pages.clear();
        self.list.total = None;
        self.first = 0;
        self.selected = 0;
        self.touch = None;
    }

    /// Song `index` of the list, if its page is here, with the stars still on their way.
    fn row(&self, index: usize) -> Option<SongRowDto> {
        let (_, page) = self.list.pages.get(&(index / PAGE))?;
        let mut row = page.get(index % PAGE)?.clone();
        if let Some(star) = self.stars.iter().rev().find(|s| s.key == row.key) {
            row.folders.clone_from(&star.folders);
        }
        Some(row)
    }

    /// The song keyed `key`, if a page here has it.
    fn find_row(&self, key: &str) -> Option<SongRowDto> {
        let index = (self.list.pages.iter()).find_map(|(page, (_, rows))| {
            let at = rows.iter().position(|r| r.key == key)?;
            Some(page * PAGE + at)
        })?;
        self.row(index)
    }

    /// How many songs are in view.
    fn in_view(&self) -> usize {
        let (cols, rows) = self.grid.get();
        (cols * rows).max(1)
    }

    /// The songs in view, from the first, up to the first not here yet.
    fn rows_in_view(&self) -> Vec<SongRowDto> {
        let total = self.list.total.unwrap_or(0);
        (self.first..total.min(self.first + self.in_view()))
            .map_while(|i| self.row(i))
            .collect()
    }

    /// The pages the view needs: the one in view, and the next a quarter of a page before it.
    fn needed(&self) -> std::ops::RangeInclusive<usize> {
        let from = self.first / PAGE;
        let last = match self.list.total {
            Some(total) => (self.first + self.in_view() + PAGE / 4).min(total.saturating_sub(1)),
            None => self.first,
        };
        from..=(last / PAGE).max(from)
    }

    /// Moves the view by `lines` lines, kept among the songs; the selection follows.
    fn scroll_by(&mut self, lines: isize) {
        let Some(last) = self.list.total.and_then(|t| t.checked_sub(1)) else {
            return;
        };
        let (cols, rows) = self.grid.get();
        let cols = cols.max(1);
        let last_first = (last / cols).saturating_sub(rows.max(1) - 1) * cols;
        self.first = ((self.first / cols).saturating_add_signed(lines) * cols).min(last_first);
        let last_in_view = (self.first + self.in_view() - 1).min(last);
        self.selected = self.selected.clamp(self.first, last_in_view);
    }

    /// Moves the selection by `delta` songs, kept in view.
    fn move_by(&mut self, delta: isize) {
        let Some(last) = self.list.total.and_then(|t| t.checked_sub(1)) else {
            return;
        };
        self.selected = self.selected.saturating_add_signed(delta).min(last);
        let (cols, rows) = self.grid.get();
        let (cols, rows) = (cols.max(1), rows.max(1));
        let line = self.selected / cols;
        let first_line = self.first / cols;
        if line < first_line {
            self.first = line * cols;
        } else if line >= first_line + rows {
            self.first = (line + 1 - rows) * cols;
        }
    }

    /// The favorites folders as the app names them.
    fn folders(&self) -> Vec<String> {
        (self.library.iter())
            .flat_map(|l| l.folders.iter().map(|f| f.name.clone()))
            .collect()
    }

    /// The packages' names, a chip each: the folder of loose files has its own chip.
    fn package_names(&self) -> Vec<String> {
        (self.packages.iter())
            .filter(|p| !p.folder)
            .map(|p| p.name.clone())
            .collect()
    }

    /// The `GET /songs` path for `page` of the list as it is now.
    fn page_path(&self, page: usize) -> String {
        let mut path = String::from("/songs?");
        if !self.sent_query.is_empty() {
            let _ = write!(path, "q={}&", encode(&self.sent_query));
        }
        match self.filter {
            SongFilter::All => path.push_str("filter=all&"),
            SongFilter::Recent => path.push_str("filter=recent&"),
            SongFilter::Favorites(folder) => {
                let _ = write!(path, "filter=favorites&folder={folder}&");
            }
            SongFilter::Package(chip) => {
                // A chip counts the packages without the folder of loose files; the API counts
                // every one `GET /packages` lists.
                let index = (self.packages.iter().enumerate())
                    .filter(|(_, p)| !p.folder)
                    .nth(chip)
                    .map_or(chip, |(i, _)| i);
                let _ = write!(path, "filter=package&package={index}&");
            }
            SongFilter::Folder => path.push_str("filter=files&"),
        }
        if let Some(language) = &self.language {
            let _ = write!(path, "language={}&", encode(language));
        }
        let _ = write!(path, "offset={}&limit={PAGE}", page * PAGE);
        path
    }

    /// The favorites folders as the folders' lists read them, with the song keyed `key` in each
    /// folder its row says.
    fn favorite_folders(&self, key: Option<&str>) -> Vec<FavoriteFolder> {
        let row_folders = (key.and_then(|key| self.find_row(key)))
            .map(|r| r.folders)
            .unwrap_or_default();
        (self.folders().into_iter().enumerate())
            .map(|(i, name)| FavoriteFolder {
                name,
                songs: match key {
                    Some(key) if row_folders.contains(&i) => vec![key.to_owned()],
                    _ => Vec::new(),
                },
            })
            .collect()
    }

    /// The list open over the songs, as the screen draws it.
    fn choices(&self) -> Option<ChoiceList> {
        if let Some(menu) = &self.menu {
            return Some(menu.view(&self.favorite_folders(menu.song_key())));
        }
        if let Some(list) = &self.language_list {
            return Some(list.view());
        }
        self.filter_list.as_ref().map(FilterList::view)
    }

    /// Whether a list to pick from is open, taking every key.
    fn picking(&self) -> bool {
        self.menu.is_some() || self.language_list.is_some() || self.filter_list.is_some()
    }

    fn naming(&self) -> bool {
        self.menu.as_ref().is_some_and(|m| m.naming.is_some())
    }
}

/// `text` as a query string's value: every byte but the unreserved ones percent-encoded.
fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(char::from(byte));
            }
            _ => {
                let _ = write!(out, "%{byte:02X}");
            }
        }
    }
    out
}

/// A song of the list as `pm-display` draws it.
fn browser_row(row: &SongRowDto) -> BrowserRow {
    BrowserRow {
        title: row.title.clone(),
        artist: row.artist.clone(),
        duration_ms: row.duration_ms,
        parts: row.parts,
        favorite: !row.folders.is_empty(),
        problem: row.problem.clone(),
        play: row.play,
        sing: row.sing,
        chords: row.chords,
    }
}

impl Remote {
    // -- Each frame ----------------------------------------------------------------------------

    /// What the song list does each frame, at `now`: notices the `library` event, sends the search
    /// once it rests, and asks for the pages the view needs. Returns whether anything changed.
    pub(super) fn songs_poll(&mut self, now: Instant) -> bool {
        let mut changed = false;
        let library = self.copy.state().map(|s| s.library.clone());
        if library != self.songs.library {
            let counts = |l: &Option<LibraryDto>| l.as_ref().map(|l| (l.songs, l.packages));
            if self.songs.library.is_some() {
                self.songs.stale = true;
            }
            if self.songs.library.is_none() || counts(&library) != counts(&self.songs.library) {
                self.songs.lists_wanted = true;
            }
            self.songs.library = library;
            // A folder deleted takes its filter with it.
            let folders = self.songs.folders().len();
            if matches!(self.songs.filter, SongFilter::Favorites(f) if f >= folders) {
                self.songs.filter = SongFilter::All;
                self.songs.restart();
            }
            changed = true;
        }
        if self
            .songs
            .typed
            .is_some_and(|at| now.saturating_duration_since(at) >= SEARCH_REST)
        {
            self.songs.typed = None;
            if self.songs.query != self.songs.sent_query {
                self.songs.sent_query.clone_from(&self.songs.query);
                self.songs.restart();
                changed = true;
            }
        }
        if (self.songs.notice.as_ref()).is_some_and(|(_, at)| now - *at >= NOTICE_FOR) {
            self.songs.notice = None;
            changed = true;
        }
        if self.shown() == Shown::Songs {
            self.fetch_songs();
        }
        changed
    }

    /// Asks for what the list shown lacks: the packages and the languages when they changed, and
    /// each page the view needs that is neither here for this list nor asked for.
    fn fetch_songs(&mut self) {
        if std::mem::take(&mut self.songs.lists_wanted) {
            self.channel.send(Request::get("/packages", Reply::Json));
            self.channel
                .send(Request::get("/songs/languages", Reply::Json));
        }
        let songs = &mut self.songs;
        if std::mem::take(&mut songs.stale) {
            // The pages in view stay shown until they come again; the rest are forgotten.
            songs.list.generation += 1;
            let needed = songs.needed();
            songs.list.pages.retain(|page, _| needed.contains(page));
        }
        let generation = songs.list.generation;
        for page in songs.needed() {
            let here = songs
                .list
                .pages
                .get(&page)
                .is_some_and(|(g, _)| *g == generation);
            let asked =
                (songs.list.flying.iter()).any(|f| f.page == page && f.generation == generation);
            if here || asked {
                continue;
            }
            let path = songs.page_path(page);
            songs.list.flying.push(Flying {
                path: path.clone(),
                page,
                generation,
                version: self.copy.version(),
            });
            self.channel.send(Request::get(path, Reply::Json));
        }
    }

    /// `request` answered with `result`, at `now`: a page, the packages, the languages, a star's
    /// or a folder's reply.
    pub(super) fn songs_answered(
        &mut self,
        request: &Request,
        result: &Result<Answered, Failure>,
        now: Instant,
    ) {
        let json = match result {
            Ok(Answered {
                answer: Answer::Json(json),
                ..
            }) => Some(json),
            _ => None,
        };
        let songs = &mut self.songs;
        if request.path.starts_with("/songs?") {
            let Some(at) = (songs.list.flying.iter()).position(|f| f.path == request.path) else {
                return;
            };
            let flying = songs.list.flying.remove(at);
            let page: Option<SongPageDto> =
                json.and_then(|j| serde_json::from_value(j.clone()).ok());
            if flying.generation != songs.list.generation {
                return;
            }
            let Some(page) = page else {
                return;
            };
            songs.list.total = Some(page.total);
            songs
                .list
                .pages
                .insert(flying.page, (flying.generation, page.songs));
            // A star the page was asked after is in it.
            songs
                .stars
                .retain(|s| s.version.is_none_or(|v| v > flying.version));
            // The list may have shrunk under the view.
            if page.total == 0 {
                (songs.first, songs.selected) = (0, 0);
            } else if songs.selected >= page.total {
                songs.selected = page.total - 1;
                songs.move_by(0);
            }
            return;
        }
        match request.path.as_str() {
            "/packages" => {
                if let Some(packages) = json.and_then(|j| serde_json::from_value(j.clone()).ok()) {
                    songs.packages = packages;
                }
            }
            "/songs/languages" => {
                if let Some(languages) = json.and_then(|j| serde_json::from_value(j.clone()).ok()) {
                    songs.languages = languages;
                }
            }
            _ => {}
        }
        if request.tag != 0 {
            match result {
                Ok(answered) => {
                    if let Some(star) = songs.stars.iter_mut().find(|s| s.tag == request.tag) {
                        star.version = Some(answered.version.unwrap_or(0));
                    }
                }
                Err(_) => songs.stars.retain(|s| s.tag != request.tag),
            }
        }
        // What a star or a folder came to, in the app's words.
        if request.path.starts_with("/favorites/")
            && let Some(report) = json.and_then(|j| j.get("report")).and_then(|r| r.as_str())
            && !report.is_empty()
        {
            songs.notice = Some((report.to_owned(), now));
        }
    }

    // -- Drawing -------------------------------------------------------------------------------

    /// The song list laid out in the room of `look`, from the room's top left.
    fn songs_layout(&self, look: &Look) -> BrowserLayout {
        let songs = &self.songs;
        let folders = songs.folders();
        let packages = songs.package_names();
        let folder = (songs.packages.iter())
            .find(|p| p.folder)
            .map(|p| p.name.clone());
        let language = (!songs.languages.is_empty())
            .then(|| song_language::chip_label(songs.language.as_deref()));
        let footer = self.songs_footer(look.scale.is_touch());
        BrowserLayout::new(
            look.text,
            &BrowserFrame {
                size: (look.room.w, look.room.h),
                scale: look.scale,
                folders: &folders,
                packages: &packages,
                filter: songs.filter,
                language: language.as_deref(),
                locale: words::locale(),
                table: songs.table,
                // Nothing that picks a file or a folder on either device.
                open_file: false,
                open_folder: false,
                install: false,
                page: false,
                remote: false,
                leave: true,
                folder: folder.as_deref(),
                // A page of the other app's songs at a time, a line at a time.
                scrolled: 0.0,
                footer: &footer,
                version: None,
                samples_under: None,
            },
            self.copy.song().is_some(),
        )
    }

    /// The line at the bottom: how many songs match, and the keys unless the screen is touched.
    fn songs_footer(&self, touch: bool) -> String {
        let total = self.songs.library.as_ref().map_or(0, |l| l.songs);
        let count = say_with(
            "songs-count",
            &[
                ("shown", self.songs.list.total.unwrap_or(0).into()),
                ("total", total.into()),
            ],
        );
        if touch {
            return count;
        }
        let back = if self.copy.song().is_some() {
            format!("  {}", say("songs-back"))
        } else {
            String::new()
        };
        format!("{count}    {}{back}", say("remote-songs-keys"))
    }

    /// Under the product's name: where the app is, and how many songs it has in how many packages.
    fn songs_subtitle(&self) -> String {
        let songs = self.songs.library.as_ref().map_or(0, |l| l.songs);
        let curated = self.songs.package_names().len();
        let folder = self.songs.packages.iter().any(|p| p.folder);
        let library = match (folder, curated) {
            (false, _) => say_with(
                "songs-subtitle",
                &[("songs", songs.into()), ("packages", curated.into())],
            ),
            (true, 0) => say_with("songs-subtitle-folder", &[("songs", songs.into())]),
            (true, _) => say_with(
                "songs-subtitle-both",
                &[("songs", songs.into()), ("packages", curated.into())],
            ),
        };
        let address = self.target.address();
        say_with(
            "remote-songs-subtitle",
            &[
                ("address", FluentValue::from(address.as_str())),
                ("library", FluentValue::from(library.as_str())),
            ],
        )
    }

    /// What the list says when it shows no song.
    fn songs_empty(&self) -> String {
        let songs = &self.songs;
        if songs.list.total.is_none() {
            return say("remote-songs-loading");
        }
        if songs.library.as_ref().is_some_and(|l| l.songs == 0) {
            return say("remote-songs-none");
        }
        match songs.filter {
            _ if !songs.sent_query.is_empty() => say("songs-no-match"),
            SongFilter::Recent => say("songs-no-recent"),
            SongFilter::Favorites(_) => say("songs-no-favorites"),
            _ => say("songs-no-match"),
        }
    }

    /// Draws the other app's song list.
    pub(super) fn draw_songs(
        &self,
        canvas: &mut WindowCanvas,
        look: &Look,
    ) -> Result<(), sdl3::Error> {
        let layout = self.songs_layout(look);
        let songs = &self.songs;
        songs.grid.set((layout.cols, layout.rows));
        let rows: Vec<BrowserRow> = songs.rows_in_view().iter().map(browser_row).collect();
        let mut messages: Vec<String> = self.link_words().into_iter().map(|(w, _)| w).collect();
        messages.extend(songs.notice.as_ref().map(|(n, _)| n.clone()));
        let subtitle = self.songs_subtitle();
        let empty = self.songs_empty();
        let choices = songs.choices();
        let room = look.room;
        let product = self.copy.state().map_or("", |s| s.app.name.as_str());
        let view = BrowserView {
            product,
            query: &songs.query,
            typing: self.songs_typing() && !songs.picking(),
            filter: songs.filter,
            language: songs.language.is_some(),
            rows: &rows,
            total: songs.list.total.unwrap_or(0),
            first: songs.first,
            scrolling: songs.scroll_grab.is_some(),
            selected: (songs.selected >= songs.first)
                .then(|| songs.selected - songs.first)
                .filter(|&at| at < rows.len()),
            subtitle: &subtitle,
            empty: &empty,
            messages: &messages,
            back: self.copy.song().is_some(),
            choices: choices.as_ref(),
            pointer: look.pointer.map(|(x, y)| (x - room.x, y - room.y)),
            battery: look.battery,
        };
        crate::window::draw_in(canvas, room, |canvas| {
            draw_browser(canvas, look.text, (&layout, words::locale()), &view)
        })
    }

    // -- Presses -------------------------------------------------------------------------------

    /// A press at `at` on the song list.
    pub(super) fn press_songs(&mut self, look: &Look, at: (f32, f32)) -> Outcome {
        let layout = self.songs_layout(look);
        self.songs.grid.set((layout.cols, layout.rows));
        let (x, y) = (at.0 - look.room.x, at.1 - look.room.y);
        if let Some(view) = self.songs.choices() {
            let hit = browser_choice_hit(look.text, (layout.size(), look.scale), &view, x, y);
            self.songs_choice_hit(hit);
            return Outcome::Stay;
        }
        let in_view = self.songs.rows_in_view().len();
        let hit = layout.hit(in_view, x, y);
        self.songs.search_typing =
            matches!(hit, Some(BrowserHit::Search | BrowserHit::ClearSearch));
        let songs = &mut self.songs;
        match hit {
            Some(BrowserHit::Search) | None => {}
            Some(BrowserHit::ClearSearch) => self.set_search(String::new()),
            Some(BrowserHit::Filter(filter)) => self.set_filter(filter),
            Some(BrowserHit::Song(cell)) => {
                songs.selected = songs.first + cell;
                songs.touch = Some(Touch {
                    index: songs.first + cell,
                    start_y: y,
                    anchor_y: y,
                    dragged: false,
                });
            }
            Some(BrowserHit::Star(cell)) => {
                let index = songs.first + cell;
                songs.selected = index;
                self.open_star(index);
            }
            Some(BrowserHit::Scrollbar) => {
                if let Some(thumb) = layout.thumb(songs.list.total.unwrap_or(0), songs.first) {
                    let grab = if (thumb.y..thumb.y + thumb.h).contains(&y) {
                        y - thumb.y
                    } else {
                        thumb.h / 2.0
                    };
                    songs.scroll_grab = Some(grab);
                    self.drag_scrollbar(&layout, y);
                }
            }
            Some(BrowserHit::Back) => self.set_browsing(false),
            Some(BrowserHit::Leave) => return Outcome::Leave,
            Some(BrowserHit::Table(table)) => songs.table = table,
            Some(BrowserHit::Language) => {
                let languages = (songs.languages.iter())
                    .map(|l| (l.tag.clone(), l.songs))
                    .collect();
                songs.language_list =
                    Some(SongLanguageList::new(languages, songs.language.as_deref()));
            }
            Some(BrowserHit::Packages) => {
                songs.filter_list = Some(FilterList::new(
                    Group::Packages,
                    songs.package_names(),
                    songs.filter,
                ));
            }
            Some(BrowserHit::FavoriteFolders) => {
                songs.filter_list = Some(FilterList::new(
                    Group::Favorites,
                    songs.folders(),
                    songs.filter,
                ));
            }
            Some(BrowserHit::FolderMenu(folder)) => songs.menu = Some(Menu::remote_folder(folder)),
            // Not offered on the remote.
            Some(
                BrowserHit::Page
                | BrowserHit::Remote
                | BrowserHit::OpenFile
                | BrowserHit::Folders
                | BrowserHit::Install
                | BrowserHit::Samples,
            ) => {}
        }
        Outcome::Stay
    }

    /// The scroll bar, taken, dragged to height `y` of the list's room.
    fn drag_scrollbar(&mut self, layout: &BrowserLayout, y: f32) {
        let Some(grab) = self.songs.scroll_grab else {
            return;
        };
        let total = self.songs.list.total.unwrap_or(0);
        let line = layout.scroll_line_at(total, y, grab).round() as usize;
        let now = self.songs.first / layout.cols.max(1);
        self.songs.scroll_by(line as isize - now as isize);
    }

    /// The pointer held moved to `at`: the scroll bar dragged, or the songs by a finger.
    pub(super) fn drag_songs(&mut self, look: &Look, at: (f32, f32)) {
        let y = at.1 - look.room.y;
        if self.songs.scroll_grab.is_some() {
            let layout = self.songs_layout(look);
            self.drag_scrollbar(&layout, y);
            return;
        }
        let Some(mut touch) = self.songs.touch else {
            return;
        };
        if (y - touch.start_y).abs() > look.scale.pt(SLOP_PT) {
            touch.dragged = true;
        }
        if touch.dragged {
            let line = self.songs_layout(look).row_height().max(1.0);
            let lines = ((y - touch.anchor_y) / line) as isize;
            if lines != 0 {
                self.songs.scroll_by(-lines);
                touch.anchor_y += lines as f32 * line;
            }
        }
        self.songs.touch = Some(touch);
    }

    /// The pointer let go: a press on a song that did not drag opens it.
    pub(super) fn release_songs(&mut self, _look: &Look) {
        self.songs.scroll_grab = None;
        if let Some(touch) = self.songs.touch.take()
            && !touch.dragged
            && self.shown() == Shown::Songs
        {
            self.open_song(touch.index);
        }
    }

    /// The wheel over the song list: a list open moves its line, else the songs scroll.
    pub(super) fn wheel_songs(&mut self, _look: &Look, _at: (f32, f32), steps: isize) {
        let folders = self.songs.folders().len();
        let songs = &mut self.songs;
        if let Some(menu) = &mut songs.menu {
            if menu.naming.is_none() {
                menu.move_by(-steps, folders);
            }
        } else if let Some(list) = &mut songs.language_list {
            list.move_by(-steps);
        } else if let Some(list) = &mut songs.filter_list {
            list.move_by(-steps);
        } else {
            songs.scroll_by(-steps);
        }
    }

    /// A press on the list open over the songs.
    fn songs_choice_hit(&mut self, hit: ChoiceHit) {
        let songs = &mut self.songs;
        match hit {
            ChoiceHit::Inside => {}
            ChoiceHit::Outside => {
                if songs.menu.is_some() {
                    self.finish_naming(true);
                }
                let songs = &mut self.songs;
                (songs.menu, songs.language_list, songs.filter_list) = (None, None, None);
            }
            ChoiceHit::Item(line) => {
                if songs.menu.is_some() {
                    if songs.naming() {
                        self.finish_naming(true);
                    }
                    if self.songs.menu.is_some() {
                        self.menu_pick(line);
                    }
                } else if songs.language_list.is_some() {
                    self.pick_language(line);
                } else {
                    self.pick_filter(line);
                }
            }
        }
    }

    // -- Keys and typing -----------------------------------------------------------------------

    /// A key on the song list: whether it took it. A list open takes every key; Esc empties the
    /// search, then leaves it to the remote.
    pub(super) fn songs_key(&mut self, key: Keycode, keymod: Mod) -> bool {
        let ctrl = keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD | Mod::LGUIMOD | Mod::RGUIMOD);
        let shift = keymod.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD);
        if self.songs.menu.is_some() {
            self.menu_key(key, keymod);
            return true;
        }
        if let Some(list) = &mut self.songs.language_list {
            match key {
                Keycode::Up => list.move_by(-1),
                Keycode::Down => list.move_by(1),
                Keycode::PageUp | Keycode::Home => list.move_by(isize::MIN / 2),
                Keycode::PageDown | Keycode::End => list.move_by(isize::MAX / 2),
                Keycode::Return | Keycode::KpEnter => {
                    let line = list.selected();
                    self.pick_language(line);
                }
                Keycode::Escape => self.songs.language_list = None,
                _ => {}
            }
            return true;
        }
        if let Some(list) = &mut self.songs.filter_list {
            match key {
                Keycode::Up => list.move_by(-1),
                Keycode::Down => list.move_by(1),
                Keycode::PageUp | Keycode::Home => list.move_by(isize::MIN / 2),
                Keycode::PageDown | Keycode::End => list.move_by(isize::MAX / 2),
                Keycode::Return | Keycode::KpEnter => {
                    let line = list.selected();
                    self.pick_filter(line);
                }
                Keycode::Escape => self.songs.filter_list = None,
                _ => {}
            }
            return true;
        }
        let (cols, rows) = self.songs.grid.get();
        let line = cols.max(1) as isize;
        let page = line * rows.max(1) as isize;
        match key {
            Keycode::Escape if !self.songs.query.is_empty() => self.set_search(String::new()),
            Keycode::Backspace => {
                let mut query = self.songs.query.clone();
                crate::typing::backspace(&mut query, crate::typing::erases_all(keymod));
                self.type_search(query);
            }
            Keycode::Left if ctrl => self.step_filter(true),
            Keycode::Right if ctrl => self.step_filter(false),
            Keycode::Up if ctrl => self.step_language(true),
            Keycode::Down if ctrl => self.step_language(false),
            Keycode::D if ctrl => {
                let selected = self.songs.selected;
                self.open_star(selected);
            }
            Keycode::Application => self.open_shown_folder_menu(),
            Keycode::F10 if shift => self.open_shown_folder_menu(),
            Keycode::Left => self.songs.move_by(-1),
            Keycode::Right => self.songs.move_by(1),
            Keycode::Up => self.songs.move_by(-line),
            Keycode::Down => self.songs.move_by(line),
            Keycode::PageUp => self.songs.move_by(-page),
            Keycode::PageDown => self.songs.move_by(page),
            Keycode::Home => self.songs.move_by(isize::MIN / 2),
            Keycode::End => self.songs.move_by(isize::MAX / 2),
            Keycode::Return | Keycode::KpEnter => {
                let selected = self.songs.selected;
                self.open_song(selected);
            }
            Keycode::Tab if self.copy.song().is_some() => self.set_browsing(false),
            _ => return false,
        }
        true
    }

    /// Text typed into the song list: a folder's name being typed, else the search.
    pub(super) fn type_songs(&mut self, text: &str) {
        if let Some(menu) = &mut self.songs.menu {
            menu.type_text(text);
            return;
        }
        if self.songs.picking() {
            return;
        }
        let query = format!("{}{text}", self.songs.query);
        self.type_search(query);
    }

    /// Whether the song list takes typing now: a folder's name, or the search; on a touch
    /// screen's, only once the search was tapped.
    pub(super) fn songs_typing(&self) -> bool {
        let songs = &self.songs;
        songs.naming() || (!songs.picking() && (!ON_SCREEN_KEYBOARD || songs.search_typing))
    }

    /// The search typed: shown at once, sent once it rests.
    fn type_search(&mut self, query: String) {
        self.songs.query = query;
        self.songs.typed = Some(Instant::now());
    }

    /// The search set and sent at once: emptied, or a screenshot's.
    fn set_search(&mut self, query: String) {
        self.songs.typed = None;
        if query != self.songs.sent_query {
            self.songs.sent_query.clone_from(&query);
            self.songs.restart();
        }
        self.songs.query = query;
    }

    // -- Filters and languages -----------------------------------------------------------------

    fn set_filter(&mut self, filter: SongFilter) {
        if filter != self.songs.filter {
            self.songs.filter = filter;
            self.songs.restart();
        }
    }

    fn set_language(&mut self, language: Option<String>) {
        if language != self.songs.language {
            self.songs.language = language;
            self.songs.restart();
        }
    }

    fn pick_language(&mut self, line: usize) {
        if let Some(language) = (self.songs.language_list.take()).and_then(|l| l.choice(line)) {
            self.set_language(language);
        }
    }

    fn pick_filter(&mut self, line: usize) {
        if let Some(filter) = (self.songs.filter_list.take()).and_then(|l| l.choice(line)) {
            self.set_filter(filter);
        }
    }

    /// The next filter, or the one before with `back`, as the chips lie: All, Recent, each
    /// package, the folder of loose files, each favorites folder, round again.
    fn step_filter(&mut self, back: bool) {
        let songs = &self.songs;
        let packages = songs.package_names().len();
        let loose = usize::from(songs.packages.iter().any(|p| p.folder));
        let folders = songs.folders().len();
        let count = 2 + packages + loose + folders;
        let now = match songs.filter {
            SongFilter::All => 0,
            SongFilter::Recent => 1,
            SongFilter::Package(p) => 2 + p.min(packages.saturating_sub(1)),
            SongFilter::Folder => 2 + packages,
            SongFilter::Favorites(f) => 2 + packages + loose + f.min(folders.saturating_sub(1)),
        };
        let next = if back {
            (now + count - 1) % count
        } else {
            (now + 1) % count
        };
        self.set_filter(match next {
            0 => SongFilter::All,
            1 => SongFilter::Recent,
            p if p < 2 + packages => SongFilter::Package(p - 2),
            p if p < 2 + packages + loose => SongFilter::Folder,
            f => SongFilter::Favorites(f - 2 - packages - loose),
        });
    }

    /// The next language, or the one before with `back`: every language, then each, round again.
    fn step_language(&mut self, back: bool) {
        let tags: Vec<String> = self.songs.languages.iter().map(|l| l.tag.clone()).collect();
        let count = tags.len() + 1;
        let now = (self.songs.language.as_ref())
            .and_then(|l| tags.iter().position(|t| t == l))
            .map_or(0, |i| i + 1);
        let next = if back {
            (now + count - 1) % count
        } else {
            (now + 1) % count
        };
        self.set_language(next.checked_sub(1).map(|i| tags[i].clone()));
    }

    // -- Opening a song ------------------------------------------------------------------------

    /// Opens song `index` of the list on the other app: its screen shows it at once.
    fn open_song(&mut self, index: usize) {
        let Some(row) = self.songs.row(index) else {
            return;
        };
        self.songs.selected = index;
        let song = SongDto {
            title: row.title.clone(),
            artist: row.artist.clone(),
            key: Some(row.key.clone()),
            folders: row.folders.clone(),
            ..SongDto::default()
        };
        self.press(
            Request::post("/songs/open", Some(json!({ "key": row.key }))),
            move |state| state.song = Some(song.clone()),
        );
    }

    // -- Favorites -----------------------------------------------------------------------------

    /// A song's star, or Ctrl+D: its folders' list, on the folder shown, else the first it is in.
    fn open_star(&mut self, index: usize) {
        let Some(row) = self.songs.row(index) else {
            return;
        };
        let line = match self.songs.filter {
            SongFilter::Favorites(f) => f,
            _ => row.folders.iter().min().copied().unwrap_or(0),
        };
        let mut menu = Menu::song(row.key);
        menu.selected = line;
        self.songs.menu = Some(menu);
    }

    /// The menu key or Shift+F10: the list of the favorites folder shown, if one is.
    fn open_shown_folder_menu(&mut self) {
        if let SongFilter::Favorites(folder) = self.songs.filter {
            self.songs.menu = Some(Menu::remote_folder(folder));
        }
    }

    /// A key while a favorites list is open.
    fn menu_key(&mut self, key: Keycode, keymod: Mod) {
        let folders = self.songs.folders().len();
        let Some(menu) = &mut self.songs.menu else {
            return;
        };
        if menu.naming.is_some() {
            match key {
                Keycode::Return | Keycode::KpEnter => self.finish_naming(true),
                Keycode::Escape => self.finish_naming(false),
                Keycode::Backspace => menu.backspace(crate::typing::erases_all(keymod)),
                _ => {}
            }
            return;
        }
        let folder = menu.folder_index();
        match key {
            Keycode::Up => menu.move_by(-1, folders),
            Keycode::Down => menu.move_by(1, folders),
            Keycode::PageUp | Keycode::Home => menu.move_by(isize::MIN / 2, folders),
            Keycode::PageDown | Keycode::End => menu.move_by(isize::MAX / 2, folders),
            Keycode::Return | Keycode::KpEnter => {
                let line = menu.selected;
                self.menu_pick(line);
            }
            Keycode::Escape => self.songs.menu = None,
            Keycode::F2 if folder.is_some() => self.start_rename(),
            Keycode::Delete if folder.is_some() => self.delete_folder(),
            _ => {}
        }
    }

    /// Line `line` of the favorites list open chosen.
    fn menu_pick(&mut self, line: usize) {
        let folders = self.songs.folders().len();
        let Some(menu) = &mut self.songs.menu else {
            return;
        };
        match menu.line(line, folders) {
            Some(Line::Folder(folder)) => {
                let key = menu.song_key().map(str::to_owned);
                self.songs.menu = None;
                if let Some(key) = key {
                    self.file_star(&key, folder);
                }
            }
            Some(Line::New) => menu.start_naming(None, folders),
            Some(Line::Rename) => self.start_rename(),
            Some(Line::Delete) => self.delete_folder(),
            // A remote's lists offer nothing else.
            _ => {}
        }
    }

    /// Puts the song keyed `key` in favorites folder `folder`, or takes it out: its row shows it
    /// at once.
    fn file_star(&mut self, key: &str, folder: usize) {
        let Some(row) = self.songs.find_row(key) else {
            return;
        };
        let put = !row.folders.contains(&folder);
        let mut folders = row.folders;
        folders.retain(|&f| f != folder);
        if put {
            folders.push(folder);
            folders.sort_unstable();
        }
        self.send_star(key, folder, put, folders);
    }

    /// Sends the star of the song keyed `key` into `folder` (or out, unless `put`), its row
    /// showing it in `folders` until the list has it.
    fn send_star(&mut self, key: &str, folder: usize, put: bool, folders: Vec<usize>) {
        let shown = key.to_owned();
        let open = folders.clone();
        let press = self.copy.press(move |state| {
            if let Some(song) = &mut state.song
                && song.key.as_deref() == Some(shown.as_str())
            {
                song.folders.clone_from(&open);
            }
        });
        self.songs.stars.push(Star {
            tag: press.0,
            key: key.to_owned(),
            folders,
            version: None,
        });
        let request = Request::post(
            format!("/favorites/folders/{folder}/songs"),
            Some(json!({ "key": key, "put": put })),
        )
        .reading(Reply::Json);
        self.channel.send(Request {
            tag: press.0,
            ..request
        });
    }

    /// Starts typing a new name for the folder whose list is open.
    fn start_rename(&mut self) {
        let folders = self.songs.folders();
        let Some(menu) = &mut self.songs.menu else {
            return;
        };
        if let Some(name) = menu.folder_index().and_then(|f| folders.get(f)) {
            menu.start_naming(Some(name.clone()), folders.len());
        }
    }

    /// The name typed kept (`keep`) or dropped: a new folder made, with the song of the list in
    /// it, or the folder renamed.
    fn finish_naming(&mut self, keep: bool) {
        let folders = self.songs.folders().len();
        let Some(menu) = &mut self.songs.menu else {
            return;
        };
        let Some(naming) = menu.naming.take() else {
            return;
        };
        let (Naming::New(typed) | Naming::Rename(typed)) = &naming;
        let typed = typed.trim().to_owned();
        if !keep || typed.is_empty() {
            return;
        }
        match naming {
            Naming::New(_) => {
                let key = menu.song_key().map(str::to_owned);
                self.songs.menu = None;
                self.channel.send(
                    Request::post("/favorites/folders", Some(json!({ "name": typed })))
                        .reading(Reply::Json),
                );
                // The new folder comes last; the command thread sends in order, so it is made
                // by the time the song goes in.
                if let Some(key) = key {
                    let mut now_in = (self.songs.find_row(&key))
                        .map(|r| r.folders)
                        .unwrap_or_default();
                    now_in.push(folders);
                    self.send_star(&key, folders, true, now_in);
                }
            }
            Naming::Rename(_) => {
                let Some(folder) = menu.folder_index() else {
                    return;
                };
                let name = typed.clone();
                self.press(
                    Request::put(
                        format!("/favorites/folders/{folder}/name"),
                        json!({ "name": typed }),
                    )
                    .reading(Reply::Json),
                    move |state| {
                        if let Some(f) = state.library.folders.get_mut(folder) {
                            f.name.clone_from(&name);
                        }
                    },
                );
            }
        }
    }

    /// Delete in a folder's list: the first asks, the second deletes; the last folder stays.
    fn delete_folder(&mut self) {
        let folders = self.songs.folders().len();
        let Some(menu) = &mut self.songs.menu else {
            return;
        };
        let Some(folder) = menu.folder_index() else {
            return;
        };
        if folders < 2 {
            self.songs.notice = Some((say("favorites-last-folder"), Instant::now()));
            return;
        }
        if !menu.delete_armed() {
            menu.ask_delete();
            return;
        }
        self.songs.menu = None;
        self.channel
            .send(Request::delete(format!("/favorites/folders/{folder}")).reading(Reply::Json));
    }

    // -- For a screenshot ----------------------------------------------------------------------

    /// Searches the song list for `query` at once, as typed and rested: a screenshot's
    /// `--search`.
    pub fn search_songs(&mut self, query: &str) {
        self.set_search(query.to_owned());
    }

    /// Whether the screen has what it waits for: the app's state, every press answered, and on
    /// the song list its pages, its packages and its languages. A screenshot waits for it.
    #[must_use]
    pub fn settled(&self) -> bool {
        let songs = &self.songs;
        self.copy.state().is_some()
            && self.copy.pending() == 0
            && (self.shown() != Shown::Songs
                || (songs.list.flying.is_empty()
                    && songs.list.total.is_some()
                    && !songs.lists_wanted
                    && songs.typed.is_none()))
    }
}

#[cfg(test)]
#[path = "songs_tests.rs"]
mod tests;
