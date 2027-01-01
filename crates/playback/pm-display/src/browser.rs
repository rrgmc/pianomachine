//! The song list: a title row, a search field, the filters, and the songs as a grid of rows or
//! as a table, a column for each thing known of a song.
//!
//! This module only lays out and draws; which songs match, which is selected and which are
//! favorites is the app's. [`BrowserLayout`] lays everything out with no drawing, so a click is
//! mapped to what it hits without drawing.

use std::borrow::Cow;

use sdl3::render::{FRect, WindowCanvas};

use crate::battery::{self, Battery};
use crate::choices::{ChoiceHit, ChoiceLayout, ChoiceList};
use crate::color::Rgb;
use crate::frame::{SongFrame, clock};
use crate::text::Text;
use crate::ui::{self, Align, Glyph, Kind, Layer, Scale, Size, Style, theme};

/// Which songs the list shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SongFilter {
    /// Every song.
    #[default]
    All,
    /// The songs opened last, most recent first.
    Recent,
    /// The songs in one favorites folder, by its index among the folders.
    Favorites(usize),
    /// The songs of one package, by its index among the packages.
    Package(usize),
    /// The loose MIDI and KAR files of the folder open.
    Folder,
}

/// One song as the list shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserRow {
    /// The title, drawn bright.
    pub title: String,
    /// Who performs it, drawn dim under the title.
    pub artist: Option<String>,
    /// How long it plays, in milliseconds; 0 when it is not known.
    pub duration_ms: u32,
    /// How many parts it has.
    pub parts: usize,
    /// Whether it is starred: in a favorites folder.
    pub favorite: bool,
    /// Why the song does not play, if it was checked and does not: the row is drawn dimmed,
    /// marked unplayable, with the reason when it is selected.
    pub problem: Option<String>,
    /// How well it suits playing along, 0 to 10; `None` until it is known.
    pub play: Option<u8>,
    /// How well its words serve singing along, 0 to 10; `None` when it has no words, or until it
    /// is known.
    pub sing: Option<u8>,
    /// How good a chord sheet of it would be, 0 to 10; `None` when it has no chords, or until it
    /// is known.
    pub chords: Option<u8>,
}

/// What a click on the song list hits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserHit {
    /// The search field: on a touch screen, it shows the on-screen keyboard.
    Search,
    /// The cross that empties the search.
    ClearSearch,
    /// A filter.
    Filter(SongFilter),
    /// The language chip, which opens the list of the songs' languages.
    Language,
    /// The one chip the packages take when theirs would crowd the list: it opens a list of them.
    Packages,
    /// The one chip the favorites folders take when theirs would crowd the list: it opens a list
    /// of them.
    FavoriteFolders,
    /// The "more" at the end of the chip of the favorites folder shown, by its index: opens the
    /// folder's own list.
    FolderMenu(usize),
    /// A song, by its place among those in view.
    Song(usize),
    /// A song's star, by its place among those in view.
    Star(usize),
    /// Back to the song open.
    Back,
    /// Opens a MIDI or KAR file with the system's file dialog.
    OpenFile,
    /// Opens the folders list: the folder to read loose files from, and the ones read before.
    Folders,
    /// Installs packages: the system's file dialog, or on a device its document picker.
    Install,
    /// Adds the sample songs the app carries ([`BrowserFrame::samples_under`]).
    Samples,
    /// Shows how to reach the app from a phone or a computer: the page's address, its QR code
    /// and the code ([`BrowserFrame::page`]).
    Page,
    /// Controls another app on the home network from this one ([`BrowserFrame::remote`]).
    Remote,
    /// Stops controlling the other app: the remote's own song list ([`BrowserFrame::leave`]).
    Leave,
    /// The songs as a table (`true`) or as a grid.
    Table(bool),
    /// The scroll bar at the right of the songs, which a press drags.
    Scrollbar,
}

/// A window narrower than this many points is laid out as a phone's in portrait: the title row's
/// buttons as pictures alone, and narrower margins.
const NARROW_PT: f32 = 600.0;

/// A window shorter than this many points is laid out as a phone's in landscape: the search field
/// takes the title row, in place of the product's name and the subtitle, so more songs fit.
const SHORT_PT: f32 = 480.0;

/// How far under the top of the songs' room, in points, an empty list says so.
const EMPTY_TOP_PT: f32 = 8.0;

/// The most lines the filter chips take: past it the packages, and then the favorites folders,
/// are one chip each that opens a list of them, so the songs keep the screen.
const CHIP_LINES: usize = 2;

/// What the list's layout depends on: the window, the scale, and the filters.
#[derive(Debug, Clone, Copy)]
pub struct BrowserFrame<'a> {
    /// The window's width and height, in pixels.
    pub size: (f32, f32),
    /// Points to pixels, and whether the screen is touched.
    pub scale: Scale,
    /// The favorites folders' names, a filter each.
    pub folders: &'a [String],
    /// The packages' names, a filter each.
    pub packages: &'a [String],
    /// The filter chosen: a chip standing for several packages or folders names the one chosen.
    pub filter: SongFilter,
    /// What the language chip says, after the filters; `None` leaves it out, as when no song
    /// has a language.
    pub language: Option<&'a str>,
    /// The language of what this crate words.
    pub locale: sm_locale::Locale,
    /// Whether the songs are a table, a line each with a column for each thing known, rather
    /// than a grid.
    pub table: bool,
    /// Whether the title row offers to open a file with the system's file dialog.
    pub open_file: bool,
    /// Whether the title row offers the folders list, which opens a folder of loose MIDI and KAR
    /// files.
    pub open_folder: bool,
    /// Whether the title row offers to install packages chosen in the system's file dialog or
    /// document picker.
    pub install: bool,
    /// Whether the title row offers the card with the page's address, its QR code and the code:
    /// whenever the home network is listened to, and always on a television.
    pub page: bool,
    /// Whether the title row offers to control another app on the home network, as its remote.
    pub remote: bool,
    /// Whether the title row offers to stop controlling the other app: the list is that app's,
    /// shown on its remote.
    pub leave: bool,
    /// What the folder's chip says: the name of the folder of loose files open. `None` leaves the
    /// chip out, as when no folder is open.
    pub folder: Option<&'a str>,
    /// How much of the first line of songs in view is scrolled out at the top, as a share of a
    /// line (`0.0..1.0`): the songs move up by it, and a line more shows, cut at the bottom.
    pub scrolled: f32,
    /// The line at the bottom: how many songs match, and the keys, as hints set apart by two
    /// spaces or more. A window too narrow for it on one line takes it on more, between two
    /// hints, and the songs end higher.
    pub footer: &'a str,
    /// Which build this is, such as `v1.20.0`, at the right end of the footer's first line, left
    /// of the battery: the one place every platform shows, where a television, a phone and a
    /// tablet have no title bar. `None` draws nothing, as the README's screenshots pass, so a
    /// release does not change their pictures.
    pub version: Option<&'a str>,
    /// What the list says with no songs ([`BrowserView::empty`]), when a button that adds the sample
    /// songs stands under it. `None` leaves the button out.
    pub samples_under: Option<&'a str>,
}

/// What the song list shows this frame.
#[derive(Debug, Clone, Copy)]
pub struct BrowserView<'a> {
    /// The product's name, at the top left: not translated.
    pub product: &'a str,
    /// What has been typed.
    pub query: &'a str,
    /// Whether typing goes to the search now: its caret is drawn.
    pub typing: bool,
    /// The filter chosen.
    pub filter: SongFilter,
    /// Whether a language is chosen, so its chip is drawn lit.
    pub language: bool,
    /// The rows in view, from the list's first.
    pub rows: &'a [BrowserRow],
    /// How many songs the list has, in view or not, for the scroll bar.
    pub total: usize,
    /// Which of the list's songs is the first in view, for the scroll bar.
    pub first: usize,
    /// Whether the scroll bar is being dragged, so its thumb is drawn lit.
    pub scrolling: bool,
    /// Which of `rows` is selected, if it is in view.
    pub selected: Option<usize>,
    /// Under the product's name: how many songs there are, and in how many packages.
    pub subtitle: &'a str,
    /// What the list says when no song shows.
    pub empty: &'a str,
    /// Problems and notices, drawn over the bottom of the list.
    pub messages: &'a [String],
    /// Whether a song is open, so the title row offers the way back to it.
    pub back: bool,
    /// A list to pick from, over the middle of the list, if one is open.
    pub choices: Option<&'a ChoiceList>,
    /// Where the mouse is, to light what is under it.
    pub pointer: Option<(f32, f32)>,
    /// The device's battery, at the footer's right end; `None` on a computer.
    pub battery: Option<Battery>,
}

/// A filter chip, as the layout places it.
struct Chip {
    label: String,
    glyph: Option<Glyph>,
    hit: BrowserHit,
    /// Whether a thin rule goes before it: the first of the favorites folders.
    rule: bool,
    /// The favorites folder whose list a "more" at its end opens: the folder shown's chip.
    more: Option<usize>,
}

/// Where the song list's parts lie in a frame, in pixels.
#[derive(Debug, Clone)]
pub struct BrowserLayout {
    /// The title row, the search field and the filters.
    chrome: Layer<BrowserHit>,
    /// The search field.
    search: FRect,
    /// Where the songs lie.
    list: FRect,
    /// How many songs a line holds.
    pub cols: usize,
    /// How many lines of songs fit.
    pub rows: usize,
    /// A song's width and height, and the gap between two.
    cell: (f32, f32, f32),
    /// The footer's lines, together.
    footer: FRect,
    /// What the footer says, a line each: [`BrowserFrame::footer`] wrapped to its width, less the
    /// version's room.
    footer_lines: Vec<String>,
    /// Which build this is, at the right end of the footer's first line: [`BrowserFrame::version`].
    version: Option<String>,
    /// How much of the first line in view is scrolled out at the top, as a share of a line:
    /// [`BrowserFrame::scrolled`].
    scrolled: f32,
    /// The scroll bar's track, in the margin right of the songs.
    track: FRect,
    /// Where the title row's first button starts, in pixels from the left: the product's name
    /// stays left of it.
    title_room: f32,
    /// Where a press takes the scroll bar: the whole margin right of the songs.
    bar: FRect,
    /// Whether the songs are a table: one column of lines, under a line naming the columns.
    table: bool,
    /// Whether the window is as narrow as a phone in portrait: a table's lines are two, the title
    /// over the rest, and no line names the columns.
    narrow: bool,
    /// Whether the search field is in the title row, a short window's, so no name is drawn there.
    search_in_title: bool,
    size: (f32, f32),
    scale: Scale,
}

impl BrowserLayout {
    /// The title row, the search field and the filters: what a television's highlight moves over
    /// above the songs ([`crate::highlight`]).
    #[must_use]
    pub fn chrome(&self) -> &Layer<BrowserHit> {
        &self.chrome
    }

    /// The song list laid out in `frame`, its text drawn with `text`; `back` offers the way back to
    /// the song open.
    #[must_use]
    pub fn new(text: &Text, frame: &BrowserFrame, back: bool) -> Self {
        let s = frame.scale;
        let words = crate::words::messages(frame.locale);
        let (width, height) = frame.size;
        let mut chrome = Layer::new(s, crate::ui::THEME);
        let title_h = SongFrame::title_h(s);
        let pad = s.pt(12.0);
        let t = s.target();
        chrome.fill(FRect::new(0.0, 0.0, width, title_h), theme::PANEL, 0.0);
        chrome.fill(
            FRect::new(0.0, title_h - s.pt(1.0), width, s.pt(1.0)),
            theme::LINE,
            0.0,
        );
        // A window as narrow as a phone in portrait shows the title row's buttons as pictures
        // alone, so the product's name keeps its room, and the list's margins are narrower.
        let narrow = width < s.pt(NARROW_PT);
        let mut right = width - pad;
        let mut title_room = right;
        let mut placed = false;
        let buttons = [
            (
                frame.leave,
                "browser-leave",
                Some(Glyph::Close),
                BrowserHit::Leave,
            ),
            (back, "browser-back", Some(Glyph::Play), BrowserHit::Back),
            (
                frame.page,
                "browser-page",
                Some(Glyph::Qr),
                BrowserHit::Page,
            ),
            (
                frame.remote,
                "browser-remote",
                Some(Glyph::Remote),
                BrowserHit::Remote,
            ),
            (
                frame.open_file,
                "browser-open-file",
                None,
                BrowserHit::OpenFile,
            ),
            (
                frame.open_folder,
                "browser-folders",
                Some(Glyph::Folder),
                BrowserHit::Folders,
            ),
            (
                frame.install,
                "browser-install",
                Some(Glyph::Plus),
                BrowserHit::Install,
            ),
        ];
        for (shown, key, glyph, hit) in buttons {
            if !shown {
                continue;
            }
            if placed {
                right -= s.pt(8.0);
            }
            placed = true;
            let (label, glyph) = if narrow {
                (String::new(), Some(glyph.unwrap_or(Glyph::File)))
            } else {
                (words.msg(key).into_owned(), glyph)
            };
            let w = if narrow {
                t
            } else {
                ui::button_width(text, s, &label, glyph)
            };
            right -= w;
            chrome.button(
                FRect::new(right, (title_h - t) / 2.0, w, t),
                (&label, glyph),
                Style::Chip,
                false,
                hit,
            );
            title_room = right;
        }

        let margin = if narrow {
            s.pt(14.0)
        } else if s.is_touch() {
            s.pt(28.0)
        } else {
            s.pt(24.0)
        };
        let inner = (width - 2.0 * margin).max(1.0);
        let search_h = s.target().max(s.pt(40.0));
        // A window as short as a phone in landscape takes the search into the title row, left of
        // its buttons, unless they leave it too little room: the songs get the line it took.
        let in_title = (title_room - s.pt(12.0) - margin).min(inner);
        let search_in_title = height < s.pt(SHORT_PT) && in_title >= s.pt(200.0);
        let search = if search_in_title {
            FRect::new(margin, (title_h - search_h) / 2.0, in_title, search_h)
        } else {
            FRect::new(margin, title_h + s.pt(16.0), inner, search_h)
        };
        chrome.fill(search, theme::RAISED, s.pt(12.0));
        chrome.push(
            search,
            Kind::Outline {
                color: theme::LINE,
                radius: s.pt(12.0),
            },
            Some(BrowserHit::Search),
        );
        let glyph = ui::glyph_side(s);
        chrome.push(
            FRect::new(
                search.x + s.pt(12.0),
                search.y + (search.h - glyph) / 2.0,
                glyph,
                glyph,
            ),
            Kind::Picture {
                glyph: Glyph::Search,
                color: theme::DIM,
            },
            None,
        );

        // At the right of the filters' first line, the songs as a grid or as a table.
        let gap = s.pt(8.0);
        let modes_w = 2.0 * t + gap;
        let modes_y = if search_in_title {
            title_h
        } else {
            search.y + search.h
        } + s.pt(12.0);
        for (i, (glyph, table)) in [(Glyph::Every, false), (Glyph::Rows, true)]
            .into_iter()
            .enumerate()
        {
            chrome.button(
                FRect::new(
                    margin + inner - modes_w + i as f32 * (t + gap),
                    modes_y,
                    t,
                    t,
                ),
                ("", Some(glyph)),
                Style::PlainAccent,
                frame.table == table,
                BrowserHit::Table(table),
            );
        }
        let inner_filters = (inner - modes_w - gap).max(1.0);

        // The chips, wrapping onto more lines when they do not fit on one: All, Recent, the
        // packages and the language, then a rule and the favorites folders, each with a star.
        // Past `CHIP_LINES` lines the packages, and then the folders, are one chip each that
        // opens a list of them, so a phone with many packages or folders keeps room for songs.
        let chips = |packages_one: bool, folders_one: bool| -> Vec<Chip> {
            let chip = |label: String, glyph, hit| Chip {
                label,
                glyph,
                hit,
                rule: false,
                more: None,
            };
            // The folder shown, whose chip ends in a "more" that opens its list.
            let shown = match frame.filter {
                SongFilter::Favorites(i) if i < frame.folders.len() => Some(i),
                _ => None,
            };
            let mut chips = vec![
                chip(
                    words.msg("browser-all").into_owned(),
                    None,
                    BrowserHit::Filter(SongFilter::All),
                ),
                chip(
                    words.msg("browser-recent").into_owned(),
                    None,
                    BrowserHit::Filter(SongFilter::Recent),
                ),
            ];
            if packages_one {
                let label = match frame.filter {
                    SongFilter::Package(i) if i < frame.packages.len() => frame.packages[i].clone(),
                    _ => words.msg("browser-packages").into_owned(),
                };
                chips.push(chip(label, None, BrowserHit::Packages));
            } else {
                chips.extend(frame.packages.iter().enumerate().map(|(i, name)| {
                    chip(
                        name.clone(),
                        None,
                        BrowserHit::Filter(SongFilter::Package(i)),
                    )
                }));
            }
            chips.extend(frame.folder.map(|name| {
                chip(
                    name.to_owned(),
                    Some(Glyph::Folder),
                    BrowserHit::Filter(SongFilter::Folder),
                )
            }));
            chips.extend(
                frame
                    .language
                    .map(|label| chip(label.to_owned(), None, BrowserHit::Language)),
            );
            let first_folder = chips.len();
            if folders_one {
                let label = match frame.filter {
                    SongFilter::Favorites(i) if i < frame.folders.len() => frame.folders[i].clone(),
                    _ => words.msg("browser-favorites").into_owned(),
                };
                chips.push(Chip {
                    more: shown,
                    ..chip(label, Some(Glyph::StarFilled), BrowserHit::FavoriteFolders)
                });
            } else {
                chips.extend(frame.folders.iter().enumerate().map(|(i, name)| Chip {
                    more: (shown == Some(i)).then_some(i),
                    ..chip(
                        name.clone(),
                        Some(Glyph::StarFilled),
                        BrowserHit::Filter(SongFilter::Favorites(i)),
                    )
                }));
            }
            if let Some(chip) = chips.get_mut(first_folder) {
                chip.rule = true;
            }
            chips
        };
        // Where each chip lies, and the rule before it if it has one, on lines `inner_filters`
        // wide beside the modes and `inner` wide under them; and how many lines they take.
        let rule_w = s.pt(1.0).max(1.0);
        // `more_at`, the chip by its place, ends in a "more", which widens it.
        let more_w = ui::chip_more_width(s);
        let place = |chips: &[Chip],
                     widths: &[f32],
                     more_at: Option<usize>|
         -> (Vec<(FRect, Option<FRect>)>, usize) {
            let mut placed = Vec::with_capacity(chips.len());
            let (mut x, mut y, mut lines) = (margin, modes_y, 1);
            for (k, (chip, &w)) in chips.iter().zip(widths).enumerate() {
                let room = if lines == 1 { inner_filters } else { inner };
                let w = if more_at == Some(k) { w + more_w } else { w };
                // The rule is kept on the line of the chip after it.
                let before = if chip.rule { gap + rule_w } else { 0.0 };
                if x > margin && x + before + w.min(room) > margin + room {
                    x = margin;
                    y += t + gap;
                    lines += 1;
                }
                let room = if lines == 1 { inner_filters } else { inner };
                let rule = (chip.rule && x > margin).then(|| {
                    let rule = FRect::new(x, y + t * 0.2, rule_w, t * 0.6);
                    x += rule_w + gap;
                    rule
                });
                let w = w.min(room);
                placed.push((FRect::new(x, y, w, t), rule));
                x += w + gap;
            }
            (placed, lines)
        };
        let widths = |chips: &[Chip]| -> Vec<f32> {
            chips
                .iter()
                .map(|chip| ui::button_width(text, s, &chip.label, chip.glyph))
                .collect()
        };
        // The most lines `chips` take whichever folder is shown, its chip ending in a "more": so
        // choosing a folder never folds the folders, or the packages, into one chip.
        let most_lines = |chips: &[Chip], widths: &[f32]| -> usize {
            chips
                .iter()
                .enumerate()
                .filter(|(_, chip)| {
                    matches!(
                        chip.hit,
                        BrowserHit::Filter(SongFilter::Favorites(_)) | BrowserHit::FavoriteFolders
                    )
                })
                .map(|(k, _)| Some(k))
                .chain([None])
                .map(|more_at| place(chips, widths, more_at).1)
                .max()
                .unwrap_or(1)
        };
        let mut chosen = chips(false, false);
        let mut chosen_w = widths(&chosen);
        if most_lines(&chosen, &chosen_w) > CHIP_LINES && frame.packages.len() > 1 {
            chosen = chips(true, false);
            chosen_w = widths(&chosen);
        }
        if most_lines(&chosen, &chosen_w) > CHIP_LINES && frame.folders.len() > 1 {
            chosen = chips(frame.packages.len() > 1, true);
            chosen_w = widths(&chosen);
        }
        let more_at = chosen.iter().position(|chip| chip.more.is_some());
        let placed = place(&chosen, &chosen_w, more_at);
        let mut y = modes_y;
        for (chip, (rect, rule)) in chosen.into_iter().zip(placed.0) {
            if let Some(rule) = rule {
                chrome.push(
                    rule,
                    Kind::Fill {
                        color: theme::LINE,
                        radius: 0.0,
                    },
                    None,
                );
            }
            chrome.push(
                rect,
                Kind::Button {
                    label: chip.label,
                    glyph: chip.glyph,
                    style: if chip.more.is_some() {
                        Style::ChipMore
                    } else {
                        Style::Chip
                    },
                    on: false,
                },
                Some(chip.hit),
            );
            if let Some(folder) = chip.more {
                // Over the chip's right end, the room it kept, hit apart; the chip shown is lit,
                // so its picture is in the accent.
                let more_w = ui::chip_more_width(s);
                let side = ui::glyph_side(s).min(t * 0.6);
                let at = FRect::new(rect.x + rect.w - more_w, rect.y, more_w, t);
                chrome.push(
                    FRect::new(
                        at.x + (more_w - side) / 2.0 - s.pt(3.0),
                        at.y + (t - side) / 2.0,
                        side,
                        side,
                    ),
                    Kind::Picture {
                        glyph: Glyph::More,
                        color: theme::ACCENT,
                    },
                    None,
                );
                // Nothing drawn: where a click opens the list.
                chrome.push(
                    at,
                    Kind::Label {
                        text: String::new(),
                        size: Size::Small,
                        color: theme::ACCENT,
                        align: Align::Center,
                    },
                    Some(BrowserHit::FolderMenu(folder)),
                );
            }
            y = rect.y;
        }
        let mut list_y = y + t + s.pt(14.0);
        let small = text.small().line_height();
        if frame.table && !narrow {
            // The line naming the columns.
            list_y += small + s.pt(8.0);
        }

        // The version's room is kept on every line, not only the first it is drawn on, so the
        // hints wrap the same way whichever line they land on.
        let version_room = frame
            .version
            .map_or(0.0, |v| text.small().width(v) + s.gap() * 2.0);
        let footer_lines =
            ui::wrap_hints(text.small(), frame.footer, (inner - version_room).max(1.0));
        let footer_h = small * footer_lines.len().max(1) as f32;
        let footer = FRect::new(margin, height - s.pt(10.0) - footer_h, inner, footer_h);
        let list = FRect::new(
            margin,
            list_y,
            inner,
            (footer.y - s.pt(8.0) - list_y).max(1.0),
        );
        // Under the words of an empty list, which [`BrowserLayout::content`] wraps the same way.
        if let Some(said) = frame.samples_under {
            let label = words.msg("browser-samples");
            let under = list.y
                + s.pt(EMPTY_TOP_PT)
                + ui::wrap(text, said, list.w).len() as f32 * text.line_height()
                + s.pt(12.0);
            let w = ui::button_width(text, s, &label, Some(Glyph::Plus)).min(list.w);
            chrome.button(
                FRect::new(list.x, under, w, t),
                (&label, Some(Glyph::Plus)),
                Style::Chip,
                true,
                BrowserHit::Samples,
            );
        }
        let cell_gap = s.pt(if frame.table { 4.0 } else { 10.0 });
        let min_w = s.pt(340.0);
        let cols = if frame.table {
            1
        } else {
            (((inner + cell_gap) / (min_w + cell_gap)).floor() as usize).max(1)
        };
        let cell_w = (inner - cell_gap * (cols - 1) as f32) / cols as f32;
        let cell_h = if frame.table && narrow {
            // The title over the artist, the length and the parts.
            t.max(text.line_height() + small + s.pt(12.0))
        } else if frame.table {
            t.max(text.line_height() + s.pt(12.0))
        } else {
            s.pt(52.0).max(text.line_height() + small) + 2.0 * s.pt(10.0)
        };
        let rows = (((list.h + cell_gap) / (cell_h + cell_gap)).floor() as usize).max(1);
        let list_right = list.x + list.w;
        let track_w = s.pt(8.0);
        let track = FRect::new(
            list_right + (width - list_right - track_w) / 2.0,
            list.y,
            track_w,
            list.h,
        );
        let bar = FRect::new(list_right, list.y, (width - list_right).max(1.0), list.h);
        Self {
            chrome,
            search,
            list,
            cols,
            rows,
            cell: (cell_w, cell_h, cell_gap),
            scrolled: if frame.scrolled.is_finite() {
                frame.scrolled.clamp(0.0, 1.0)
            } else {
                0.0
            },
            footer,
            footer_lines,
            version: frame.version.map(str::to_owned),
            track,
            title_room,
            bar,
            table: frame.table,
            narrow,
            search_in_title,
            size: frame.size,
            scale: s,
        }
    }

    /// The frame's width and height, in pixels, that the list was laid out in.
    #[must_use]
    pub fn size(&self) -> (f32, f32) {
        self.size
    }

    /// The search field, in pixels: what an on-screen keyboard has to leave in view while it is
    /// typed in (`SDL_SetTextInputArea`).
    #[must_use]
    pub fn search(&self) -> FRect {
        self.search
    }

    /// The scale the list was laid out at.
    #[must_use]
    pub fn scale(&self) -> Scale {
        self.scale
    }

    /// How many songs are in view at once.
    #[must_use]
    pub fn in_view(&self) -> usize {
        self.cols * self.rows
    }

    /// How many songs show, wholly or in part: a line more than [`BrowserLayout::in_view`] while
    /// one is partly scrolled out.
    #[must_use]
    pub fn shown(&self) -> usize {
        self.in_view() + if self.scrolled > 0.0 { self.cols } else { 0 }
    }

    /// Where the songs show: the whole lines' room, and a little round it for the selected
    /// song's outline. A line partly scrolled out is cut here.
    fn songs_clip(&self) -> FRect {
        let (_, h, gap) = self.cell;
        let edge = self.scale.pt(2.0);
        FRect::new(
            self.list.x - edge,
            self.list.y - edge,
            self.list.w + 2.0 * edge,
            self.rows as f32 * (h + gap) - gap + 2.0 * edge,
        )
    }

    /// The height of a line of songs, with the gap under it, in pixels: what a finger drags to
    /// scroll by a line.
    #[must_use]
    pub fn row_height(&self) -> f32 {
        self.cell.1 + self.cell.2
    }

    /// How many lines `total` songs fill.
    fn lines(&self, total: usize) -> usize {
        total.div_ceil(self.cols.max(1))
    }

    /// The scroll bar's thumb with `total` songs, `first` the first in view and the layout's
    /// share of its line scrolled out; `None` when they all fit, and no bar is drawn.
    #[must_use]
    pub fn thumb(&self, total: usize, first: usize) -> Option<FRect> {
        let line = (first / self.cols.max(1)) as f32 + self.scrolled;
        self.thumb_at(total, line)
    }

    /// The thumb with `total` songs, the view `line` lines down.
    fn thumb_at(&self, total: usize, line: f32) -> Option<FRect> {
        let lines = self.lines(total);
        if lines <= self.rows {
            return None;
        }
        let track = self.track;
        let h = (track.h * self.rows as f32 / lines as f32)
            .max(self.scale.pt(32.0))
            .min(track.h);
        let last_first = (lines - self.rows) as f32;
        let y = track.y + (track.h - h) * (line / last_first).clamp(0.0, 1.0);
        Some(FRect::new(track.x, y, track.w, h))
    }

    /// How many lines down the view is to be, a share of one or several, with `total` songs,
    /// when the thumb is dragged so that the point `grab` pixels below its top is at `y`.
    #[must_use]
    pub fn scroll_line_at(&self, total: usize, y: f32, grab: f32) -> f32 {
        let Some(thumb) = self.thumb_at(total, 0.0) else {
            return 0.0;
        };
        let room = (self.track.h - thumb.h).max(1.0);
        let along = ((y - grab - self.track.y) / room).clamp(0.0, 1.0);
        let last_first = self.lines(total) - self.rows;
        along * last_first as f32
    }

    /// Where song `i` of those in view lies: the first line moved up by the share of it scrolled
    /// out.
    fn cell_rect(&self, i: usize) -> FRect {
        let (w, h, gap) = self.cell;
        let (col, row) = (i % self.cols, i / self.cols);
        FRect::new(
            self.list.x + col as f32 * (w + gap),
            self.list.y + (row as f32 - self.scrolled) * (h + gap),
            w,
            h,
        )
    }

    /// The star's place on a song's row.
    fn star_rect(&self, cell: FRect) -> FRect {
        let side = self.scale.target();
        FRect::new(
            cell.x + cell.w - side - self.scale.pt(6.0),
            cell.y + (cell.h - side) / 2.0,
            side,
            side,
        )
    }

    /// A table line's columns in `cell`: the title, the artist, how well it suits playing along,
    /// how well its words suit singing along, how good a chord sheet of it is, the length and the
    /// parts.
    ///
    /// A line too narrow for them all, as a phone's in portrait, leaves out the scores and then
    /// the artist (a column left out is zero wide), so the title keeps room to be read.
    fn columns(&self, cell: FRect) -> [FRect; 7] {
        let s = self.scale;
        let star = self.star_rect(cell);
        let gap = s.pt(16.0);
        let parts_w = s.pt(80.0);
        let length_w = s.pt(56.0);
        let parts_x = star.x - s.pt(8.0) - parts_w;
        let length_x = parts_x - gap - length_w;
        let left = cell.x + s.pt(14.0);
        let room = |right: f32| (right - gap - left - gap).max(2.0);
        let enough = s.pt(240.0);
        let mut score_w = s.pt(40.0);
        // The column's name is longer than the other scores'.
        let mut chords_w = s.pt(56.0);
        let mut chords_x = length_x - gap - chords_w;
        let mut sing_x = chords_x - gap - score_w;
        let mut play_x = sing_x - gap - score_w;
        if room(play_x) < enough {
            (score_w, chords_w) = (0.0, 0.0);
            chords_x = length_x;
            sing_x = length_x;
            play_x = length_x;
        }
        let words_w = room(play_x);
        let title_w = if words_w < enough {
            words_w + gap
        } else {
            words_w * 0.55
        };
        let artist_x = left + title_w + gap;
        [
            FRect::new(left, cell.y, title_w, cell.h),
            FRect::new(artist_x, cell.y, (words_w - title_w).max(0.0), cell.h),
            FRect::new(play_x, cell.y, score_w, cell.h),
            FRect::new(sing_x, cell.y, score_w, cell.h),
            FRect::new(chords_x, cell.y, chords_w, cell.h),
            FRect::new(length_x, cell.y, length_w, cell.h),
            FRect::new(parts_x, cell.y, parts_w, cell.h),
        ]
    }

    /// The cross's place at the right of the search field.
    fn clear_rect(&self) -> FRect {
        let side = self.scale.target();
        FRect::new(
            self.search.x + self.search.w - side,
            self.search.y + (self.search.h - side) / 2.0,
            side,
            side,
        )
    }

    /// What a click at `(x, y)` hits, with `count` songs in view.
    #[must_use]
    pub fn hit(&self, count: usize, x: f32, y: f32) -> Option<BrowserHit> {
        if ui::inside(self.clear_rect(), x, y) {
            return Some(BrowserHit::ClearSearch);
        }
        if let Some(hit) = self.chrome.hit(x, y) {
            return Some(hit);
        }
        if ui::inside(self.bar, x, y) {
            return Some(BrowserHit::Scrollbar);
        }
        if !ui::inside(self.songs_clip(), x, y) {
            return None;
        }
        (0..count.min(self.shown())).find_map(|i| {
            let cell = self.cell_rect(i);
            if ui::inside(self.star_rect(cell), x, y) {
                Some(BrowserHit::Star(i))
            } else {
                ui::inside(cell, x, y).then_some(BrowserHit::Song(i))
            }
        })
    }

    /// The search's text, the footer and the rest laid out for `view`, and the songs, which are
    /// drawn cut to [`BrowserLayout::songs_clip`].
    fn content(
        &self,
        text: &Text,
        view: &BrowserView,
        locale: sm_locale::Locale,
    ) -> (Layer<BrowserHit>, Layer<BrowserHit>) {
        let s = self.scale;
        let words = crate::words::messages(locale);
        let mut layer = Layer::new(s, crate::ui::THEME);
        let small = text.small();

        // The search's words, the hint while it is empty, the caret while typing goes to it.
        let left = self.search.x + s.pt(12.0) + ui::glyph_side(s) + s.pt(10.0);
        let clear = self.clear_rect();
        let room = (clear.x - left).max(1.0);
        let line = text.line_height();
        let text_y = self.search.y + (self.search.h - line) / 2.0;
        if view.query.is_empty() {
            layer.label(
                FRect::new(left, text_y, room, line),
                &words.msg("browser-search-hint"),
                Size::Large,
                theme::DIM,
                Align::Left,
            );
        } else {
            layer.label(
                FRect::new(left, text_y, room, line),
                view.query,
                Size::Large,
                theme::INK,
                Align::Left,
            );
            layer.button(
                clear,
                ("", Some(Glyph::Close)),
                Style::Plain,
                false,
                BrowserHit::ClearSearch,
            );
        }
        if view.typing {
            let caret_x = (left + text.width(view.query) + s.pt(1.0)).min(left + room);
            layer.fill(
                FRect::new(caret_x, text_y, s.pt(2.0), line),
                theme::ACCENT,
                0.0,
            );
        }

        // The songs go on a layer of their own, cut to where whole lines show.
        let mut songs = Layer::new(s, crate::ui::THEME);
        if self.table {
            self.table_lines((&mut layer, &mut songs), text, view, locale);
        }
        // The songs.
        let (_, h, _) = self.cell;
        let cover = s.pt(52.0).min(h - 2.0 * s.pt(10.0));
        let grid_rows = if self.table { 0 } else { self.shown() };
        for (i, row) in view.rows.iter().enumerate().take(grid_rows) {
            let cell = self.cell_rect(i);
            let selected = view.selected == Some(i);
            let radius = s.pt(12.0);
            songs.fill(
                cell,
                if selected {
                    theme::CHOSEN
                } else {
                    theme::PANEL
                },
                radius,
            );
            if selected {
                songs.push(
                    cell,
                    Kind::Outline {
                        color: theme::ACCENT,
                        radius,
                    },
                    None,
                );
            }
            let inset = s.pt(10.0);
            let art = FRect::new(cell.x + inset, cell.y + (h - cover) / 2.0, cover, cover);
            let color = cover_color(&row.title);
            songs.fill(art, color, s.pt(9.0));
            songs.label(
                art,
                &initial(&row.title),
                Size::Large,
                crate::color::text_on(color),
                Align::Center,
            );
            let star = self.star_rect(cell);
            let (glyph, star_color) = if row.favorite {
                (Glyph::StarFilled, theme::ACCENT)
            } else {
                (Glyph::Star, theme::DIM)
            };
            songs.push(
                star,
                Kind::Button {
                    label: String::new(),
                    glyph: Some(glyph),
                    style: Style::Plain,
                    on: false,
                },
                Some(BrowserHit::Star(i)),
            );
            if row.favorite {
                let side = ui::glyph_side(s);
                songs.push(
                    FRect::new(
                        star.x + (star.w - side) / 2.0,
                        star.y + (star.h - side) / 2.0,
                        side,
                        side,
                    ),
                    Kind::Picture {
                        glyph,
                        color: star_color,
                    },
                    None,
                );
            }
            // The scores, the length and the parts, right of the words and left of the star.
            let length = (row.duration_ms > 0).then(|| clock(u64::from(row.duration_ms) * 1000));
            let parts = words.msg_with("browser-parts", &[("count", row.parts.into())]);
            let chords = (row.chords)
                .map(|c| words.msg_with("browser-score-chords", &[("chords", c.into())]));
            let mut details = Vec::with_capacity(3);
            details.extend(scores(words, row));
            details.extend(chords.map(Cow::into_owned));
            details.push(match length {
                Some(length) => format!("{length} · {parts}"),
                None => parts.into_owned(),
            });
            let detail_w = details
                .iter()
                .fold(0.0_f32, |widest, line| widest.max(small.width(line)));
            let detail_x = star.x - s.pt(4.0) - detail_w;
            let lines_h = details.len() as f32 * small.line_height();
            let detail_y = cell.y + (h - lines_h) / 2.0;
            for (n, line) in details.iter().enumerate() {
                songs.label(
                    FRect::new(
                        detail_x,
                        detail_y + n as f32 * small.line_height(),
                        detail_w,
                        small.line_height(),
                    ),
                    line,
                    Size::Small,
                    theme::DIM,
                    Align::Right,
                );
            }
            let words_x = art.x + art.w + s.pt(12.0);
            let words_w = (detail_x - s.pt(10.0) - words_x).max(1.0);
            let second = match (&row.problem, selected) {
                (Some(problem), true) => Some((
                    words
                        .msg_with(
                            "browser-unplayable-why",
                            &[("problem", problem.as_str().into())],
                        )
                        .into_owned(),
                    theme::PROBLEM,
                )),
                (Some(_), false) => {
                    Some((words.msg("browser-unplayable").into_owned(), theme::PROBLEM))
                }
                (None, _) => row.artist.clone().map(|a| (a, theme::DIM)),
            };
            let lines_h = line + second.as_ref().map_or(0.0, |_| small.line_height());
            let top = cell.y + (h - lines_h) / 2.0;
            let title_color = if row.problem.is_some() {
                theme::DIM
            } else {
                theme::INK
            };
            songs.label(
                FRect::new(words_x, top, words_w, line),
                &row.title,
                Size::Large,
                title_color,
                Align::Left,
            );
            if let Some((words, color)) = second {
                songs.label(
                    FRect::new(words_x, top + line, words_w, small.line_height()),
                    &words,
                    Size::Small,
                    color,
                    Align::Left,
                );
            }
        }
        if let Some(thumb) = self.thumb(view.total, view.first) {
            let radius = self.track.w / 2.0;
            layer.fill(self.track, theme::PANEL, radius);
            let lit = view.scrolling
                || view
                    .pointer
                    .is_some_and(|(x, y)| ui::inside(self.bar, x, y));
            layer.fill(thumb, if lit { theme::INK } else { theme::DIM }, radius);
        }
        // On as many lines as it takes: a phone is too narrow for it on one.
        if view.rows.is_empty() {
            for (i, words) in ui::wrap(text, view.empty, self.list.w).iter().enumerate() {
                layer.label(
                    FRect::new(
                        self.list.x,
                        self.list.y + s.pt(EMPTY_TOP_PT) + i as f32 * line,
                        self.list.w,
                        line,
                    ),
                    words,
                    Size::Large,
                    theme::DIM,
                    Align::Left,
                );
            }
        }

        // The messages, over the bottom of the list.
        if !view.messages.is_empty() {
            let step = small.line_height() + s.pt(4.0);
            let h = view.messages.len() as f32 * step + 2.0 * s.pt(8.0);
            let rect = FRect::new(self.list.x, self.footer.y - s.pt(8.0) - h, self.list.w, h);
            layer.fill(rect, theme::NOTICE, s.pt(10.0));
            layer.push(
                rect,
                Kind::Outline {
                    color: theme::NOTICE_LINE,
                    radius: s.pt(10.0),
                },
                None,
            );
            for (i, message) in view.messages.iter().enumerate() {
                layer.label(
                    FRect::new(
                        rect.x + s.pt(12.0),
                        rect.y + s.pt(8.0) + i as f32 * step,
                        rect.w - 2.0 * s.pt(12.0),
                        small.line_height(),
                    ),
                    message,
                    Size::Small,
                    theme::INK,
                    Align::Left,
                );
            }
        }
        // The battery at the right end of the footer's first line, and the version left of it.
        let step = small.line_height();
        let mut footer = FRect::new(self.footer.x, self.footer.y, self.footer.w, step);
        if let Some(battery) = view.battery {
            let right = footer.x + footer.w;
            battery::push(
                &mut layer,
                text,
                s,
                battery,
                (right, footer.y + footer.h / 2.0),
            );
            footer.w = (footer.w - battery::width(text, s, battery) - s.gap() * 2.0).max(0.0);
        }
        if let Some(version) = &self.version {
            let w = small.width(version);
            layer.label(
                FRect::new(footer.x + footer.w - w, footer.y, w, step),
                version,
                Size::Small,
                theme::DIM,
                Align::Right,
            );
            footer.w = (footer.w - w - s.gap() * 2.0).max(0.0);
        }
        for words in &self.footer_lines {
            layer.label(footer, words, Size::Small, theme::DIM, Align::Left);
            footer.y += step;
            footer.w = self.footer.w;
        }
        (layer, songs)
    }
}

impl BrowserLayout {
    /// The songs as a table: the line naming the columns on `layer`, then a line a song on
    /// `songs`; in a window as narrow as a phone in portrait, two lines a song and nothing naming
    /// the columns.
    fn table_lines(
        &self,
        (layer, songs): (&mut Layer<BrowserHit>, &mut Layer<BrowserHit>),
        text: &Text,
        view: &BrowserView,
        locale: sm_locale::Locale,
    ) {
        let s = self.scale;
        let words = crate::words::messages(locale);
        let small = text.small().line_height();
        let head_h = small + s.pt(8.0);
        let first = self.cell_rect(0);
        let head = FRect::new(first.x, self.list.y - head_h, first.w, small);
        let names = [
            "browser-column-title",
            "browser-column-artist",
            "browser-column-play",
            "browser-column-sing",
            "browser-column-chords",
            "browser-column-length",
            "browser-column-parts",
        ];
        let named = if self.narrow { 0 } else { names.len() };
        for (n, (column, key)) in self
            .columns(head)
            .into_iter()
            .zip(names)
            .take(named)
            .enumerate()
        {
            if column.w <= 0.0 {
                continue;
            }
            layer.label(
                column,
                &words.msg(key),
                Size::Small,
                theme::DIM,
                if n < 2 { Align::Left } else { Align::Right },
            );
        }
        for (i, row) in view.rows.iter().enumerate().take(self.shown()) {
            let cell = self.cell_rect(i);
            let selected = view.selected == Some(i);
            let radius = s.pt(8.0);
            songs.fill(
                cell,
                if selected {
                    theme::CHOSEN
                } else {
                    theme::PANEL
                },
                radius,
            );
            if selected {
                songs.push(
                    cell,
                    Kind::Outline {
                        color: theme::ACCENT,
                        radius,
                    },
                    None,
                );
            }
            let star = self.star_rect(cell);
            let (glyph, star_color) = if row.favorite {
                (Glyph::StarFilled, theme::ACCENT)
            } else {
                (Glyph::Star, theme::DIM)
            };
            songs.push(
                star,
                Kind::Button {
                    label: String::new(),
                    glyph: Some(glyph),
                    style: Style::Plain,
                    on: false,
                },
                Some(BrowserHit::Star(i)),
            );
            if row.favorite {
                let side = ui::glyph_side(s);
                songs.push(
                    FRect::new(
                        star.x + (star.w - side) / 2.0,
                        star.y + (star.h - side) / 2.0,
                        side,
                        side,
                    ),
                    Kind::Picture {
                        glyph,
                        color: star_color,
                    },
                    None,
                );
            }
            let title_color = if row.problem.is_some() {
                theme::DIM
            } else {
                theme::INK
            };
            let (second, color) = match (&row.problem, selected) {
                (Some(problem), true) => (
                    words
                        .msg_with(
                            "browser-unplayable-why",
                            &[("problem", problem.as_str().into())],
                        )
                        .into_owned(),
                    theme::PROBLEM,
                ),
                (Some(_), false) => (words.msg("browser-unplayable").into_owned(), theme::PROBLEM),
                (None, _) => (row.artist.clone().unwrap_or_default(), theme::DIM),
            };
            let length_text =
                (row.duration_ms > 0).then(|| clock(u64::from(row.duration_ms) * 1000));
            let parts_text = words.msg_with("browser-parts", &[("count", row.parts.into())]);
            if self.narrow {
                // The title over the artist, or why it does not play, with the length and the
                // parts at its right: the title has the line's width.
                let left = cell.x + s.pt(14.0);
                let right = star.x - s.pt(4.0);
                let line = text.line_height();
                let small = text.small();
                let top = cell.y + (cell.h - line - small.line_height()) / 2.0;
                let title = FRect::new(left, top, (right - left).max(1.0), line);
                let shown = ui::fit(text, &row.title, title.w);
                songs.label(title, &shown, Size::Large, title_color, Align::Left);
                let below = top + line;
                let mut end = right;
                for detail in [Some(parts_text.as_ref()), length_text.as_deref()]
                    .into_iter()
                    .flatten()
                {
                    let w = small.width(detail);
                    end -= w;
                    songs.label(
                        FRect::new(end, below, w, small.line_height()),
                        detail,
                        Size::Small,
                        theme::DIM,
                        Align::Right,
                    );
                    end -= s.pt(12.0);
                }
                let room = end - left;
                if room > s.pt(24.0) {
                    let second = ui::fit(small, &second, room);
                    songs.label(
                        FRect::new(left, below, room, small.line_height()),
                        &second,
                        Size::Small,
                        color,
                        Align::Left,
                    );
                }
                continue;
            }
            let [title, artist, play, sing, chords, length, parts] = self.columns(cell);
            let shown = ui::fit(text, &row.title, title.w);
            songs.label(title, &shown, Size::Large, title_color, Align::Left);
            if artist.w > 0.0 {
                let second = ui::fit(text.small(), &second, artist.w);
                songs.label(artist, &second, Size::Small, color, Align::Left);
            }
            for (column, score) in [(play, row.play), (sing, row.sing), (chords, row.chords)] {
                if let Some(score) = score.filter(|_| column.w > 0.0) {
                    songs.label(
                        column,
                        &score.to_string(),
                        Size::Small,
                        theme::DIM,
                        Align::Right,
                    );
                }
            }
            if let Some(length_text) = &length_text {
                songs.label(length, length_text, Size::Small, theme::DIM, Align::Right);
            }
            songs.label(parts, &parts_text, Size::Small, theme::DIM, Align::Right);
        }
    }
}

/// The scores line of a song, as the grid shows it: how well it suits playing along, and its words
/// singing along. Empty while neither is known, so the line is left out rather than drawn blank.
fn scores(words: &sm_locale::Catalog, row: &BrowserRow) -> Option<String> {
    match (row.play, row.sing) {
        (Some(play), Some(sing)) => Some(
            words
                .msg_with(
                    "browser-score-both",
                    &[("play", play.into()), ("sing", sing.into())],
                )
                .into_owned(),
        ),
        (Some(play), None) => Some(
            words
                .msg_with("browser-score-play", &[("play", play.into())])
                .into_owned(),
        ),
        (None, Some(sing)) => Some(
            words
                .msg_with("browser-score-sing", &[("sing", sing.into())])
                .into_owned(),
        ),
        (None, None) => None,
    }
}

/// The first letter or digit of `title`, for its cover.
fn initial(title: &str) -> String {
    title
        .chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_default()
}

/// A cover's color, always the same for the same title.
fn cover_color(title: &str) -> Rgb {
    let hash = title.bytes().fold(2_166_136_261_u32, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(16_777_619)
    });
    crate::color::COVER_COLORS[hash as usize % crate::color::COVER_COLORS.len()]
}

/// Draws the song list into `canvas`, which is cleared first.
pub fn draw_browser(
    canvas: &mut WindowCanvas,
    text: &Text,
    (layout, locale): (&BrowserLayout, sm_locale::Locale),
    view: &BrowserView,
) -> Result<(), sdl3::Error> {
    let (r, g, b) = theme::STAGE;
    canvas.set_draw_color(sdl3::pixels::Color::RGB(r, g, b));
    canvas.clear();
    let s = layout.scale;
    let mut chrome = layout.chrome.clone();
    for widget in &mut chrome.widgets {
        match (&mut widget.kind, widget.hit) {
            (Kind::Button { on, .. }, Some(BrowserHit::Filter(filter))) => {
                *on = filter == view.filter;
            }
            (Kind::Button { on, .. }, Some(BrowserHit::Language)) => *on = view.language,
            (Kind::Button { on, .. }, Some(BrowserHit::Packages)) => {
                *on = matches!(view.filter, SongFilter::Package(_));
            }
            (Kind::Button { on, .. }, Some(BrowserHit::FavoriteFolders)) => {
                *on = matches!(view.filter, SongFilter::Favorites(_));
            }
            _ => {}
        }
    }
    // The product's name, which is not translated, and the subtitle, unless the search field has
    // their place.
    if !layout.search_in_title {
        let title_h = SongFrame::title_h(s);
        let large = text.line_height();
        let small = text.small().line_height();
        let top = (title_h - large - small) / 2.0;
        let name_w = (layout.title_room - s.pt(24.0)).max(1.0);
        chrome.label(
            FRect::new(s.pt(16.0), top, name_w, large),
            view.product,
            Size::Large,
            theme::INK,
            Align::Left,
        );
        chrome.label(
            FRect::new(s.pt(16.0), top + large, name_w, small),
            view.subtitle,
            Size::Small,
            theme::DIM,
            Align::Left,
        );
    }
    chrome.draw(canvas, text, view.pointer)?;
    // The songs are cut to where whole lines show: a line partly scrolled out is cut at the top
    // and the next one at the bottom.
    let (content, songs) = layout.content(text, view, locale);
    let previous = canvas.clip_rect();
    let clip = layout.songs_clip();
    canvas.set_clip_rect(sdl3::rect::Rect::new(
        clip.x.floor() as i32,
        clip.y.floor() as i32,
        clip.w.ceil().max(1.0) as u32,
        clip.h.ceil().max(1.0) as u32,
    ));
    let pointer = view.pointer.filter(|&(x, y)| ui::inside(clip, x, y));
    let drawn = songs.draw(canvas, text, pointer);
    canvas.set_clip_rect(previous);
    drawn?;
    content.draw(canvas, text, view.pointer)?;
    if let Some(list) = view.choices {
        let area = FRect::new(0.0, 0.0, layout.size.0, layout.size.1);
        ChoiceLayout::new(text, area, list, s).draw(canvas, text, list)?;
    }
    Ok(())
}

/// What a click at `(x, y)` hits of `list`, drawn over the browser in a frame `size` (width,
/// height) at `scale` whose text is drawn with `text`.
pub fn browser_choice_hit(
    text: &Text,
    (size, scale): ((f32, f32), crate::ui::Scale),
    list: &ChoiceList,
    x: f32,
    y: f32,
) -> ChoiceHit {
    let area = FRect::new(0.0, 0.0, size.0, size.1);
    ChoiceLayout::new(text, area, list, scale).hit(list, x, y)
}

/// Draws `list` as the browser does, over a frame `size` (width, height) at `scale`: what a
/// screen that is not the browser opens over itself, finding clicks with [`browser_choice_hit`].
pub fn draw_choice_list(
    canvas: &mut WindowCanvas,
    text: &Text,
    (size, scale): ((f32, f32), crate::ui::Scale),
    list: &ChoiceList,
) -> Result<(), sdl3::Error> {
    let area = FRect::new(0.0, 0.0, size.0, size.1);
    ChoiceLayout::new(text, area, list, scale).draw(canvas, text, list)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FOLDERS: [String; 1] = [String::new()];

    fn layout(size: (f32, f32), touch: bool, packages: &[String]) -> BrowserLayout {
        let text = Text::debug();
        let frame = BrowserFrame {
            size,
            scale: if touch {
                Scale::touch(1.0)
            } else {
                Scale::mouse(1.0)
            },
            folders: &FOLDERS,
            packages,
            filter: SongFilter::All,
            language: Some("Language: any"),
            locale: sm_locale::Locale::English,
            table: false,
            open_file: true,
            open_folder: true,
            install: true,
            page: false,
            remote: false,
            leave: false,
            folder: None,
            scrolled: 0.0,
            footer: "",
            version: None,
            samples_under: None,
        };
        BrowserLayout::new(&text, &frame, false)
    }

    /// The song list `size` pixels big, its footer saying `footer`.
    fn with_footer(size: (f32, f32), footer: &str) -> BrowserLayout {
        let text = Text::debug();
        let frame = BrowserFrame {
            size,
            scale: Scale::mouse(1.0),
            folders: &FOLDERS,
            packages: &[],
            filter: SongFilter::All,
            language: None,
            locale: sm_locale::Locale::English,
            table: false,
            open_file: true,
            open_folder: true,
            install: true,
            page: false,
            remote: false,
            leave: false,
            folder: None,
            scrolled: 0.0,
            footer,
            version: None,
            samples_under: None,
        };
        BrowserLayout::new(&text, &frame, false)
    }

    #[test]
    fn the_sample_songs_button_stands_under_the_words_of_an_empty_list() {
        let text = Text::debug();
        let said = "No songs yet. ".repeat(20);
        let frame = |samples_under| BrowserFrame {
            size: (390.0, 844.0),
            scale: Scale::touch(1.0),
            folders: &[],
            packages: &[],
            filter: SongFilter::All,
            language: None,
            locale: sm_locale::Locale::BrazilianPortuguese,
            table: false,
            open_file: false,
            open_folder: false,
            install: true,
            page: false,
            remote: false,
            leave: false,
            folder: None,
            scrolled: 0.0,
            footer: "",
            version: None,
            samples_under,
        };
        let button = |list: &BrowserLayout| {
            (list.chrome.widgets.iter())
                .find(|w| w.hit == Some(BrowserHit::Samples))
                .map(|w| w.rect)
        };
        let with = BrowserLayout::new(&text, &frame(Some(&said)), false);
        let rect = button(&with).expect("the button");
        let lines = ui::wrap(&text, &said, with.list.w).len();
        assert!(lines > 1, "the words wrap in this test");
        assert!(rect.y >= with.list.y + lines as f32 * text.line_height());
        assert!(rect.x >= with.list.x && rect.x + rect.w <= with.list.x + with.list.w);
        assert!(rect.y + rect.h <= with.footer.y, "above the footer");
        assert!(rect.h >= Scale::touch(1.0).target(), "a finger finds it");
        let without = BrowserLayout::new(&text, &frame(None), false);
        assert!(button(&without).is_none());
    }

    #[test]
    fn a_table_is_one_column_of_lines_under_the_columns_names() {
        let text = Text::debug();
        let frame = BrowserFrame {
            size: (1280.0, 800.0),
            scale: Scale::mouse(1.0),
            folders: &[],
            packages: &[],
            filter: SongFilter::All,
            language: None,
            locale: sm_locale::Locale::English,
            table: true,
            open_file: false,
            open_folder: false,
            install: false,
            page: false,
            remote: false,
            leave: false,
            folder: None,
            scrolled: 0.0,
            footer: "",
            version: None,
            samples_under: None,
        };
        let table = BrowserLayout::new(&text, &frame, false);
        assert!(
            !table.chrome.widgets.iter().any(|w| matches!(
                w.hit,
                Some(BrowserHit::OpenFile | BrowserHit::Folders | BrowserHit::Install)
            )),
            "no way to open a file or a folder, or to install, where none is offered"
        );
        let grid = layout((1280.0, 800.0), false, &[]);
        assert_eq!(table.cols, 1);
        assert!(table.rows > grid.rows, "shorter lines, more of them");
        let [title, artist, play, sing, chords, length, parts] = table.columns(table.cell_rect(0));
        assert!(title.x < artist.x && artist.x < play.x);
        assert!(play.x < sing.x && sing.x < chords.x && chords.x < length.x);
        assert!(length.x < parts.x);
        let star = table.star_rect(table.cell_rect(0));
        assert!(parts.x + parts.w <= star.x);
        let modes: Vec<BrowserHit> = table
            .chrome
            .widgets
            .iter()
            .filter_map(|w| w.hit.filter(|h| matches!(h, BrowserHit::Table(_))))
            .collect();
        assert_eq!(modes, [BrowserHit::Table(false), BrowserHit::Table(true)]);
    }

    #[test]
    fn what_an_empty_list_says_wraps_on_a_phone_rather_than_being_cut() {
        let text = Text::debug();
        // An iPhone in portrait, in points.
        let l = layout((393.0, 852.0), true, &[]);
        let empty =
            "No songs yet: copy .pmpkg packages into the PianoMachine folder in the Files app";
        let view = BrowserView {
            product: "PianoMachine",
            query: "",
            typing: false,
            filter: SongFilter::All,
            language: false,
            rows: &[],
            total: 0,
            first: 0,
            scrolling: false,
            selected: None,
            subtitle: "",
            empty,
            messages: &[],
            back: false,
            choices: None,
            pointer: None,
            battery: None,
        };
        let content = merged(l.content(&text, &view, sm_locale::Locale::English));
        let lines: Vec<(&str, FRect)> = content
            .widgets
            .iter()
            .filter_map(|w| match &w.kind {
                Kind::Label { text: words, .. } if w.rect.y > l.list.y => {
                    Some((words.as_str(), w.rect))
                }
                _ => None,
            })
            .filter(|(words, _)| !words.is_empty())
            .collect();
        assert!(lines.len() > 1, "{lines:?}");
        for (words, rect) in &lines {
            assert!(text.width(words) <= l.list.w, "{words:?} is cut");
            assert!(rect.x + rect.w <= l.list.x + l.list.w + 0.01);
        }
        let said: Vec<&str> = lines.iter().map(|(words, _)| *words).collect();
        assert_eq!(said.join(" "), empty, "every word shows");
        assert!(
            lines.windows(2).all(|p| p[0].1.y < p[1].1.y),
            "one under another"
        );
    }

    #[test]
    fn the_footers_keys_wrap_in_a_narrow_window_rather_than_being_cut() {
        let text = Text::debug();
        let footer = "18 of 18 songs    Type to search  Arrows choose  Enter play              Ctrl+O open a file  Ctrl+Shift+O a folder  Ctrl+I install packages  Ctrl+D star              Esc quit  Ctrl+L language";
        let hints = |s: &str| -> Vec<String> {
            s.split("  ")
                .map(str::trim)
                .filter(|h| !h.is_empty())
                .map(str::to_owned)
                .collect()
        };
        // A window 600 points wide, as the person's was.
        let narrow = with_footer((600.0, 800.0), footer);
        let lines = &narrow.footer_lines;
        assert!(lines.len() > 1, "{lines:?}");
        for line in lines {
            assert!(
                text.small().width(line) <= narrow.footer.w,
                "{line:?} is cut"
            );
        }
        assert_eq!(
            hints(&lines.join("  ")),
            hints(footer),
            "every hint shows, whole"
        );
        assert!(
            narrow.list.y + narrow.list.h <= narrow.footer.y,
            "the songs end above the footer"
        );
        let content = merged(narrow.content(&text, &view_of(&[]), sm_locale::Locale::English));
        let drawn: Vec<FRect> = content
            .widgets
            .iter()
            .filter(|w| matches!(&w.kind, Kind::Label { text, .. } if lines.contains(text)))
            .map(|w| w.rect)
            .collect();
        assert_eq!(drawn.len(), lines.len(), "a label a line");
        assert!(
            drawn.windows(2).all(|p| p[0].y < p[1].y),
            "one under another"
        );
        assert!(
            drawn.iter().all(|r| r.y + r.h <= 800.0),
            "inside the window"
        );
        // Wide enough for it all, it is the one line it was, and the songs end where they did.
        let wide = with_footer((2000.0, 800.0), footer);
        let short = with_footer((2000.0, 800.0), "18 of 18 songs");
        assert_eq!(wide.footer_lines, [footer]);
        assert!((wide.list.h - short.list.h).abs() < 0.01);
        assert!(narrow.footer.h > wide.footer.h);
    }

    #[test]
    fn the_version_ends_the_footers_first_line_and_the_keys_keep_clear_of_it() {
        let text = Text::debug();
        let footer = "18 of 18 songs    Type to search  Arrows choose  Enter play              Ctrl+O open a file  Ctrl+Shift+O a folder  Ctrl+I install packages  Ctrl+D star              Esc quit  Ctrl+L language";
        for width in [600.0, 2000.0] {
            let frame = BrowserFrame {
                size: (width, 800.0),
                scale: Scale::mouse(1.0),
                folders: &FOLDERS,
                packages: &[],
                filter: SongFilter::All,
                language: None,
                locale: sm_locale::Locale::English,
                table: false,
                open_file: true,
                open_folder: true,
                install: true,
                page: false,
                remote: false,
                leave: false,
                folder: None,
                scrolled: 0.0,
                footer,
                version: Some("v1.20.0"),
                samples_under: None,
            };
            let l = BrowserLayout::new(&text, &frame, false);
            let content = merged(l.content(&text, &view_of(&[]), sm_locale::Locale::English));
            let label = |words: &str| {
                content
                    .widgets
                    .iter()
                    .find(|w| matches!(&w.kind, Kind::Label { text, .. } if text == words))
                    .map(|w| w.rect)
            };
            let version = label("v1.20.0").expect("the version is drawn");
            assert!((version.y - l.footer.y).abs() < 0.01, "on the first line");
            assert!(
                (version.x + version.w - (l.footer.x + l.footer.w)).abs() < 0.01,
                "at its right end"
            );
            for line in &l.footer_lines {
                let rect = label(line).expect("each line is drawn");
                assert!(
                    rect.x + text.small().width(line) < version.x,
                    "{line:?} ends left of the version"
                );
            }
        }
        // None draws nothing, as the screenshots ask.
        let none = with_footer((2000.0, 800.0), footer);
        let content = merged(none.content(&text, &view_of(&[]), sm_locale::Locale::English));
        assert!(
            !content
                .widgets
                .iter()
                .any(|w| matches!(&w.kind, Kind::Label { text, .. } if text.starts_with('v')))
        );
    }

    /// A song list's view with `rows`, and nothing else.
    fn view_of(rows: &[BrowserRow]) -> BrowserView<'_> {
        BrowserView {
            product: "PianoMachine",
            query: "",
            typing: false,
            filter: SongFilter::All,
            language: false,
            rows,
            total: rows.len(),
            first: 0,
            scrolling: false,
            selected: None,
            subtitle: "",
            empty: "",
            messages: &[],
            back: false,
            choices: None,
            pointer: None,
            battery: None,
        }
    }

    #[test]
    fn the_title_row_offers_to_open_a_file() {
        let l = layout((1280.0, 800.0), false, &[]);
        let open = l
            .chrome
            .widgets
            .iter()
            .find(|w| w.hit == Some(BrowserHit::OpenFile))
            .expect("an Open a file button");
        let r = open.rect;
        assert!(r.y + r.h <= SongFrame::title_h(l.scale), "{r:?}");
        assert_eq!(
            l.hit(0, r.x + r.w / 2.0, r.y + r.h / 2.0),
            Some(BrowserHit::OpenFile)
        );
    }

    #[test]
    fn the_title_row_offers_to_install_packages_left_of_the_rest() {
        let l = layout((1280.0, 800.0), false, &[]);
        let rect = |hit| {
            l.chrome
                .widgets
                .iter()
                .find(|w| w.hit == Some(hit))
                .map(|w| w.rect)
                .expect("a button")
        };
        let install = rect(BrowserHit::Install);
        let folders = rect(BrowserHit::Folders);
        assert!(
            install.x + install.w <= folders.x,
            "{install:?} {folders:?}"
        );
        assert!(install.y + install.h <= SongFrame::title_h(l.scale));
        assert_eq!(
            l.hit(0, install.x + install.w / 2.0, install.y + install.h / 2.0),
            Some(BrowserHit::Install)
        );
    }

    #[test]
    fn the_songs_lie_in_as_many_columns_as_fit() {
        let wide = layout((1280.0, 800.0), false, &[]);
        assert_eq!(wide.cols, 3, "{wide:?}");
        assert!(wide.rows >= 5, "{wide:?}");
        let narrow = layout((500.0, 800.0), false, &[]);
        assert_eq!(narrow.cols, 1);
        assert!(narrow.row_height() > 0.0);
    }

    #[test]
    fn a_click_finds_the_song_its_star_and_the_filters() {
        let packages = vec!["PMTest1".to_owned()];
        let l = layout((1280.0, 800.0), false, &packages);
        let cell = l.cell_rect(5);
        assert_eq!(
            l.hit(10, cell.x + 4.0, cell.y + 4.0),
            Some(BrowserHit::Song(5))
        );
        let star = l.star_rect(cell);
        assert_eq!(
            l.hit(10, star.x + 2.0, star.y + 2.0),
            Some(BrowserHit::Star(5))
        );
        assert_eq!(l.hit(3, cell.x + 4.0, cell.y + 4.0), None, "no song there");
        assert_eq!(
            l.hit(0, l.search.x + 5.0, l.search.y + 5.0),
            Some(BrowserHit::Search)
        );
        let clear = l.clear_rect();
        assert_eq!(
            l.hit(0, clear.x + clear.w / 2.0, clear.y + clear.h / 2.0),
            Some(BrowserHit::ClearSearch)
        );
        let filters: Vec<SongFilter> = l
            .chrome
            .widgets
            .iter()
            .filter_map(|w| match w.hit {
                Some(BrowserHit::Filter(f)) => Some(f),
                _ => None,
            })
            .collect();
        assert_eq!(
            filters,
            [
                SongFilter::All,
                SongFilter::Recent,
                SongFilter::Package(0),
                SongFilter::Favorites(0)
            ]
        );
        let chips: Vec<BrowserHit> = l
            .chrome
            .widgets
            .iter()
            .filter_map(|w| w.hit.filter(|h| !matches!(h, BrowserHit::Table(_))))
            .skip_while(|h| *h != BrowserHit::Filter(SongFilter::Package(0)))
            .collect();
        assert_eq!(
            chips,
            [
                BrowserHit::Filter(SongFilter::Package(0)),
                BrowserHit::Language,
                BrowserHit::Filter(SongFilter::Favorites(0)),
            ],
            "the language after the packages, the folders last"
        );
    }

    #[test]
    fn the_scroll_bar_shows_where_the_view_is_and_drags_to_any_line() {
        let l = layout((1280.0, 800.0), false, &[]);
        let in_view = l.in_view();
        assert_eq!(l.thumb(in_view, 0), None, "no bar when every song fits");
        let total = l.cols * 100;
        let top = l.thumb(total, 0).expect("a bar");
        assert!((top.y - l.track.y).abs() < 0.5);
        assert!(top.h < l.track.h && top.x > l.list.x + l.list.w);
        let last = (100 - l.rows) * l.cols;
        let bottom = l.thumb(total, last).expect("a bar");
        assert!((bottom.y + bottom.h - (l.track.y + l.track.h)).abs() < 0.5);
        assert_eq!(l.scroll_line_at(total, l.track.y, 0.0), 0.0);
        assert_eq!(
            l.scroll_line_at(total, l.track.y + l.track.h, 0.0),
            (100 - l.rows) as f32
        );
        assert_eq!(l.scroll_line_at(total, -50.0, 0.0), 0.0, "kept in the list");
        let middle = l.track.y + (l.track.h - top.h) / 2.0;
        let line = l.scroll_line_at(total, middle + 5.0, 5.0);
        assert!((line - (100 - l.rows) as f32 / 2.0).abs() < 0.01, "{line}");
        let at = (l.bar.x + l.bar.w / 2.0, l.list.y + 10.0);
        assert_eq!(l.hit(0, at.0, at.1), Some(BrowserHit::Scrollbar));
    }

    #[test]
    fn a_line_partly_scrolled_out_moves_the_songs_up_and_is_cut() {
        let mut l = layout((1280.0, 800.0), false, &[]);
        let total = l.cols * 100;
        let still = l.cell_rect(0);
        let thumb = l.thumb(total, l.cols * 10).expect("a bar");
        assert_eq!(l.shown(), l.in_view(), "only whole lines at rest");
        l.scrolled = 0.5;
        let moved = l.cell_rect(0);
        assert!((still.y - moved.y - l.row_height() / 2.0).abs() < 0.01);
        assert_eq!(
            l.shown(),
            l.in_view() + l.cols,
            "a line more, cut at the bottom"
        );
        assert!(l.thumb(total, l.cols * 10).expect("a bar").y > thumb.y);
        let clip = l.songs_clip();
        let x = moved.x + 20.0;
        assert_eq!(
            l.hit(total, x, moved.y + moved.h - 4.0),
            Some(BrowserHit::Song(0)),
            "the half in view takes a press"
        );
        assert_eq!(
            l.hit(total, x, clip.y - 4.0),
            None,
            "the half cut takes none"
        );
        let below = l.cell_rect(l.in_view());
        assert!(below.y < clip.y + clip.h && below.y + below.h > clip.y + clip.h);
        assert_eq!(
            l.hit(total, x, below.y + 4.0),
            Some(BrowserHit::Song(l.in_view()))
        );
    }

    #[test]
    fn filters_that_do_not_fit_wrap_and_push_the_list_down() {
        let one = layout((700.0, 800.0), false, &[]);
        let few: Vec<String> = (0..2).map(|i| format!("Package number {i}")).collect();
        let wrapped = layout((700.0, 800.0), false, &few);
        assert!(wrapped.list.y > one.list.y);
        assert_eq!(chip_lines(&wrapped), 2);
        assert!(!has(&wrapped, BrowserHit::Packages), "two lines still fit");
    }

    /// The song list on a phone in portrait with `packages` and `folders`, `filter` chosen.
    fn phone(packages: &[String], folders: &[String], filter: SongFilter) -> BrowserLayout {
        touched((393.0, 852.0), packages, folders, filter)
    }

    /// The song list on a touch screen `size` pixels big with `packages` and `folders`, `filter`
    /// chosen.
    fn touched(
        size: (f32, f32),
        packages: &[String],
        folders: &[String],
        filter: SongFilter,
    ) -> BrowserLayout {
        let text = Text::debug();
        let frame = BrowserFrame {
            size,
            scale: Scale::touch(1.0),
            folders,
            packages,
            filter,
            language: Some("Language: any"),
            locale: sm_locale::Locale::English,
            table: true,
            open_file: false,
            open_folder: false,
            install: true,
            page: false,
            remote: false,
            leave: false,
            folder: None,
            scrolled: 0.0,
            footer: "",
            version: None,
            samples_under: None,
        };
        BrowserLayout::new(&text, &frame, false)
    }

    /// How many lines the filter chips take.
    fn chip_lines(l: &BrowserLayout) -> usize {
        let mut tops: Vec<i32> = l
            .chrome
            .widgets
            .iter()
            .filter(|w| {
                matches!(
                    w.hit,
                    Some(
                        BrowserHit::Filter(_)
                            | BrowserHit::Language
                            | BrowserHit::Packages
                            | BrowserHit::FavoriteFolders
                    )
                )
            })
            .map(|w| w.rect.y.round() as i32)
            .collect();
        tops.dedup();
        tops.len()
    }

    fn has(l: &BrowserLayout, hit: BrowserHit) -> bool {
        l.chrome.widgets.iter().any(|w| w.hit == Some(hit))
    }

    fn label_of(l: &BrowserLayout, hit: BrowserHit) -> String {
        l.chrome
            .widgets
            .iter()
            .find(|w| w.hit == Some(hit))
            .and_then(|w| match &w.kind {
                Kind::Button { label, .. } => Some(label.clone()),
                _ => None,
            })
            .expect("a chip")
    }

    #[test]
    fn many_packages_and_folders_on_a_phone_take_a_chip_each_that_opens_a_list() {
        // As the person's phone had them: five packages, the language, the favorites.
        let packages: Vec<String> = [
            "Demo: Classics",
            "elander brasil beta1",
            "elander intl beta1",
            "long",
            "Test: scripts",
        ]
        .map(str::to_owned)
        .to_vec();
        let folders: Vec<String> = ["Favorites", "To learn", "Bach", "Recital"]
            .map(str::to_owned)
            .to_vec();
        let all = phone(&packages, &folders[..1], SongFilter::All);
        assert!(has(&all, BrowserHit::Packages));
        assert!(
            !all.chrome
                .widgets
                .iter()
                .any(|w| matches!(w.hit, Some(BrowserHit::Filter(SongFilter::Package(_))))),
            "no chip a package"
        );
        assert!(
            has(&all, BrowserHit::Filter(SongFilter::Favorites(0))),
            "one folder is its own chip"
        );
        assert_eq!(label_of(&all, BrowserHit::Packages), "Packages");

        let crowded = phone(&packages, &folders, SongFilter::All);
        assert!(has(&crowded, BrowserHit::FavoriteFolders));
        assert!(chip_lines(&crowded) <= CHIP_LINES, "{crowded:?}");
        assert!(
            crowded.rows >= 8,
            "the songs keep the screen: {}",
            crowded.rows
        );
        assert_eq!(label_of(&crowded, BrowserHit::FavoriteFolders), "Favorites");

        // The chip names what is chosen through it.
        let chosen = phone(&packages, &folders, SongFilter::Package(1));
        assert_eq!(
            label_of(&chosen, BrowserHit::Packages),
            "elander brasil beta1"
        );
        let chosen = phone(&packages, &folders, SongFilter::Favorites(2));
        assert_eq!(label_of(&chosen, BrowserHit::FavoriteFolders), "Bach");
        let c = chosen
            .chrome
            .widgets
            .iter()
            .find(|w| w.hit == Some(BrowserHit::FavoriteFolders))
            .expect("a chip")
            .rect;
        assert_eq!(
            chosen.hit(0, c.x + c.w / 2.0, c.y + c.h / 2.0),
            Some(BrowserHit::FavoriteFolders)
        );

        // A wide window has room for them all, a chip each.
        let wide = layout((1600.0, 900.0), false, &packages);
        assert!(!has(&wide, BrowserHit::Packages));
        assert!(has(&wide, BrowserHit::Filter(SongFilter::Package(4))));
    }

    #[test]
    fn the_chip_of_the_folder_shown_ends_in_a_more_that_opens_its_list() {
        let rect = |l: &BrowserLayout, hit| {
            l.chrome
                .widgets
                .iter()
                .find(|w| w.hit == Some(hit))
                .expect("a chip")
                .rect
        };
        let folders: Vec<String> = ["Favorites", "Bach"].map(str::to_owned).to_vec();
        let tablet = |filter| touched((1024.0, 768.0), &[], &folders, filter);
        let all = tablet(SongFilter::All);
        assert!(
            !all.chrome
                .widgets
                .iter()
                .any(|w| matches!(w.hit, Some(BrowserHit::FolderMenu(_))))
        );
        let shown = tablet(SongFilter::Favorites(1));
        let chip = rect(&shown, BrowserHit::Filter(SongFilter::Favorites(1)));
        let more = rect(&shown, BrowserHit::FolderMenu(1));
        assert!(
            !has(&shown, BrowserHit::FolderMenu(0)),
            "only the folder shown"
        );
        assert!(
            chip.w > rect(&all, BrowserHit::Filter(SongFilter::Favorites(1))).w,
            "the chip grows for it"
        );
        assert!(
            (more.x + more.w - (chip.x + chip.w)).abs() < 0.5,
            "at its right end"
        );
        let middle_y = chip.y + chip.h / 2.0;
        assert_eq!(
            shown.hit(0, more.x + more.w / 2.0, middle_y),
            Some(BrowserHit::FolderMenu(1))
        );
        assert_eq!(
            shown.hit(0, chip.x + 4.0, middle_y),
            Some(BrowserHit::Filter(SongFilter::Favorites(1)))
        );

        // Folders that would not fit were one shown fold into one chip whichever is shown, so
        // choosing one moves no chip.
        let narrow = |filter| {
            let l = phone(&[], &folders, filter);
            (has(&l, BrowserHit::FavoriteFolders), chip_lines(&l))
        };
        assert_eq!(narrow(SongFilter::All), narrow(SongFilter::Favorites(1)));

        // The one chip a crowd of folders takes has it too, while it names a folder.
        let many: Vec<String> = (0..12).map(|i| format!("Folder number {i}")).collect();
        let crowded = phone(&[], &many, SongFilter::Favorites(7));
        assert!(has(&crowded, BrowserHit::FavoriteFolders));
        assert!(has(&crowded, BrowserHit::FolderMenu(7)));
    }

    #[test]
    fn rows_are_tall_enough_for_a_finger() {
        let l = layout((1180.0, 820.0), true, &[]);
        assert!(l.cell.1 >= Scale::TOUCH_TARGET);
        assert!(l.search.h >= Scale::TOUCH_TARGET);
    }

    /// The labels `l` draws for `rows`, as (rect, text).
    /// What the layout draws, the songs with the rest.
    fn merged((mut layer, songs): (Layer<BrowserHit>, Layer<BrowserHit>)) -> Layer<BrowserHit> {
        layer.widgets.extend(songs.widgets);
        layer
    }

    fn labels(l: &BrowserLayout, rows: &[BrowserRow]) -> Vec<(FRect, String)> {
        merged(l.content(&Text::debug(), &view_of(rows), sm_locale::Locale::English))
            .widgets
            .into_iter()
            .filter_map(|w| match w.kind {
                Kind::Label { text, .. } => Some((w.rect, text)),
                _ => None,
            })
            .collect()
    }

    fn a_song() -> BrowserRow {
        BrowserRow {
            title: "Amazing Grace".into(),
            artist: Some("John Newton".into()),
            duration_ms: 12_000,
            parts: 3,
            favorite: false,
            problem: None,
            play: Some(9),
            sing: Some(0),
            chords: Some(8),
        }
    }

    #[test]
    fn a_table_on_a_phone_in_portrait_takes_a_song_on_two_lines_with_the_title_over_the_rest() {
        let l = phone(&[], &[], SongFilter::All);
        let rows = [a_song()];
        let labels = labels(&l, &rows);
        assert!(
            !labels.iter().any(|(_, text)| text == "Title"),
            "no line names the columns: {labels:?}"
        );
        let cell = l.cell_rect(0);
        let star = l.star_rect(cell);
        let (title, _) = labels
            .iter()
            .find(|(_, text)| text == "Amazing Grace")
            .expect("the title, whole");
        assert!(
            title.x + title.w > star.x - l.scale.pt(10.0),
            "the title has the line"
        );
        for detail in ["John Newton", "0:12", "3 parts"] {
            let (rect, _) = labels
                .iter()
                .find(|(_, text)| text == detail)
                .unwrap_or_else(|| panic!("{detail} under the title: {labels:?}"));
            assert!(rect.y >= title.y + title.h - 0.01, "{detail} {rect:?}");
            assert!(
                rect.y + rect.h <= cell.y + cell.h + 0.01,
                "{detail} {rect:?}"
            );
        }
        assert!(l.cell.1 >= Scale::TOUCH_TARGET);
    }

    #[test]
    fn a_phone_in_landscape_has_the_search_in_the_title_row_and_room_for_more_songs() {
        let landscape = touched((852.0, 393.0), &[], &[], SongFilter::All);
        let title_h = SongFrame::title_h(landscape.scale);
        assert!(landscape.search_in_title);
        assert!(landscape.search.y + landscape.search.h <= title_h);
        assert!(landscape.search.h >= Scale::TOUCH_TARGET);
        let install = landscape
            .chrome
            .widgets
            .iter()
            .find(|w| w.hit == Some(BrowserHit::Install))
            .expect("Install")
            .rect;
        assert!(landscape.search.x + landscape.search.w <= install.x);
        assert!(landscape.rows >= 3, "{} lines of songs", landscape.rows);
        // A taller window keeps the search under the title row, and the table its columns' names.
        let tall = touched((852.0, 600.0), &[], &[], SongFilter::All);
        assert!(!tall.search_in_title);
        assert!(tall.search.y >= title_h);
        assert!(
            labels(&tall, &[a_song()])
                .iter()
                .any(|(_, text)| text == "Title")
        );
    }

    #[test]
    fn a_cover_takes_the_first_letter_or_digit() {
        assert_eq!(initial("(I Can't Get no) Satisfaction"), "I");
        assert_eq!(initial("1999"), "1");
        assert_eq!(initial("águas"), "Á");
        assert_eq!(cover_color("Wonderwall"), cover_color("Wonderwall"));
    }
}
