//! A television's remote: what its arrows, OK and BACK do on the song screen and the song list.
//!
//! [The decision](../../../docs/decisions/interface.md#on-a-television-the-remote-plays-the-song-and-reaches-practice-and-the-views):
//! in a song with nothing highlighted OK plays or pauses, Left and Right go back or forward five
//! seconds and Up shows the highlight on the bottom bar; the arrows move it over the bottom bar and
//! the title row's ‹ Songs, Practice and Views ([`reaches_frame`]), and through Practice, which
//! keeps it until it closes. OK on the seek bar takes it, and Left and Right then go back and
//! forward [`SEEK_BAR_STEP_US`] until OK, BACK, Up or Down lets it go. On the song list Up from
//! the first line reaches the search and the filters ([`reaches_songs`]). The television decides
//! it, whatever sent the key, so a keyboard paired with one does the same; `--tv` tries it on a
//! computer.
//!
//! What a key does is worked out here from where the highlight is ([`song_key`], [`songs_key`]);
//! the app does it, with the layout the highlight moves over (`pm_display::highlight`).

use pm_display::ui::Direction;
use pm_display::{BrowserHit, FrameHit, PanelId, SideHit};
use sdl3::keyboard::Keycode;

/// How far Left and Right go on the seek bar once OK has taken it: further than with nothing
/// highlighted, for crossing a song.
pub const SEEK_BAR_STEP_US: u64 = 15_000_000;

/// Where the highlight is on the song screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Highlight {
    /// On a button of the title row or the bottom bar that the remote reaches ([`reaches_frame`]),
    /// the seek bar among them.
    Frame(FrameHit),
    /// On the seek bar, taken with OK: Left and Right seek by [`SEEK_BAR_STEP_US`].
    Seeking,
    /// In the Practice panel, which keeps it until it closes, then gives it back to its tab.
    Practice(SideHit),
}

impl Highlight {
    /// Where the highlight starts when Up shows it: on Play, in the middle of the bottom bar's
    /// buttons.
    pub const SHOWN: Self = Self::Frame(FrameHit::PlayPause);

    /// Where it goes back to when Practice closes: Practice's tab.
    pub const PRACTICE_TAB: Self = Self::Frame(FrameHit::Panel(PanelId::Practice));
}

/// Whether the remote's highlight stops on `hit` of the song's frame: the bottom bar's buttons and
/// seek bar, and ‹ Songs, Practice, Views and the admin page's QR button on the title row. The
/// other tabs are set up from the page, and pass under it.
#[must_use]
pub fn reaches_frame(hit: FrameHit) -> bool {
    matches!(
        hit,
        FrameHit::Back
            | FrameHit::Panel(PanelId::Practice)
            | FrameHit::Views
            | FrameHit::Page
            | FrameHit::Restart
            | FrameHit::PlayPause
            | FrameHit::Seek
            | FrameHit::Loop
            | FrameHit::Speed
    )
}

/// Whether the remote's highlight stops on `hit` of the song list's title row, search and filters:
/// the search, the filters and the lists of them, ‹ back to the song, and the card for the page.
/// The favorites' folders, a song's star, the table and installing are the page's.
#[must_use]
pub fn reaches_songs(hit: BrowserHit) -> bool {
    matches!(
        hit,
        BrowserHit::Search
            | BrowserHit::Filter(_)
            | BrowserHit::Language
            | BrowserHit::Packages
            | BrowserHit::FavoriteFolders
            | BrowserHit::Back
            | BrowserHit::Page
    )
}

/// What a key does on a television's song screen, the highlight at `highlight`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SongAct {
    /// Play, or pause while playing.
    PlayPause,
    /// Go back (negative) or forward this many microseconds.
    SeekBy(i64),
    /// Show the highlight, at [`Highlight::SHOWN`].
    Show,
    /// Move the highlight one step.
    Move(Direction),
    /// Press what the highlight is on.
    Press,
    /// Let the seek bar go: the highlight stays on it.
    LetGo,
    /// Nothing: a key that does something else on a computer (Up and Down transpose, Enter works
    /// the parts cursor) and nothing here.
    Nothing,
}

/// What `key` does on a television's song screen, the highlight at `highlight`; `None` for a key
/// the remote has no part in (BACK, which goes up a level, and a paired keyboard's letters), which
/// does what it does on a computer.
#[must_use]
pub fn song_key(highlight: Option<Highlight>, key: Keycode) -> Option<SongAct> {
    let step = |back: bool, by: u64| {
        let by = i64::try_from(by).unwrap_or(i64::MAX);
        SongAct::SeekBy(if back { -by } else { by })
    };
    let ok = matches!(key, Keycode::Return | Keycode::KpEnter | Keycode::Select);
    Some(match (highlight, key) {
        (_, Keycode::MediaPlayPause) => SongAct::PlayPause,
        (None, _) if ok => SongAct::PlayPause,
        (None, Keycode::Left) => step(true, crate::SEEK_STEP_US),
        (None, Keycode::Right) => step(false, crate::SEEK_STEP_US),
        (None, Keycode::Up) => SongAct::Show,
        (None, Keycode::Down) => SongAct::Nothing,
        (Some(Highlight::Seeking), Keycode::Left) => step(true, SEEK_BAR_STEP_US),
        (Some(Highlight::Seeking), Keycode::Right) => step(false, SEEK_BAR_STEP_US),
        (Some(Highlight::Seeking), Keycode::Up | Keycode::Down) => SongAct::LetGo,
        (Some(Highlight::Seeking), _) if ok => SongAct::LetGo,
        (Some(_), _) if ok => SongAct::Press,
        (Some(_), key) => SongAct::Move(direction(key)?),
        (None, _) => return None,
    })
}

/// What BACK (Esc) does on the song screen once no list, menu or arranging is open over it: [the
/// decision's](../../../docs/decisions/interface.md#on-a-television-the-remote-plays-the-song-and-reaches-practice-and-the-views)
/// ladder, one level a press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Back {
    /// Let the seek bar go: the highlight stays on it.
    LetGo,
    /// Close Practice, which has the highlight, giving it back to Practice's tab.
    ClosePractice,
    /// Close the panel open, whichever it is: Lanes, Parts, View or Settings, which the remote
    /// does not reach, opened with a mouse or a paired keyboard, close as Practice does.
    ClosePanel,
    /// Hide the highlight.
    Hide,
    /// Leave the song for the song list.
    Leave,
    /// Nothing: a computer's Esc with nothing open, which Shift+Esc leaves the song from.
    Nothing,
}

/// What BACK does on the song screen, the highlight at `highlight`, panel `panel` open, and
/// `leaves` saying whether Esc with nothing else to close leaves the song (a touch screen's or a
/// television's BACK) or not (a computer's Esc). The panel closes before the highlight hides, so
/// a panel the remote never reaches is still closed by it, and the highlight is never left in it.
#[must_use]
pub fn back(highlight: Option<Highlight>, panel: Option<PanelId>, leaves: bool) -> Back {
    match (highlight, panel) {
        (Some(Highlight::Seeking), _) => Back::LetGo,
        (Some(Highlight::Practice(_)), _) => Back::ClosePractice,
        (_, Some(_)) => Back::ClosePanel,
        (Some(_), None) => Back::Hide,
        (None, None) if leaves => Back::Leave,
        (None, None) => Back::Nothing,
    }
}

/// What a key does on a television's song list, the highlight on `highlight` above the songs
/// (`None` on the songs themselves).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SongsAct {
    /// Take the highlight up from the songs, to the filter shown.
    Up,
    /// Move the highlight one step above the songs.
    Move(Direction),
    /// Press what it is on.
    Press,
}

/// What `key` does on a television's song list, the highlight on `highlight` above the songs, the
/// song selected on the list's first line or not (`first_line`); `None` for a key that does what
/// it does on a computer (moving through the songs, OK opening one, BACK).
#[must_use]
pub fn songs_key(
    highlight: Option<BrowserHit>,
    first_line: bool,
    key: Keycode,
) -> Option<SongsAct> {
    let ok = matches!(key, Keycode::Return | Keycode::KpEnter | Keycode::Select);
    match highlight {
        None => (key == Keycode::Up && first_line).then_some(SongsAct::Up),
        Some(_) if ok => Some(SongsAct::Press),
        Some(_) => direction(key).map(SongsAct::Move),
    }
}

/// The direction an arrow moves the highlight; `None` for any other key.
fn direction(key: Keycode) -> Option<Direction> {
    match key {
        Keycode::Up => Some(Direction::Up),
        Keycode::Down => Some(Direction::Down),
        Keycode::Left => Some(Direction::Left),
        Keycode::Right => Some(Direction::Right),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_nothing_highlighted_ok_plays_the_arrows_seek_and_up_shows_the_highlight() {
        assert_eq!(song_key(None, Keycode::Return), Some(SongAct::PlayPause));
        assert_eq!(
            song_key(None, Keycode::MediaPlayPause),
            Some(SongAct::PlayPause)
        );
        assert_eq!(
            song_key(None, Keycode::Left),
            Some(SongAct::SeekBy(-5_000_000))
        );
        assert_eq!(
            song_key(None, Keycode::Right),
            Some(SongAct::SeekBy(5_000_000))
        );
        assert_eq!(song_key(None, Keycode::Up), Some(SongAct::Show));
        // Down neither transposes nor does anything else.
        assert_eq!(song_key(None, Keycode::Down), Some(SongAct::Nothing));
        // BACK and a keyboard's letters are the computer's.
        assert_eq!(song_key(None, Keycode::Escape), None);
        assert_eq!(song_key(None, Keycode::M), None);
    }

    #[test]
    fn a_highlight_moves_with_the_arrows_and_ok_presses_it() {
        let on = Some(Highlight::SHOWN);
        assert_eq!(song_key(on, Keycode::Return), Some(SongAct::Press));
        assert_eq!(
            song_key(on, Keycode::Up),
            Some(SongAct::Move(Direction::Up))
        );
        assert_eq!(
            song_key(on, Keycode::Left),
            Some(SongAct::Move(Direction::Left))
        );
        assert_eq!(
            song_key(on, Keycode::MediaPlayPause),
            Some(SongAct::PlayPause)
        );
        assert_eq!(song_key(on, Keycode::Escape), None);
        let practice = Some(Highlight::Practice(SideHit::Close));
        assert_eq!(
            song_key(practice, Keycode::Down),
            Some(SongAct::Move(Direction::Down))
        );
    }

    #[test]
    fn the_seek_bar_taken_seeks_further_until_it_is_let_go() {
        let taken = Some(Highlight::Seeking);
        assert_eq!(
            song_key(taken, Keycode::Left),
            Some(SongAct::SeekBy(-15_000_000))
        );
        assert_eq!(
            song_key(taken, Keycode::Right),
            Some(SongAct::SeekBy(15_000_000))
        );
        for key in [Keycode::Return, Keycode::Up, Keycode::Down] {
            assert_eq!(song_key(taken, key), Some(SongAct::LetGo), "{key:?}");
        }
    }

    #[test]
    fn the_highlight_stops_on_songs_practice_views_and_the_bottom_bar_only() {
        for hit in [
            FrameHit::Back,
            FrameHit::Panel(PanelId::Practice),
            FrameHit::Views,
            FrameHit::Page,
            FrameHit::Restart,
            FrameHit::PlayPause,
            FrameHit::Seek,
            FrameHit::Loop,
            FrameHit::Speed,
        ] {
            assert!(reaches_frame(hit), "{hit:?}");
        }
        for hit in [
            FrameHit::Panel(PanelId::Lanes),
            FrameHit::Panel(PanelId::Parts),
            FrameHit::Panel(PanelId::View),
            FrameHit::Panel(PanelId::Settings),
            FrameHit::Every(true),
            FrameHit::Band,
            FrameHit::Favorite,
            FrameHit::Midi(0),
        ] {
            assert!(!reaches_frame(hit), "{hit:?}");
        }
        assert!(reaches_songs(BrowserHit::Search));
        assert!(reaches_songs(BrowserHit::Page));
        assert!(!reaches_songs(BrowserHit::Star(0)));
        assert!(!reaches_songs(BrowserHit::Install));
    }

    #[test]
    fn back_closes_a_panel_the_remote_does_not_reach_then_leaves_the_song() {
        // A song with Lanes open from a mouse and nothing highlighted: the panel closes, and the
        // next BACK leaves, there being no highlight to hide.
        for id in [
            PanelId::Lanes,
            PanelId::Parts,
            PanelId::View,
            PanelId::Settings,
        ] {
            assert_eq!(back(None, Some(id), true), Back::ClosePanel, "{id:?}");
        }
        assert_eq!(back(None, None, true), Back::Leave);
        // With the highlight shown on the bottom bar the panel still closes first, then the
        // highlight hides, then the song is left.
        let on = Some(Highlight::SHOWN);
        assert_eq!(back(on, Some(PanelId::Lanes), true), Back::ClosePanel);
        assert_eq!(back(on, None, true), Back::Hide);
        // A computer's Esc with nothing open does nothing: Shift+Esc leaves.
        assert_eq!(back(None, None, false), Back::Nothing);
        assert_eq!(back(on, None, false), Back::Hide);
    }

    #[test]
    fn back_lets_the_seek_bar_go_and_closes_practice_before_anything_else() {
        let practice = Some(Highlight::Practice(SideHit::Close));
        assert_eq!(
            back(practice, Some(PanelId::Practice), true),
            Back::ClosePractice
        );
        assert_eq!(back(Some(Highlight::Seeking), None, true), Back::LetGo);
        assert_eq!(
            back(Some(Highlight::Seeking), Some(PanelId::Lanes), true),
            Back::LetGo
        );
        // Practice opened with a mouse, the highlight on the bottom bar: it closes as a panel.
        assert_eq!(
            back(Some(Highlight::SHOWN), Some(PanelId::Practice), true),
            Back::ClosePanel
        );
    }

    #[test]
    fn up_from_the_first_line_reaches_the_search_and_the_filters() {
        assert_eq!(songs_key(None, true, Keycode::Up), Some(SongsAct::Up));
        assert_eq!(songs_key(None, false, Keycode::Up), None);
        assert_eq!(
            songs_key(None, true, Keycode::Return),
            None,
            "opens the song"
        );
        let on = Some(BrowserHit::Search);
        assert_eq!(songs_key(on, true, Keycode::Return), Some(SongsAct::Press));
        assert_eq!(
            songs_key(on, true, Keycode::Down),
            Some(SongsAct::Move(Direction::Down))
        );
        assert_eq!(songs_key(on, true, Keycode::Escape), None);
    }
}
