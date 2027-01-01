//! What each page is drawn from: one askama template struct per template, as in KaraokeMachine's
//! `km-package-builder::views`. The handlers fill them from the database; nothing here reads it.

use askama::Template;
// The `|t` filter the templates say every word with.
use pm_curation::db::Filter;
use pm_curation::db::filter::{PAGE_SIZE, encode};
use pm_curation::model::{
    Counts, Failure, FavoriteNode, FolderRow, LyricHit, PackageMember, PackageRow, SongDetail,
    SongRow,
};
use pm_curation::words::Said;
#[allow(unused_imports, reason = "askama resolves `|t` through this name")]
use sm_locale::filters;

/// What every page's header shows.
#[derive(Debug, Clone, Default)]
pub struct Chrome {
    /// Which tab is on.
    pub tab: &'static str,
    /// The root folder curated.
    pub root: String,
    /// The counts strip, `None` when they could not be read.
    pub counts: Option<Counts>,
    /// Whether the page is in the Builder's own window (Open in browser) or a browser (Quit).
    pub windowed: bool,
    /// The filter the Songs tab goes back to.
    pub songs_href: String,
    /// The song playing, when one is.
    pub playing: Option<String>,
    /// Why test play is not available, or why the bundled bank plays.
    pub sound_notice: Option<String>,
    /// The PianoMachine app's address, when the row's ▶ plays there rather than here.
    pub app: Option<String>,
}

impl Chrome {
    /// `N songs`, `N files`, `N unreadable`, `N favorites`.
    pub fn said(&self) -> Vec<(String, bool)> {
        let Some(c) = self.counts else {
            return Vec::new();
        };
        let mut said = vec![
            (count("header-songs", c.songs), false),
            (count("header-files", c.files), false),
        ];
        if c.failed > 0 {
            said.push((count("header-failed", c.failed), true));
        }
        said.push((count("header-favorites", c.favorites), false));
        said
    }
}

/// Drawing a template in the language of the request being answered: the catalog goes into
/// askama's values store, where the `|t` filter reads it, as in KaraokeMachine.
pub trait Draw {
    /// The template, drawn.
    fn draw(&self) -> askama::Result<String>;
}

impl<T: Template> Draw for T {
    fn draw(&self) -> askama::Result<String> {
        self.render_with_values(&sm_locale::filters::values(crate::server::words()))
    }
}

/// The message `key`, in the language of the request being answered.
pub fn say(key: &str) -> String {
    crate::server::words().msg(key).into_owned()
}

/// A sentence, in the language of the request being answered.
pub fn said(sentence: &Said) -> String {
    sentence.in_catalog(crate::server::words())
}

/// The message `key` with its `count`, which chooses the plural.
pub fn count(key: &'static str, n: impl Into<u64>) -> String {
    said(&Said::new(key).with("count", n.into()))
}

/// The message `key` with the value `name`, for templates.
pub fn said_named(key: &'static str, name: &str) -> String {
    said(&Said::new(key).with("name", name))
}

/// A song's number in a package, said.
pub fn numbered(number: &u32) -> String {
    said(&Said::new("song-number").with("number", number))
}

/// [`count`] for templates, which pass by reference.
pub fn counted(key: &'static str, n: impl std::borrow::Borrow<usize>) -> String {
    count(key, *n.borrow() as u64)
}

/// Whether a rating select's option `n` is the score given.
pub fn score_is(score: &Option<u8>, n: &str) -> bool {
    score.is_some_and(|s| s.to_string() == n)
}

/// The class a suitability is drawn in.
pub fn suitability_class(value: &Option<u8>) -> &'static str {
    match value {
        Some(8..) => "high",
        Some(5..=7) => "mid",
        Some(_) => "low",
        None => "none",
    }
}

/// The class a folder's mean suitability is drawn in.
pub fn mean_suitability_class(value: &Option<f64>) -> &'static str {
    match value {
        Some(v) if *v >= 7.5 => "high",
        Some(v) if *v >= 4.5 => "mid",
        Some(_) => "low",
        None => "none",
    }
}

/// A passage with its matches, as `(text, matched)` runs.
pub fn highlight(passage: &str) -> Vec<(String, bool)> {
    let mut runs = Vec::new();
    let mut matched = false;
    let mut current = String::new();
    for c in passage.chars() {
        match c {
            '\u{1}' | '\u{2}' => {
                if !current.is_empty() {
                    runs.push((std::mem::take(&mut current), matched));
                }
                matched = c == '\u{1}';
            }
            '\n' => current.push_str(" / "),
            c => current.push(c),
        }
    }
    if !current.is_empty() {
        runs.push((current, matched));
    }
    runs
}

/// A favorite offered in a row's picker.
#[derive(Debug, Clone)]
pub struct PickFavorite {
    /// Its id.
    pub id: i64,
    /// Its name.
    pub name: String,
    /// Whether the song is in it.
    pub filed: bool,
    /// Whether the working lists start here.
    pub rule_before: bool,
    /// Imported from KaraokeMachine, so not filed into here.
    pub imported: bool,
}

/// What a row of the song list needs besides the song.
#[derive(Debug, Clone, Default)]
pub struct RowContext {
    /// The song whose ▶ is lit: the one playing here, or the one last sent to the app.
    pub playing: Option<String>,
    /// Whether the ▶ sends to the app, where a lit button plays its song again rather than stops it.
    pub on_app: bool,
    /// The ratings a row's select offers.
    pub ratings: Vec<String>,
    /// The languages a row's select offers.
    pub languages: Vec<String>,
}

impl RowContext {
    /// Whether `id` is playing.
    pub fn is_playing(&self, id: &str) -> bool {
        self.playing.as_deref() == Some(id)
    }
}

/// The ratings, 0–10.
pub fn ratings() -> Vec<String> {
    (0..=10).map(|n| n.to_string()).collect()
}

/// The languages a row offers: the corpus's own, then the common ones.
pub fn row_languages(corpus: &[String]) -> Vec<String> {
    let mut out: Vec<String> = corpus.to_vec();
    for common in COMMON_LANGUAGES {
        if !out.iter().any(|l| l == common.0) {
            out.push(common.0.to_owned());
        }
    }
    out
}

/// The languages offered before the corpus holds any, with their names.
pub const COMMON_LANGUAGES: &[(&str, &str)] = &[
    ("en", "English"),
    ("pt", "Portuguese"),
    ("es", "Spanish"),
    ("fr", "French"),
    ("it", "Italian"),
    ("de", "German"),
    ("ja", "Japanese"),
    ("ko", "Korean"),
    ("zh", "Chinese"),
    ("ru", "Russian"),
    ("pl", "Polish"),
    ("nl", "Dutch"),
    ("sv", "Swedish"),
    ("tr", "Turkish"),
    ("el", "Greek"),
    ("he", "Hebrew"),
    ("ar", "Arabic"),
    ("hi", "Hindi"),
    ("vi", "Vietnamese"),
    ("th", "Thai"),
    ("id", "Indonesian"),
    ("tl", "Tagalog"),
];

/// A language's name, or its tag.
pub fn language_name(tag: &str) -> String {
    COMMON_LANGUAGES
        .iter()
        .find(|(t, _)| *t == tag)
        .map_or_else(|| tag.to_owned(), |(_, n)| (*n).to_owned())
}

/// A choice in a select.
#[derive(Debug, Clone)]
pub struct Choice {
    /// What is sent.
    pub value: String,
    /// What is shown.
    pub label: String,
    /// Whether it is chosen.
    pub selected: bool,
}

/// A page number of the pager.
#[derive(Debug, Clone)]
pub struct PageLink {
    /// 1-based.
    pub number: usize,
    /// The query that shows it.
    pub query: String,
    /// Whether it is this page.
    pub current: bool,
}

/// The pager over a list.
#[derive(Debug, Clone, Default)]
pub struct Pager {
    /// `1–100 of 2,345`.
    pub range: String,
    /// The first, previous, next and last pages' queries; empty where there is none.
    pub first_page: String,
    /// The page before.
    pub previous: String,
    /// The page after.
    pub next: String,
    /// The last page.
    pub last_page: String,
    /// The numbered pages around this one.
    pub pages: Vec<PageLink>,
    /// The route the pages are fetched from.
    pub route: &'static str,
    /// What a page swaps.
    pub target: &'static str,
}

impl Pager {
    /// The pager for a page at `offset` of `total` rows, each page `with` the offset.
    pub fn new(
        offset: usize,
        total: usize,
        route: &'static str,
        target: &'static str,
        with: impl Fn(usize) -> String,
    ) -> Self {
        let pages = total.div_ceil(PAGE_SIZE).max(1);
        let here = offset / PAGE_SIZE;
        let end = (offset + PAGE_SIZE).min(total);
        let link = |page: usize| with(page * PAGE_SIZE);
        let near = here.saturating_sub(3)..(here + 4).min(pages);
        Self {
            range: if total == 0 {
                say("songs-range-none")
            } else {
                said(
                    &Said::new("songs-range")
                        .with("first", offset + 1)
                        .with("last", end)
                        .with("total", thousands(total)),
                )
            },
            first_page: if here > 1 { link(0) } else { String::new() },
            previous: if here > 0 {
                link(here - 1)
            } else {
                String::new()
            },
            next: if here + 1 < pages {
                link(here + 1)
            } else {
                String::new()
            },
            last_page: if here + 2 < pages {
                link(pages - 1)
            } else {
                String::new()
            },
            pages: if pages > 1 {
                near.map(|p| PageLink {
                    number: p + 1,
                    query: link(p),
                    current: p == here,
                })
                .collect()
            } else {
                Vec::new()
            },
            route,
            target,
        }
    }
}

/// `1234567` as `1,234,567`.
pub fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// The Songs page.
#[derive(Template)]
#[template(path = "songs.html")]
pub struct SongsPage {
    /// The header.
    pub chrome: Chrome,
    /// The filter bar, as asked.
    pub query: Filter,
    /// The favorites, for the filter and the curation tabs.
    pub favorites: Vec<FavoriteNode>,
    /// The packages, for the curation tab.
    pub packages: Vec<PackageRow>,
    /// The tags known, for the filter and the tag tab.
    pub known_tags: Vec<String>,
    /// The languages, for the filter and the language tab.
    pub languages: Vec<Choice>,
    /// The rows, drawn by [`SongRows`].
    pub rows: String,
    /// What narrows the list, as chips that remove themselves.
    pub chips: Vec<(String, String)>,
    /// Always false here: the chips are drawn in place.
    pub oob_chips: bool,
}

impl SongsPage {
    /// The letters of the A–Z strip.
    pub fn initials(&self) -> Vec<Choice> {
        let mut out = vec![Choice {
            value: String::new(),
            label: say("songs-all-initials"),
            selected: self.query.initial.is_empty(),
        }];
        for c in ('A'..='Z').chain(std::iter::once('#')) {
            out.push(Choice {
                value: c.to_string(),
                label: c.to_string(),
                selected: self.query.initial == c.to_string(),
            });
        }
        out
    }

    /// Whether any favorite is a working list.
    pub fn has_working_lists(&self) -> bool {
        self.favorites.iter().any(|f| f.temporary)
    }

    /// Whether the favorite filter is `id`.
    pub fn favorite_is(&self, id: &i64) -> bool {
        self.query.favorite == id.to_string()
    }
}

/// The rows of the Songs page: what `/songs/rows` answers.
#[derive(Template)]
#[template(path = "song_rows.html")]
pub struct SongRows {
    /// The rows.
    pub songs: Vec<SongRow>,
    /// What each row needs.
    pub ctx: RowContext,
    /// The pager.
    pub pager: Pager,
    /// The filter they were drawn with.
    pub query: Filter,
    /// Where the page starts.
    pub offset: usize,
    /// How many match.
    pub total: usize,
    /// Whether a scan is running.
    pub scanning: bool,
    /// The chips, sent out of band.
    pub chips: Vec<(String, String)>,
    /// True when answering /songs/rows: the chips are redrawn out of band. False inside the full
    /// page, which draws them in its filter panel, so the rows carry none.
    pub oob_chips: bool,
    /// Rows in a list are drawn closed.
    pub editing: bool,
    /// Rows in a list are drawn closed.
    pub picking: bool,
    /// No picker is open in a list.
    pub pick: Vec<PickFavorite>,
}

impl SongRows {
    /// The classes the view boxes set on the block.
    pub fn block_class(&self) -> String {
        let mut classes = Vec::new();
        if self.query.filename {
            classes.push("filenames");
        }
        if self.query.firstwords {
            classes.push("firstwords");
        }
        if self.query.warnings {
            classes.push("warnings");
        }
        classes.join(" ")
    }
}

/// One row of the Songs page, as an action redraws it.
#[derive(Template)]
#[template(source = "{% include \"song_row.html\" %}", ext = "html")]
pub struct SongRowOne {
    /// The song.
    pub song: SongRow,
    /// What each row needs.
    pub ctx: RowContext,
    /// Drawn with its title and artist boxes open.
    pub editing: bool,
    /// Drawn with its favorite picker open.
    pub picking: bool,
    /// The favorites the picker offers.
    pub pick: Vec<PickFavorite>,
}

/// A play button, redrawn.
#[derive(Template)]
#[template(path = "play_oob.html")]
pub struct PlayButtons {
    /// The songs whose buttons are redrawn.
    pub play_ids: Vec<String>,
    /// What each row needs.
    pub ctx: RowContext,
    /// A sentence for the toast tray.
    pub said: String,
    /// Whether it is a failure.
    pub bad: bool,
}

/// A song's own page.
#[derive(Template)]
#[template(path = "song.html")]
pub struct SongPage {
    /// The header.
    pub chrome: Chrome,
    /// The song.
    pub song: SongDetail,
    /// What its row needs.
    pub ctx: RowContext,
    /// Its suitability panel, drawn.
    pub score_panel: String,
    /// What it plays with, drawn: its parts, fixes and transpose, edited on its parts page.
    pub parts_summary: String,
    /// What is wrong with its words.
    pub lyrics_warnings: Vec<(String, String)>,
    /// Its files.
    pub files: Vec<String>,
    /// Its words, a line each.
    pub lyrics: Vec<String>,
    /// The favorites it could be put in.
    pub favorites: Vec<PickFavorite>,
    /// Its notes and channels, said.
    pub notes_said: String,
    /// Which channel plays the sung line, said.
    pub melody_said: String,
    /// How its chords would show on the piano rolls, and how far they agree with its chart.
    pub chords_said: String,
}

impl SongPage {
    /// The lyrics suitability's components as `(name, score)`.
    pub fn lyrics_components(&self) -> Vec<(String, String)> {
        ["component-lyrics", "component-sync"]
            .iter()
            .zip(self.song.lyrics_components.iter())
            .map(|(n, v)| {
                (
                    say(n),
                    v.map_or_else(
                        || "—".to_owned(),
                        |v| said(&Said::new("component-of-three").with("value", v)),
                    ),
                )
            })
            .collect()
    }
}

/// A song's parts page.
#[derive(Template)]
#[template(path = "song_parts_page.html")]
pub struct SongPartsPage {
    /// The header.
    pub chrome: Chrome,
    /// The song.
    pub song: SongDetail,
    /// Its parts panel, drawn: the parts, fixes and transpose a curator edits.
    pub parts_panel: String,
    /// Its suitability panel, drawn: swapped again after every edit.
    pub score_panel: String,
}

/// A song's suitability panel: drawn in its page, and again after every edit of its parts, out of
/// band beside the parts panel.
#[derive(Template)]
#[template(path = "song_score.html")]
pub struct ScorePanel {
    /// The song.
    pub song: SongDetail,
    /// What its row needs.
    pub ctx: RowContext,
    /// Its warnings.
    pub warnings: Vec<(String, String)>,
    /// Whether it is swapped in out of band.
    pub oob: bool,
}

impl ScorePanel {
    /// The panel of `song`.
    #[must_use]
    pub fn of(song: &SongDetail, ctx: RowContext, oob: bool) -> Self {
        Self {
            song: song.clone(),
            ctx,
            warnings: song
                .row
                .parsed_warnings()
                .into_iter()
                .map(|w| (w.code, w.message))
                .collect(),
            oob,
        }
    }

    /// The components as `(name, score)`.
    pub fn components(&self) -> Vec<(String, String)> {
        let names = [
            "component-arrangement",
            "component-channels",
            "component-selectors",
            "component-range",
        ];
        let mut out: Vec<(String, String)> = names
            .iter()
            .zip(self.song.components.iter())
            .map(|(n, v)| {
                (
                    say(n),
                    v.map_or_else(
                        || "—".to_owned(),
                        |v| said(&Said::new("component-of-two").with("value", v)),
                    ),
                )
            })
            .collect();
        out.push((
            say("component-curator"),
            self.song.row.user_score.map_or_else(
                || say("component-not-rated"),
                |s| {
                    said(
                        &Said::new("component-rated")
                            .with("value", ((s + 2) / 5).min(2))
                            .with("rating", s),
                    )
                },
            ),
        ));
        out
    }
}

/// The Open page.
#[derive(Template)]
#[template(path = "open.html")]
pub struct OpenPage {
    /// The folder open now.
    pub current: Option<String>,
    /// The folders opened before.
    pub recent: Vec<RecentFolder>,
    /// Why the last open failed.
    pub error: Option<String>,
    /// Whether the page is in the Builder's own window.
    pub windowed: bool,
    /// A path to start the typed box at.
    pub start: String,
}

/// A folder opened before.
#[derive(Debug, Clone)]
pub struct RecentFolder {
    /// Its path.
    pub path: String,
    /// Its last segment.
    pub name: String,
    /// Whether it is there.
    pub present: bool,
    /// Whether it still holds a database.
    pub indexed: bool,
}

impl RecentFolder {
    /// Whether opening it can work.
    pub fn openable(&self) -> bool {
        self.present && self.indexed
    }
}

/// The folder browser on the Open page.
#[derive(Template)]
#[template(path = "open_list.html")]
pub struct OpenList {
    /// The folder stood in, `None` for the list of drives.
    pub here: Option<String>,
    /// Its parent.
    pub parent: Option<String>,
    /// Whether it holds a database.
    pub indexed: bool,
    /// The folders in it: name, path, whether each holds a database.
    pub folders: Vec<(String, String, bool)>,
    /// Home and the like.
    pub places: Vec<(String, String)>,
    /// Why it could not be read.
    pub error: Option<String>,
}

/// The Scan page.
#[derive(Template)]
#[template(path = "scan.html")]
pub struct ScanPage {
    /// The header.
    pub chrome: Chrome,
    /// Whether a scan is running.
    pub running: bool,
    /// When the last one finished.
    pub last_scan: Option<String>,
    /// The progress panel.
    pub progress: String,
    /// The failures panel.
    pub failures: String,
    /// What a scan reads, said with the root.
    pub reads: String,
}

/// The progress panel of a scan.
#[derive(Template)]
#[template(path = "progress.html")]
pub struct ProgressPanel {
    /// Whether it is still going.
    pub running: bool,
    /// How far, 0–100.
    pub percent: u32,
    /// What it is doing.
    pub phase: String,
    /// `N files found · N read of N`.
    pub tally: String,
    /// `N could not be read`, when any.
    pub failed_said: Option<String>,
    /// Whether it was asked to stop.
    pub stopping: bool,
    /// Why it failed.
    pub error: Option<String>,
    /// Whether it stopped early.
    pub canceled: bool,
    /// Whether it finished.
    pub finished: bool,
    /// Its steps: name, state (`done`, `running`, `waiting`, `skipped`), how long.
    pub steps: Vec<(String, &'static str, Option<String>)>,
    /// Whether anything was found.
    pub found_any: bool,
}

impl ProgressPanel {
    /// Whether it finished well.
    pub fn succeeded(&self) -> bool {
        self.finished && self.error.is_none() && !self.canceled
    }
}

/// The failures panel of the Scan page.
#[derive(Template)]
#[template(path = "failures.html")]
pub struct FailuresPanel {
    /// Failures not set aside.
    pub failures: Vec<Failure>,
    /// Failures set aside.
    pub dismissed: Vec<Failure>,
}

impl FailuresPanel {
    /// `N files set aside`.
    pub fn dismissed_count(&self) -> String {
        let n: u32 = self.dismissed.iter().map(|f| f.count).sum();
        count("failures-dismissed", n)
    }
}

/// The Favorites page.
#[derive(Template)]
#[template(path = "favorites.html")]
pub struct FavoritesPage {
    /// The header.
    pub chrome: Chrome,
    /// The table.
    pub table: String,
}

/// KaraokeMachine's favorites, offered for an import, each ticked or not.
#[derive(Template)]
#[template(path = "kmbuild_lists.html")]
pub struct KmbuildLists {
    /// Every list, and whether it starts ticked.
    pub lists: Vec<(pm_curation::db::import::KmList, bool)>,
    /// Why there are none: the file is not a `.kmbuild`, or none was given.
    pub problem: String,
}

/// The favorites table.
#[derive(Template)]
#[template(path = "favorites_table.html")]
pub struct FavoritesTable {
    /// Every favorite, and whether the working lists start at it.
    pub favorites: Vec<(FavoriteNode, bool)>,
    /// Sent out of band.
    pub oob: bool,
}

/// The Packages page.
#[derive(Template)]
#[template(path = "packages.html")]
pub struct PackagesPage {
    /// The header.
    pub chrome: Chrome,
    /// The publisher a new package starts with.
    pub publisher: String,
    /// The table.
    pub table: String,
}

/// The packages table.
#[derive(Template)]
#[template(path = "packages_table.html")]
pub struct PackagesTable {
    /// Every package.
    pub packages: Vec<PackageRow>,
    /// Sent out of band.
    pub oob: bool,
}

/// A package's page.
#[derive(Template)]
#[template(path = "package.html")]
pub struct PackagePage {
    /// The header.
    pub chrome: Chrome,
    /// The package.
    pub package: PackageRow,
    /// Its songs.
    pub members: String,
    /// The favorites it is sourced from, drawn.
    pub sourcing: String,
    /// The file it builds to by default.
    pub out_file: String,
    /// The renumber button, said with the first number.
    pub renumber: String,
    /// What the renumber button asks first.
    pub renumber_confirm: String,
    /// The song library Send goes to, said on its button; `None` when none is chosen.
    pub send: Option<String>,
}

/// The favorites a package is sourced from, and the picker for one more.
#[derive(Template)]
#[template(path = "package_sourcing.html")]
pub struct PackageSourcing {
    /// The package.
    pub package_id: String,
    /// The favorites it is sourced from.
    pub sources: Vec<FavoriteNode>,
    /// The favorites it is not sourced from.
    pub choices: Vec<FavoriteNode>,
    /// Whether any favorite exists.
    pub any_favorites: bool,
    /// Sent out of band.
    pub oob: bool,
}

/// A package's songs.
#[derive(Template)]
#[template(path = "package_members.html")]
pub struct PackageMembers {
    /// The package.
    pub package_id: String,
    /// Its songs.
    pub rows: Vec<PackageMember>,
    /// Sent out of band.
    pub oob: bool,
}

/// The Folders page.
#[derive(Template)]
#[template(path = "folders.html")]
pub struct FoldersPage {
    /// The header.
    pub chrome: Chrome,
    /// The folder browsed.
    pub path: String,
    /// Its parent.
    pub parent: String,
    /// The way down to it: name, path.
    pub crumbs: Vec<(String, String)>,
    /// What is in it.
    pub folders: Vec<FolderRow>,
    /// The sort, as `&sort=…`.
    pub sort_suffix: String,
    /// The column heads: (suffix, arrow) for name, songs, suitability.
    pub heads: [(String, &'static str); 3],
}

/// The Duplicates page.
#[derive(Template)]
#[template(path = "duplicates.html")]
pub struct DuplicatesPage {
    /// The header.
    pub chrome: Chrome,
    /// How the songs are grouped.
    pub groups: usize,
    /// Versions set aside.
    pub hidden: usize,
    /// Songs with identical copies.
    pub identical: usize,
    /// The groups and the versions set aside, said.
    pub found: String,
}

/// The Lyrics page.
#[derive(Template)]
#[template(path = "lyric_search.html")]
pub struct LyricSearchPage {
    /// The header.
    pub chrome: Chrome,
    /// What was typed.
    pub q: String,
    /// The favorites, to file what was found.
    pub favorites: Vec<FavoriteNode>,
    /// The hits.
    pub hits: String,
}

/// The hits of the lyric search.
#[derive(Template)]
#[template(path = "lyric_hits.html")]
pub struct LyricHits {
    /// Whether anything was typed.
    pub searched: bool,
    /// Whether any song has words.
    pub indexed: bool,
    /// The hits.
    pub hits: Vec<LyricHit>,
    /// What each row needs.
    pub ctx: RowContext,
    /// The pager.
    pub pager: Pager,
    /// Rows in a list are drawn closed.
    pub editing: bool,
    /// Rows in a list are drawn closed.
    pub picking: bool,
    /// No picker is open in a list.
    pub pick: Vec<PickFavorite>,
}

/// The Settings page.
#[derive(Template)]
#[template(path = "settings.html")]
pub struct SettingsPage {
    /// The header.
    pub chrome: Chrome,
    /// Who new packages are published by.
    pub publisher: String,
    /// Tags offered before any song carries them, comma-separated.
    pub default_tags: String,
    /// Where packages are written.
    pub out_folder: String,
    /// The default when that is empty.
    pub out_default: String,
    /// The database's path.
    pub database: String,
    /// Where these are kept, said.
    pub kept: String,
    /// The KaraokeMachine `.kmbuild` in the same folder, offered for an import; empty for none.
    pub kmbuild: String,
    /// The SoundFont test play uses, or why none.
    pub sound: String,
    /// Whether the row's ▶ plays on the PianoMachine app.
    pub on_app: bool,
    /// The port the app listens on as set; empty for the default.
    pub app_port: String,
    /// The default port, shown in the empty box.
    pub app_default: String,
    /// The languages the pages can speak, the one speaking now chosen.
    pub locales: Vec<Choice>,
    /// The song library panel, drawn.
    pub library: String,
}

/// The song library panel on the Settings page: the library packages are sent to, the code, an
/// address box, and the libraries found on the home network. Swapped whole by what it posts.
#[derive(Template)]
#[template(path = "library_panel.html")]
pub struct LibraryPanel {
    /// The library chosen, said with its address; empty for none.
    pub chosen: String,
    /// What the address box holds.
    pub address: String,
    /// What came of the last press; empty for none.
    pub message: String,
    /// Whether it went well.
    pub ok: bool,
    /// Whether the code was what was refused, so its box is where the typing goes.
    pub code_again: bool,
}

/// One song library found advertising itself on the home network: KaraokeMachine's
/// `DiscoveredMachine`, for libraries only.
pub struct DiscoveredLibrary {
    /// What it calls itself.
    pub name: String,
    /// Its base URL, which choosing it tries.
    pub url: String,
    /// Its id, which it must answer with when chosen.
    pub id: String,
    /// Whether it is the library already chosen.
    pub current: bool,
}

/// The libraries found, as rows: a function of the sightings, so a test can hand it some without
/// opening a socket, as KaraokeMachine's `discovered_rows`.
pub fn discovered_rows(
    found: Vec<pm_api::discover::Sighting>,
    chosen: Option<&pm_curation::chosen::Chosen>,
) -> Vec<DiscoveredLibrary> {
    found
        .into_iter()
        .map(|seen| DiscoveredLibrary {
            current: chosen.is_some_and(|c| c.id == seen.id),
            url: format!("http://{}:{}", seen.host, seen.port),
            name: seen.name,
            id: seen.id,
        })
        .collect()
}

/// What a look on the network turned up, swapped in under the code box. **Never applied by
/// itself**: every row is a button somebody presses, as KaraokeMachine's.
#[derive(Template)]
#[template(path = "discovered.html")]
pub struct DiscoveredFragment {
    /// What was found, by name.
    pub libraries: Vec<DiscoveredLibrary>,
}

/// A page that says why something could not be shown, inside the layout.
#[derive(Template)]
#[template(path = "error.html")]
pub struct ErrorPage {
    /// The header.
    pub chrome: Chrome,
    /// What went wrong.
    pub message: String,
}

/// A count and a button that does it: the confirmation a write over a whole filter asks for.
#[derive(Template)]
#[template(path = "confirm.html")]
pub struct Confirm {
    /// What will happen.
    pub said: String,
    /// Where the button posts.
    pub action: String,
    /// What it includes.
    pub include: &'static str,
    /// What it swaps.
    pub target: String,
}

/// A text field of the filter: its chip's key, its value, and how to take it away.
type Narrowing<'a> = (&'static str, &'a str, fn(&mut Filter));

/// The chips for what narrows a filter: label, the query without it.
pub fn chips(filter: &Filter, favorites: &[FavoriteNode]) -> Vec<(String, String)> {
    let f = filter;
    let mut out = Vec::new();
    let mut chip = |key: &'static str, value: &str, without: Filter| {
        out.push((
            said(&Said::new(key).with("value", value)),
            without.query_string(false),
        ));
    };
    let favorite_name = favorites
        .iter()
        .find(|x| x.id.to_string() == f.favorite)
        .map_or_else(|| f.favorite.clone(), |x| x.name.clone());
    let chords = match f.chords.as_str() {
        "shown" => say("songs-chords-shown"),
        "chart" => say("songs-chords-chart"),
        "agrees" => say("songs-chords-agrees"),
        "few" => say("songs-chords-few"),
        "good" => say("songs-chords-good"),
        "poor" => say("songs-chords-poor"),
        other => other.to_owned(),
    };
    let curated = match f.curated.as_str() {
        "edited" => say("songs-curated-edited"),
        "suggested" => say("songs-curated-suggested"),
        other => other.to_owned(),
    };
    // Each text field, its chip, and the filter without it.
    let texts: [Narrowing<'_>; 17] = [
        ("chip-words", &f.q, |f| f.q.clear()),
        ("chip-artist", &f.artist, |f| f.artist.clear()),
        ("chip-initial", &f.initial, |f| f.initial.clear()),
        ("chip-folder", &f.folder, |f| f.folder.clear()),
        ("chip-favorite", &favorite_name, |f| f.favorite.clear()),
        ("chip-suitability", &f.suitability, |f| {
            f.suitability.clear()
        }),
        ("chip-lyrics-suitability", &f.lyrics_suitability, |f| {
            f.lyrics_suitability.clear()
        }),
        ("chip-user-score", &f.user_score, |f| f.user_score.clear()),
        ("chip-filed", &f.favorited, |f| f.favorited.clear()),
        ("chip-copies", &f.copies, |f| f.copies.clear()),
        ("chip-added", &f.added, |f| f.added.clear()),
        ("chip-language", &f.language, |f| f.language.clear()),
        ("chip-parts", &f.parts, |f| f.parts.clear()),
        ("chip-curated", &curated, |f| f.curated.clear()),
        ("chip-lyrics", &f.words, |f| f.words.clear()),
        ("chip-chords", &chords, |f| f.chords.clear()),
        (
            "chip-every-version",
            if f.versions == "all" { "all" } else { "" },
            |f| {
                f.versions.clear();
            },
        ),
    ];
    for (key, value, clear) in texts {
        if !value.is_empty() {
            let mut without = f.clone();
            clear(&mut without);
            chip(key, value, without);
        }
    }
    for tag in f.tag_list() {
        let rest: Vec<String> = f.tag_list().into_iter().filter(|t| *t != tag).collect();
        chip(
            "chip-tag",
            &tag,
            Filter {
                tags: rest.join(","),
                ..f.clone()
            },
        );
    }
    if f.unpackaged {
        chip(
            "chip-unpackaged",
            "",
            Filter {
                unpackaged: false,
                ..f.clone()
            },
        );
    }
    if f.deleted {
        chip(
            "chip-deleted",
            "",
            Filter {
                deleted: false,
                ..f.clone()
            },
        );
    }
    out
}

/// A query value, percent-encoded, for templates.
pub fn enc(value: &str) -> String {
    encode(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_helpers() {
        assert_eq!(thousands(1_234_567), "1,234,567");
        assert_eq!(thousands(12), "12");
        assert_eq!(
            highlight("a \u{1}b\u{2} c"),
            vec![
                ("a ".to_owned(), false),
                ("b".to_owned(), true),
                (" c".to_owned(), false)
            ]
        );
        let pager = Pager::new(200, 1000, "/songs/rows", "#rows", |o| format!("offset={o}"));
        assert_eq!(pager.range, "201–300 of 1,000");
        assert_eq!(pager.previous, "offset=100");
        assert_eq!(pager.first_page, "offset=0");
        assert_eq!(pager.last_page, "offset=900");
        assert_eq!(suitability_class(&Some(9)), "high");
    }

    /// The libraries found are buttons to choose each, the one chosen marked as in use, and never
    /// anything that plays.
    #[test]
    fn the_libraries_found_are_drawn_as_choices() {
        let seen = |id: &str, last: u8, name: &str| pm_api::discover::Sighting {
            id: id.to_owned(),
            name: name.to_owned(),
            version: "1".to_owned(),
            host: std::net::Ipv4Addr::new(192, 168, 1, last),
            port: 7372,
            auth: false,
        };
        let chosen = pm_curation::chosen::Chosen {
            url: "http://192.168.1.20:7372".to_owned(),
            id: "0123456789abcdef".to_owned(),
            ..Default::default()
        };
        let rows = discovered_rows(
            vec![
                seen("0123456789abcdef", 77, "Study"),
                seen("fedcba9876543210", 30, "Attic"),
            ],
            Some(&chosen),
        );
        assert!(rows[0].current, "known by its id at a new address");
        assert!(!rows[1].current);
        let drawn = DiscoveredFragment { libraries: rows }.draw().unwrap();
        assert!(drawn.contains("http://192.168.1.77:7372") && drawn.contains("Attic"));
        assert_eq!(drawn.matches("hx-post=\"/settings/library\"").count(), 2);
        assert_eq!(drawn.matches("in use").count(), 1);
        assert!(!drawn.contains("play"), "{drawn}");
        let none = DiscoveredFragment {
            libraries: Vec::new(),
        }
        .draw()
        .unwrap();
        assert!(none.contains("No song library found yet"), "{none}");
    }
}
