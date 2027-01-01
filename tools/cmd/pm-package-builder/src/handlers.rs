//! The handlers: one per route, in the order the router lists them, as in KaraokeMachine's
//! `km-package-builder::handlers`. Each reads or writes through [`State::with_db`] and answers a
//! page, a fragment for htmx to swap, or a [`Refusal`] in words.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use askama::Template;
use axum::extract::{Form, Path as UrlPath, Query, State as AxumState};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{Html, IntoResponse, Redirect, Response};
use pm_curation::db::filter::PAGE_SIZE;
use pm_curation::db::{Db, Filter};
use pm_curation::model::FavoriteNode;
use pm_curation::settings::Settings;
use pm_curation::words::Said;
use pm_curation::{build, recent, scan, workspace};
use pm_song::ChordRating;

use crate::server::{Refusal, State};
use crate::views::{
    self, Choice, Confirm, Draw, DuplicatesPage, ErrorPage, FailuresPanel, FavoritesPage,
    FavoritesTable, FoldersPage, LyricHits, LyricSearchPage, OpenPage, PackageMembers, PackagePage,
    PackageSourcing, PackagesPage, PackagesTable, Pager, PickFavorite, PlayButtons, ProgressPanel,
    RecentFolder, RowContext, ScanPage, SettingsPage, SongPage, SongPartsPage, SongRowOne,
    SongRows, SongsPage, count, said as sentence, say,
};

type Shared = AxumState<Arc<State>>;
type Pairs = Vec<(String, String)>;
type Answer = Result<Response, Refusal>;

/// A template, drawn.
fn html(template: &impl Template) -> Answer {
    Ok(Html(template.draw()?).into_response())
}

/// A sentence for a `…-result` slot.
fn said(text: impl AsRef<str>) -> Answer {
    Ok(Html(format!(
        "<span class=\"good\">{}</span>",
        escape(text.as_ref())
    ))
    .into_response())
}

/// A sentence, and the song list asked to redraw itself where it is.
fn said_and_refresh(text: impl AsRef<str>) -> Answer {
    let mut response = said(text)?;
    response
        .headers_mut()
        .insert("HX-Trigger", HeaderValue::from_static("rows-changed"));
    Ok(response)
}

/// Sends the window somewhere else.
fn go(to: &str) -> Answer {
    let mut response = StatusCode::OK.into_response();
    response.headers_mut().insert(
        "HX-Redirect",
        HeaderValue::from_str(to).map_err(|e| Refusal::bad(e.to_string()))?,
    );
    Ok(response)
}

/// Text for HTML.
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The first value of `key`.
fn value<'a>(pairs: &'a Pairs, key: &str) -> &'a str {
    pairs
        .iter()
        .find(|(k, _)| k == key)
        .map_or("", |(_, v)| v.as_str())
}

/// A filter read from pairs.
fn filter_of(pairs: &Pairs) -> Filter {
    Filter::from_pairs(pairs.iter().map(|(k, v)| (k.as_str(), v.as_str())))
}

/// A path the page sent, percent-decoded when it says it was encoded.
fn path_value(pairs: &Pairs) -> PathBuf {
    let raw = value(pairs, "path");
    if value(pairs, "encoded").is_empty() {
        PathBuf::from(raw.trim())
    } else {
        PathBuf::from(decode(raw))
    }
}

/// Percent-decoding.
fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let Ok(byte) = u8::from_str_radix(&text[i + 1..i + 3], 16)
        {
            out.push(byte);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The songs a bulk action is for: the ticked ones, or every one the filter matches.
fn scoped_ids(state: &State, pairs: &Pairs) -> Result<Vec<String>, Refusal> {
    if value(pairs, "scope") == "matching" {
        let filter = filter_of(pairs);
        return state.with_db(|db| db.song_ids(&filter));
    }
    let ids: Vec<String> = pairs
        .iter()
        .filter(|(k, _)| k == "song_id")
        .map(|(_, v)| v.clone())
        .collect();
    if ids.is_empty() {
        return Err(Refusal::bad(say("said-tick-some")));
    }
    Ok(ids)
}

/// For a write over every song a filter matches: the count and a button to go ahead, unless the
/// page already said yes.
fn confirm_first(
    pairs: &Pairs,
    ids: &[String],
    what: Said,
    action: &str,
    target: &str,
) -> Option<Answer> {
    if value(pairs, "scope") != "matching" || value(pairs, "confirmed") == "1" {
        return None;
    }
    Some(html(&Confirm {
        said: sentence(&what.with("count", ids.len())),
        action: action.to_owned(),
        include: "#filters, #rows, closest form",
        target: target.to_owned(),
    }))
}

/// What a row needs besides its song.
fn row_context(state: &State) -> RowContext {
    let corpus = state.with_db(Db::corpus_languages).unwrap_or_default();
    let on_app = state.playing_on().on_app;
    RowContext {
        playing: if on_app {
            state.last_sent()
        } else {
            state.playing()
        },
        on_app,
        ratings: views::ratings(),
        languages: views::row_languages(&corpus),
    }
}

/// The language choices of the filter bar and the language tab.
fn language_choices(state: &State, chosen: &str) -> Vec<Choice> {
    let corpus = state.with_db(Db::corpus_languages).unwrap_or_default();
    views::row_languages(&corpus)
        .into_iter()
        .map(|tag| Choice {
            label: format!("{} ({tag})", views::language_name(&tag)),
            selected: tag == chosen,
            value: tag,
        })
        .collect()
}

/// The favorites a song's picker offers.
fn picks(all: &[FavoriteNode], of: &[FavoriteNode]) -> Vec<PickFavorite> {
    let mut seen_working = false;
    all.iter()
        .map(|f| {
            let rule_before = f.temporary && !seen_working;
            seen_working |= f.temporary;
            PickFavorite {
                id: f.id,
                name: f.name.clone(),
                filed: of.iter().any(|o| o.id == f.id),
                rule_before,
                imported: f.imported(),
            }
        })
        .collect()
}

/// A full page, or the error page inside the layout when it cannot be drawn.
fn page(state: &State, tab: &'static str, drawn: Result<Response, Refusal>) -> Response {
    match drawn {
        Ok(response) => response,
        Err(refusal) => {
            let status = refusal.status;
            let page = ErrorPage {
                chrome: state.chrome(tab),
                message: refusal.message,
            };
            match page.draw() {
                Ok(body) => (status, Html(body)).into_response(),
                Err(e) => Refusal::from(e).into_response(),
            }
        }
    }
}

// --- Opening a folder ---------------------------------------------------------------------------

pub async fn index(AxumState(state): Shared) -> Redirect {
    if state.root().is_some() {
        Redirect::to("/songs")
    } else {
        Redirect::to("/open")
    }
}

pub async fn open_page(AxumState(state): Shared) -> Answer {
    let recent = recent::list()
        .into_iter()
        .map(|path| RecentFolder {
            name: path.file_name().map_or_else(
                || path.display().to_string(),
                |n| n.to_string_lossy().into_owned(),
            ),
            present: path.is_dir(),
            indexed: workspace::is_indexed(&path),
            path: path.display().to_string(),
        })
        .collect();
    html(&OpenPage {
        current: state.root().map(|r| r.display().to_string()),
        recent,
        error: None,
        windowed: state.windowed(),
        start: crate::browse::home(),
    })
}

pub async fn open_list(Query(pairs): Query<Pairs>) -> Answer {
    let at = value(&pairs, "at");
    let at = (value(&pairs, "drives").is_empty() && !at.is_empty())
        .then(|| PathBuf::from(at))
        .or_else(|| {
            (value(&pairs, "drives").is_empty())
                .then(|| PathBuf::from(crate::browse::home()))
                .filter(|p| !p.as_os_str().is_empty())
        });
    html(&crate::browse::list(at.as_deref()))
}

pub async fn open_folder(AxumState(state): Shared, Form(pairs): Form<Pairs>) -> Answer {
    let path = path_value(&pairs);
    if path.as_os_str().is_empty() {
        return Err(Refusal::bad(say("open-type-a-path")));
    }
    let create = !value(&pairs, "create").is_empty();
    match state.open_folder(&path, create) {
        Ok(_) => go("/songs"),
        Err(reason) => Ok(Html(format!(
            "<p class=\"message error\">{}{}</p>",
            escape(&reason),
            if create {
                ""
            } else {
                " Press “Start curating here” to make its database."
            }
        ))
        .into_response()),
    }
}

pub async fn open_forget(Form(pairs): Form<Pairs>) -> Answer {
    recent::forget(&path_value(&pairs));
    let mut response = said(say("open-forgotten"))?;
    response
        .headers_mut()
        .insert("HX-Refresh", HeaderValue::from_static("true"));
    Ok(response)
}

pub async fn open_close(AxumState(state): Shared) -> Answer {
    state.close();
    go("/open")
}

pub async fn quit(AxumState(state): Shared) -> Answer {
    state.quit();
    said(say("said-quit"))
}

pub async fn open_in_browser(Form(pairs): Form<Pairs>) -> Answer {
    let url = value(&pairs, "url");
    let ours = ["http://127.0.0.1:", "http://localhost:", "http://[::1]:"]
        .iter()
        .any(|p| url.starts_with(p));
    if !ours {
        return Err(Refusal::bad(say("said-browser-ours")));
    }
    sm_osopen::open_url(url)
        .map_err(|e| Refusal::bad(sentence(&Said::new("said-browser-none").with("reason", e))))?;
    said(say("said-browser"))
}

// --- Songs --------------------------------------------------------------------------------------

/// The rows for `filter`.
fn rows_of(state: &State, filter: &Filter) -> Result<SongRows, Refusal> {
    let page = state.with_db(|db| db.song_rows(filter))?;
    let favorites = state.with_db(Db::favorites)?;
    let pager = {
        let base = Filter {
            offset: 0,
            ..filter.clone()
        };
        Pager::new(page.offset, page.total, "/songs/rows", "#rows", |offset| {
            let query = base.query_string(false);
            if query.is_empty() {
                format!("offset={offset}")
            } else {
                format!("{query}&offset={offset}")
            }
        })
    };
    Ok(SongRows {
        songs: page.rows,
        ctx: row_context(state),
        pager,
        query: filter.clone(),
        offset: page.offset,
        total: page.total,
        scanning: state.scanning(),
        chips: views::chips(filter, &favorites),
        oob_chips: true,
        editing: false,
        picking: false,
        pick: Vec::new(),
    })
}

pub async fn songs(AxumState(state): Shared, Query(pairs): Query<Pairs>) -> Response {
    let drawn = (|| {
        let filter = filter_of(&pairs);
        let rows = SongRows {
            oob_chips: false,
            ..rows_of(&state, &filter)?
        };
        // The page travels with the filter, as in KaraokeMachine: the Songs tab comes back to the
        // page somebody was on. The offset *shown*, which an offset past the end has had clamped.
        state.set_songs_href(&shown(&filter, rows.offset));
        let rows = rows.draw()?;
        let favorites = state.with_db(Db::favorites)?;
        html(&SongsPage {
            chrome: state.chrome("songs"),
            packages: state.with_db(Db::packages)?,
            known_tags: state.with_db(Db::known_tags)?,
            languages: language_choices(&state, &filter.language),
            chips: views::chips(&filter, &favorites),
            oob_chips: false,
            favorites,
            query: filter,
            rows,
        })
    })();
    page(&state, "songs", drawn)
}

pub async fn song_rows(AxumState(state): Shared, Query(pairs): Query<Pairs>) -> Answer {
    let filter = filter_of(&pairs);
    let rows = rows_of(&state, &filter)?;
    // With the page, so that reloading, a bookmark or Back lands where the list was, not at the top.
    let query = shown(&filter, rows.offset);
    state.set_songs_href(&query);
    let mut response = html(&rows)?;
    let url = if query.is_empty() {
        "/songs".to_owned()
    } else {
        format!("/songs?{query}")
    };
    if let Ok(url) = HeaderValue::from_str(&url) {
        response.headers_mut().insert("HX-Push-Url", url);
    }
    Ok(response)
}

/// `filter`'s query string at the page actually drawn, `offset`.
fn shown(filter: &Filter, offset: usize) -> String {
    Filter {
        offset,
        ..filter.clone()
    }
    .query_string(true)
}

/// One row, drawn as asked.
fn one_row(state: &State, id: &str, editing: bool, picking: bool) -> Answer {
    let song = state.with_db(|db| db.song_row(id))?.ok_or_else(|| {
        Refusal::not_found(sentence(&Said::new("refused-no-song").with("id", &*id)))
    })?;
    let pick = if picking {
        let all = state.with_db(Db::favorites)?;
        let of = state.with_db(|db| db.favorites_of(id))?;
        picks(&all, &of)
    } else {
        Vec::new()
    };
    html(&SongRowOne {
        song,
        ctx: row_context(state),
        editing,
        picking,
        pick,
    })
}

pub async fn song_row(
    AxumState(state): Shared,
    UrlPath(id): UrlPath<String>,
    Query(pairs): Query<Pairs>,
) -> Answer {
    one_row(
        &state,
        &id,
        !value(&pairs, "editing").is_empty(),
        !value(&pairs, "picking").is_empty(),
    )
}

pub async fn rename(
    AxumState(state): Shared,
    UrlPath(id): UrlPath<String>,
    Form(pairs): Form<Pairs>,
) -> Answer {
    state.with_db(|db| db.rename(&id, value(&pairs, "title"), value(&pairs, "row_artist")))?;
    one_row(&state, &id, false, false)
}

pub async fn edit_song(
    AxumState(state): Shared,
    UrlPath(id): UrlPath<String>,
    Form(pairs): Form<Pairs>,
) -> Answer {
    state.with_db(|db| {
        db.rename(&id, value(&pairs, "title"), value(&pairs, "artist"))?;
        db.set_notes(&id, value(&pairs, "notes"))
    })?;
    let mut response = said(say("said-saved"))?;
    response
        .headers_mut()
        .insert("HX-Refresh", HeaderValue::from_static("true"));
    Ok(response)
}

pub async fn set_song_language(
    AxumState(state): Shared,
    UrlPath(id): UrlPath<String>,
    Form(pairs): Form<Pairs>,
) -> Answer {
    state
        .with_db(|db| db.set_language(std::slice::from_ref(&id), value(&pairs, "row_language")))?;
    one_row(&state, &id, false, false)
}

pub async fn user_score(
    AxumState(state): Shared,
    UrlPath(id): UrlPath<String>,
    Query(query): Query<Pairs>,
    Form(pairs): Form<Pairs>,
) -> Answer {
    let score = value(&pairs, "score").parse::<u8>().ok();
    state.with_db(|db| db.set_user_score(&id, score))?;
    if value(&query, "as") == "page" {
        let mut response = said(say("said-rated"))?;
        response
            .headers_mut()
            .insert("HX-Refresh", HeaderValue::from_static("true"));
        return Ok(response);
    }
    one_row(&state, &id, false, false)
}

pub async fn song_favorite(
    AxumState(state): Shared,
    UrlPath((id, favorite)): UrlPath<(String, i64)>,
    Query(query): Query<Pairs>,
) -> Answer {
    let filed = state.with_db(|db| db.toggle_favorite(&id, favorite))?;
    if value(&query, "as") == "page" {
        let mut response = said(say(if filed {
            "said-filed-one"
        } else {
            "said-taken-out"
        }))?;
        response
            .headers_mut()
            .insert("HX-Refresh", HeaderValue::from_static("true"));
        return Ok(response);
    }
    one_row(&state, &id, false, true)
}

pub async fn song_favorite_new(
    AxumState(state): Shared,
    UrlPath(id): UrlPath<String>,
    Form(pairs): Form<Pairs>,
) -> Answer {
    state.with_db(|db| {
        let favorite = db.create_favorite(value(&pairs, "name"))?;
        db.toggle_favorite(&id, favorite).map(|_| ())
    })?;
    one_row(&state, &id, false, true)
}

/// `POST /songs/{id}/send`: the parts page's button, sending the song to the PianoMachine app with
/// the parts, fixes and transpose the page shows, whatever Settings say the ▶ plays on.
pub async fn send_to_app(AxumState(state): Shared, UrlPath(id): UrlPath<String>) -> Answer {
    play_on_app(&state, id).await
}

pub async fn play(AxumState(state): Shared, UrlPath(id): UrlPath<String>) -> Answer {
    if state.playing_on().on_app {
        return play_on_app(&state, id).await;
    }
    let mut ctx = row_context(&state);
    if state.playing().as_deref() == Some(id.as_str()) {
        let _ = state.player.pause();
        state.set_playing(None);
        ctx.playing = None;
        return html(&PlayButtons {
            play_ids: vec![id],
            ctx,
            said: String::new(),
            bad: false,
        });
    }
    let started = (|| -> Result<String, String> {
        let (entry, midi) = state
            .with_db(|db| Ok(build::entry_of(db, &id, 1)))
            .map_err(|r| r.message)?
            .map_err(|s| sentence(&s))?;
        let title = entry.title.clone();
        let loaded = pm_pkg::prepare(&midi, &entry).map_err(|e| e.to_string())?;
        state.player.load(loaded, false)?;
        state.set_loaded(Some(id.clone()));
        state.player.play()?;
        Ok(title)
    })();
    match started {
        Ok(title) => {
            let before = state.set_playing(Some(id.clone()));
            ctx.playing = Some(id.clone());
            let mut play_ids = vec![id];
            play_ids.extend(before.filter(|b| !play_ids.contains(b)));
            html(&PlayButtons {
                play_ids,
                ctx,
                said: sentence(&Said::new("said-playing").with("title", title)),
                bad: false,
            })
        }
        Err(why) => html(&PlayButtons {
            play_ids: vec![id],
            ctx,
            said: sentence(&Said::new("said-cannot-play").with("reason", why)),
            bad: true,
        }),
    }
}

/// The row's ▶ with Settings saying the app: the song and its package entry, built as a package
/// would hold it (its parts, fixes and transpose), are sent to the PianoMachine app,
/// which shows and plays it. As KaraokeMachine's ▶ plays on its machine. Whatever plays here
/// stops, so two copies do not sound at once. The song sent stays lit, as KaraokeMachine's does:
/// the app is not asked whether it still plays, so the button says what was last sent there.
///
/// With Settings saying the Builder plays, only the parts page sends here: the buttons of what
/// stopped playing here are drawn again, and none is lit for the app, which they do not stand for.
async fn play_on_app(state: &State, id: String) -> Answer {
    let on_app = state.playing_on().on_app;
    let mut ctx = row_context(state);
    let stopped = state.set_playing(None);
    if stopped.is_some() {
        let _ = state.player.pause();
    }
    let before = ctx.playing.clone();
    let mut play_ids = if on_app {
        vec![id.clone()]
    } else {
        ctx.playing = None;
        stopped.into_iter().collect()
    };

    let built = state
        .with_db(|db| Ok(build::entry_of(db, &id, 1)))
        .map_err(|r| r.message)
        .and_then(|built| built.map_err(|s| sentence(&s)));
    let (said, bad) = match built {
        Err(why) => (
            sentence(&Said::new("said-cannot-play").with("reason", why)),
            true,
        ),
        Ok((entry, midi)) => {
            let client = state.app_client();
            match client.play_upload(midi, &entry).await {
                Ok(_) => {
                    // Moved only once the app has taken it, so a refused play keeps the highlight.
                    state.set_last_sent(&id);
                    if on_app {
                        ctx.playing = Some(id.clone());
                        play_ids.extend(before.filter(|b| *b != id));
                    }
                    (
                        sentence(
                            &Said::new("said-playing-on-app")
                                .with("title", &entry.title)
                                .with("url", client.base()),
                        ),
                        false,
                    )
                }
                Err(why) => (sentence(&why.said()), true),
            }
        }
    };
    html(&PlayButtons {
        play_ids,
        ctx,
        said,
        bad,
    })
}

pub async fn song(AxumState(state): Shared, UrlPath(id): UrlPath<String>) -> Response {
    let drawn = (|| {
        let song = state.with_db(|db| db.song(&id))?.ok_or_else(|| {
            Refusal::not_found(sentence(&Said::new("refused-no-song").with("id", &*id)))
        })?;
        let score_panel = views::ScorePanel::of(&song, row_context(&state), false).draw()?;
        let parts_summary = crate::song_parts::summary_drawn(&state, &id)?;
        let lyrics_warnings = song
            .parsed_lyrics_warnings()
            .into_iter()
            .map(|w| (w.code, w.message))
            .collect();
        let files = song.row.paths.lines().map(str::to_owned).collect();
        let lyrics = song
            .lyrics
            .as_deref()
            .unwrap_or_default()
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(str::to_owned)
            .collect();
        let all = state.with_db(Db::favorites)?;
        let favorites = picks(&all, &song.favorites);
        html(&SongPage {
            chrome: state.chrome("songs"),
            ctx: row_context(&state),
            score_panel,
            parts_summary,
            lyrics_warnings,
            files,
            lyrics,
            favorites,
            melody_said: melody_said(&song),
            chords_said: chords_said(&song),
            notes_said: sentence(
                &Said::new("song-notes-on-channels")
                    .with("notes", song.note_count)
                    .with("channels", song.channel_count),
            ),
            song,
        })
    })();
    page(&state, "songs", drawn)
}

/// `GET /songs/{id}/parts`: the song's parts page.
pub async fn song_parts_page(AxumState(state): Shared, UrlPath(id): UrlPath<String>) -> Response {
    let drawn = (|| {
        let song = state.with_db(|db| db.song(&id))?.ok_or_else(|| {
            Refusal::not_found(sentence(&Said::new("refused-no-song").with("id", &*id)))
        })?;
        html(&SongPartsPage {
            chrome: state.chrome("songs"),
            parts_panel: crate::song_parts::panel_drawn(&state, &id)?,
            score_panel: views::ScorePanel::of(&song, row_context(&state), false).draw()?,
            song,
        })
    })();
    page(&state, "songs", drawn)
}

/// How much of the song its piano rolls would name chords over, how far the chords of its chord
/// sheet can be believed, and, with a chart in the file, how far the rolls' agree with it.
fn chords_said(song: &pm_curation::model::SongDetail) -> String {
    let Some(coverage) = song.chord_coverage else {
        return say("song-chords-not-looked");
    };
    let mut named = sentence(&Said::new("song-chords-named").with("coverage", coverage));
    if let Some(confidence) = song.chord_confidence {
        let rated = match ChordRating::of(confidence) {
            ChordRating::Good => "song-chords-good",
            ChordRating::Fair => "song-chords-fair",
            ChordRating::Poor => "song-chords-poor",
        };
        let rated = sentence(&Said::new(rated).with("confidence", confidence));
        named = format!("{named}; {rated}");
    }
    let marks = song.chord_marks.unwrap_or(0);
    if marks == 0 {
        return named;
    }
    let chart = match song.chord_agreement {
        Some(agreement) => Said::new("song-chords-chart-agrees")
            .with("marks", marks)
            .with("agreement", agreement),
        None => Said::new("song-chords-chart").with("marks", marks),
    };
    format!("{named}; {}", sentence(&chart))
}

/// Which channel plays the sung line, and how it was found, or why none was claimed.
fn melody_said(song: &pm_curation::model::SongDetail) -> String {
    if let Some(channel) = song.melody_channel {
        let signals: Vec<String> = song
            .parsed_melody_signals()
            .iter()
            .filter_map(|code| {
                Some(say(match code.as_str() {
                    "track_name" => "melody-signal-track-name",
                    "lyric_alignment" => "melody-signal-lyric-alignment",
                    "note_per_syllable" => "melody-signal-note-per-syllable",
                    "monophonic" => "melody-signal-monophonic",
                    "vocal_range" => "melody-signal-vocal-range",
                    "conventional_channel" => "melody-signal-conventional-channel",
                    _ => return None,
                }))
            })
            .collect();
        return sentence(
            &Said::new("song-melody-channel")
                .with("channel", channel + 1)
                .with(
                    "confidence",
                    (song.melody_confidence.unwrap_or_default() * 100.0).round() as i64,
                )
                .with("signals", signals.join(", ")),
        );
    }
    let why = match song.melody_abstained.as_deref() {
        None => return say("song-melody-not-looked"),
        Some("no_candidates") => "melody-abstained-no-candidates",
        Some("nothing_monophonic") => "melody-abstained-nothing-monophonic",
        Some("outside_vocal_range") => "melody-abstained-outside-vocal-range",
        Some("silent_under_the_words") => "melody-abstained-silent-under-the-words",
        Some("ambiguous") => "melody-abstained-ambiguous",
        Some(_) => "melody-abstained-no-supporting-evidence",
    };
    sentence(&Said::new("song-melody-none").with("why", say(why)))
}

pub async fn bulk_language(AxumState(state): Shared, Form(pairs): Form<Pairs>) -> Answer {
    let ids = scoped_ids(&state, &pairs)?;
    let language = value(&pairs, "set_language");
    let what = Said::new(if language.is_empty() {
        "confirm-language-clear"
    } else {
        "confirm-language"
    });
    if let Some(ask) = confirm_first(
        &pairs,
        &ids,
        what,
        "/songs/language-bulk",
        "#bulk-language-result",
    ) {
        return ask;
    }
    let n = state.with_db(|db| db.set_language(&ids, language))?;
    said_and_refresh(count("said-language-set", n as u64))
}

pub async fn bulk_tag(AxumState(state): Shared, Form(pairs): Form<Pairs>) -> Answer {
    let ids = scoped_ids(&state, &pairs)?;
    let tag = value(&pairs, "set_tag").trim().to_owned();
    let add = value(&pairs, "tag_action") != "remove";
    let what = Said::new(if add { "confirm-tag" } else { "confirm-untag" }).with("tag", &tag);
    if let Some(ask) = confirm_first(&pairs, &ids, what, "/songs/tag-bulk", "#bulk-tag-result") {
        return ask;
    }
    let n = state.with_db(|db| db.tag_songs(&ids, &tag, add))?;
    said_and_refresh(count(
        if add { "said-tagged" } else { "said-untagged" },
        n as u64,
    ))
}

pub async fn bulk_delete(AxumState(state): Shared, Form(pairs): Form<Pairs>) -> Answer {
    let ids = scoped_ids(&state, &pairs)?;
    let delete = value(&pairs, "delete_action") != "undelete";
    let what = Said::new(if delete {
        "confirm-delete"
    } else {
        "confirm-undelete"
    });
    if let Some(ask) = confirm_first(
        &pairs,
        &ids,
        what,
        "/songs/delete-bulk",
        "#bulk-delete-result",
    ) {
        return ask;
    }
    let n = state.with_db(|db| db.set_deleted(&ids, delete))?;
    said_and_refresh(count(
        if delete {
            "said-deleted"
        } else {
            "said-undeleted"
        },
        n as u64,
    ))
}

pub async fn bulk_favorite(AxumState(state): Shared, Form(pairs): Form<Pairs>) -> Answer {
    let ids = scoped_ids(&state, &pairs)?;
    let favorite: i64 = value(&pairs, "favorite_id")
        .parse()
        .map_err(|_| Refusal::bad(say("said-choose-favorite")))?;
    let name = state
        .with_db(|db| db.favorite(favorite))?
        .ok_or_else(|| Refusal::bad(say("said-favorite-gone")))?
        .name;
    let add = value(&pairs, "favorite_action") != "remove";
    let what = Said::new(if add {
        "confirm-file"
    } else {
        "confirm-unfile"
    })
    .with("favorite", &name);
    if let Some(ask) = confirm_first(
        &pairs,
        &ids,
        what,
        "/songs/favorite-bulk",
        "#bulk-favorite-result",
    ) {
        return ask;
    }
    let n = state.with_db(|db| db.file_songs(&ids, favorite, add))?;
    said_and_refresh(sentence(
        &Said::new(if add {
            "said-filed-into"
        } else {
            "said-took-out"
        })
        .with("count", n)
        .with("favorite", name),
    ))
}

// --- Favorites ----------------------------------------------------------------------------------

fn favorites_table(state: &State, oob: bool) -> Result<String, Refusal> {
    let mut seen_working = false;
    let favorites = state
        .with_db(Db::favorites)?
        .into_iter()
        .map(|f| {
            let rule = f.temporary && !seen_working;
            seen_working |= f.temporary;
            (f, rule)
        })
        .collect();
    Ok(FavoritesTable { favorites, oob }.draw()?)
}

fn said_with(text: &str, extra: &str) -> Answer {
    Ok(Html(format!(
        "<span class=\"good\">{}</span>{extra}",
        escape(text)
    ))
    .into_response())
}

pub async fn favorites(AxumState(state): Shared) -> Response {
    let drawn = (|| {
        html(&FavoritesPage {
            chrome: state.chrome("favorites"),
            table: favorites_table(&state, false)?,
        })
    })();
    page(&state, "favorites", drawn)
}

pub async fn create_favorite(AxumState(state): Shared, Form(pairs): Form<Pairs>) -> Answer {
    state.with_db(|db| db.create_favorite(value(&pairs, "name")))?;
    said_with(&say("said-made"), &favorites_table(&state, true)?)
}

pub async fn add_to_favorite(AxumState(state): Shared, Form(pairs): Form<Pairs>) -> Answer {
    let ids = scoped_ids(&state, &pairs)?;
    let favorite: i64 = value(&pairs, "favorite_id")
        .parse()
        .map_err(|_| Refusal::bad(say("said-choose-favorite")))?;
    let n = state.with_db(|db| db.file_songs(&ids, favorite, true))?;
    said(count("said-filed", n as u64))
}

pub async fn rename_favorite(
    AxumState(state): Shared,
    UrlPath(id): UrlPath<i64>,
    Form(pairs): Form<Pairs>,
) -> Answer {
    state.with_db(|db| db.rename_favorite(id, value(&pairs, "name")))?;
    said_with(&say("said-renamed"), &favorites_table(&state, true)?)
}

pub async fn delete_favorite(AxumState(state): Shared, UrlPath(id): UrlPath<i64>) -> Answer {
    state.with_db(|db| db.delete_favorite(id))?;
    said_with(&say("said-deleted-one"), &favorites_table(&state, true)?)
}

pub async fn favorite_temporary(
    AxumState(state): Shared,
    UrlPath(id): UrlPath<i64>,
    Form(pairs): Form<Pairs>,
) -> Answer {
    let temporary = !value(&pairs, "temporary").is_empty();
    state.with_db(|db| db.set_favorite_temporary(id, temporary))?;
    let text = say(if temporary {
        "said-now-a-working-list"
    } else {
        "said-now-a-filing"
    });
    said_with(&text, &favorites_table(&state, true)?)
}

// --- Lyrics, folders, duplicates ----------------------------------------------------------------

fn lyric_hits_of(state: &State, q: &str, offset: usize) -> Result<LyricHits, Refusal> {
    let page = state.with_db(|db| db.lyric_hits(q, offset))?;
    let encoded = views::enc(q);
    Ok(LyricHits {
        searched: !q.trim().is_empty(),
        indexed: state.with_db(Db::has_lyrics)?,
        pager: Pager::new(page.offset, page.total, "/lyrics/hits", "#hits", |o| {
            format!("q={encoded}&offset={o}")
        }),
        hits: page.rows,
        ctx: row_context(state),
        editing: false,
        picking: false,
        pick: Vec::new(),
    })
}

pub async fn lyric_search(AxumState(state): Shared, Query(pairs): Query<Pairs>) -> Response {
    let drawn = (|| {
        let q = value(&pairs, "q").to_owned();
        html(&LyricSearchPage {
            chrome: state.chrome("lyrics"),
            favorites: state.with_db(Db::favorites)?,
            hits: lyric_hits_of(&state, &q, 0)?.draw()?,
            q,
        })
    })();
    page(&state, "lyrics", drawn)
}

pub async fn lyric_hits(AxumState(state): Shared, Query(pairs): Query<Pairs>) -> Answer {
    let offset = value(&pairs, "offset").parse().unwrap_or(0) / PAGE_SIZE * PAGE_SIZE;
    html(&lyric_hits_of(&state, value(&pairs, "q"), offset)?)
}

pub async fn folders(AxumState(state): Shared, Query(pairs): Query<Pairs>) -> Response {
    let drawn = (|| {
        let path = value(&pairs, "path").to_owned();
        let sort = value(&pairs, "sort").to_owned();
        let folders = state.with_db(|db| db.folders(&path, &sort))?;
        let mut crumbs = Vec::new();
        let mut so_far = String::new();
        for segment in path.split('/').filter(|s| !s.is_empty()) {
            so_far.push_str(segment);
            so_far.push('/');
            crumbs.push((segment.to_owned(), so_far.clone()));
        }
        let parent = crumbs
            .len()
            .checked_sub(2)
            .map_or_else(String::new, |i| crumbs[i].1.clone());
        let head = |key: &str| -> (String, &'static str) {
            let current = sort.trim_start_matches('-') == key || (sort.is_empty() && key == "name");
            let descending = sort.starts_with('-');
            let next = if current && !descending {
                format!("-{key}")
            } else {
                key.to_owned()
            };
            let arrow = match (current, descending) {
                (true, false) => " ▲",
                (true, true) => " ▼",
                _ => "",
            };
            (format!("&sort={next}"), arrow)
        };
        html(&FoldersPage {
            chrome: state.chrome("folders"),
            sort_suffix: if sort.is_empty() {
                String::new()
            } else {
                format!("&sort={sort}")
            },
            heads: [head("name"), head("songs"), head("suitability")],
            path,
            parent,
            crumbs,
            folders,
        })
    })();
    page(&state, "folders", drawn)
}

pub async fn duplicates(AxumState(state): Shared) -> Response {
    let drawn = (|| {
        let counts = state.with_db(Db::group_counts)?;
        html(&DuplicatesPage {
            chrome: state.chrome("duplicates"),
            groups: counts.groups,
            hidden: counts.hidden,
            identical: counts.identical,
            found: sentence(
                &Said::new("duplicates-found")
                    .with("groups", counts.groups)
                    .with("hidden", counts.hidden),
            ),
        })
    })();
    page(&state, "duplicates", drawn)
}

pub async fn suggest_duplicates(AxumState(state): Shared) -> Answer {
    if state.scanning() {
        return Err(Refusal::bad(say("said-scan-groups")));
    }
    let counts = state.with_db(|db| {
        let counts = db.cluster()?;
        db.rebuild_folders()?;
        Ok(counts)
    })?;
    let mut response = said(sentence(
        &Said::new("said-grouped")
            .with("groups", counts.groups)
            .with("hidden", counts.hidden),
    ))?;
    response
        .headers_mut()
        .insert("HX-Refresh", HeaderValue::from_static("true"));
    Ok(response)
}

// --- Packages -----------------------------------------------------------------------------------

fn packages_table(state: &State, oob: bool) -> Result<String, Refusal> {
    Ok(PackagesTable {
        packages: state.with_db(Db::packages)?,
        oob,
    }
    .draw()?)
}

/// The favorites a package is sourced from, and the picker for one more.
fn sourcing(state: &State, id: &str, oob: bool) -> Result<String, Refusal> {
    let sources = state.with_db(|db| db.package_sources(id))?;
    let all = state.with_db(Db::favorites)?;
    let choices = all
        .iter()
        .filter(|f| !sources.iter().any(|s| s.id == f.id))
        .cloned()
        .collect();
    Ok(PackageSourcing {
        package_id: id.to_owned(),
        any_favorites: !all.is_empty(),
        sources,
        choices,
        oob,
    }
    .draw()?)
}

fn members(state: &State, id: &str, oob: bool) -> Result<String, Refusal> {
    Ok(PackageMembers {
        package_id: id.to_owned(),
        rows: state.with_db(|db| db.members(id))?,
        oob,
    }
    .draw()?)
}

pub async fn packages(AxumState(state): Shared) -> Response {
    let drawn = (|| {
        let settings = state.with_db(Settings::load)?;
        html(&PackagesPage {
            chrome: state.chrome("packages"),
            publisher: settings.publisher,
            table: packages_table(&state, false)?,
        })
    })();
    page(&state, "packages", drawn)
}

pub async fn create_package(AxumState(state): Shared, Form(pairs): Form<Pairs>) -> Answer {
    let start = value(&pairs, "start_number").parse().unwrap_or(1);
    let publisher = value(&pairs, "publisher");
    let id = state.with_db(|db| {
        db.create_package(
            value(&pairs, "name"),
            Some(publisher),
            value(&pairs, "version"),
            start,
        )
    })?;
    go(&format!("/packages/{id}"))
}

pub async fn add_to_package(AxumState(state): Shared, Form(pairs): Form<Pairs>) -> Answer {
    let ids = scoped_ids(&state, &pairs)?;
    let package = value(&pairs, "package_id").to_owned();
    if package.is_empty() {
        return Err(Refusal::bad(say("said-choose-package")));
    }
    if let Some(ask) = confirm_first(
        &pairs,
        &ids,
        Said::new("confirm-add-to-package"),
        "/packages/add",
        "#package-add-result",
    ) {
        return ask;
    }
    let n = state.with_db(|db| db.add_to_package(&package, &ids))?;
    said_and_refresh(count(
        if n < ids.len() {
            "said-added-some"
        } else {
            "said-added"
        },
        n as u64,
    ))
}

pub async fn package_from_filter(AxumState(state): Shared, Form(pairs): Form<Pairs>) -> Answer {
    let filter = filter_of(&pairs);
    let ids = state.with_db(|db| db.song_ids(&filter))?;
    if ids.is_empty() {
        return Err(Refusal::bad(say("said-no-match")));
    }
    let name = value(&pairs, "name").to_owned();
    if value(&pairs, "confirmed") != "1" {
        return html(&Confirm {
            said: sentence(
                &Said::new("confirm-package-from-filter")
                    .with("name", &name)
                    .with("count", ids.len()),
            ),
            action: "/packages/from-filter".to_owned(),
            include: "#filters, closest form",
            target: "#from-filter-result".to_owned(),
        });
    }
    let publisher = state.with_db(Settings::load)?.publisher;
    let id = state.with_db(|db| {
        let id = db.create_package(&name, Some(&publisher), "1", 1)?;
        db.add_to_package(&id, &ids)?;
        Ok(id)
    })?;
    go(&format!("/packages/{id}"))
}

pub async fn package(AxumState(state): Shared, UrlPath(id): UrlPath<String>) -> Response {
    let drawn = (|| {
        let package = state.with_db(|db| db.package(&id))?.ok_or_else(|| {
            Refusal::not_found(sentence(&Said::new("refused-no-package").with("id", &*id)))
        })?;
        let out_dir = state.with_db(|db| Ok(Settings::load(db)?.out_dir(db)))?;
        let out_file = out_dir
            .join(build::file_name(&package.id, &package.version))
            .display()
            .to_string();
        html(&PackagePage {
            chrome: state.chrome("packages"),
            members: members(&state, &id, false)?,
            sourcing: sourcing(&state, &id, false)?,
            out_file,
            renumber: sentence(&Said::new("package-renumber").with("number", package.start_number)),
            renumber_confirm: sentence(
                &Said::new("package-renumber-confirm").with("number", package.start_number),
            ),
            send: state.chosen_library().map(|chosen| {
                sentence(&Said::new("package-send").with("library", library_name(&chosen)))
            }),
            package,
        })
    })();
    page(&state, "packages", drawn)
}

pub async fn delete_package(AxumState(state): Shared, UrlPath(id): UrlPath<String>) -> Answer {
    state.with_db(|db| db.delete_package(&id))?;
    said_with(&say("said-deleted-one"), &packages_table(&state, true)?)
}

pub async fn package_settings(
    AxumState(state): Shared,
    UrlPath(id): UrlPath<String>,
    Form(pairs): Form<Pairs>,
) -> Answer {
    let start = value(&pairs, "start_number").parse().unwrap_or(1);
    state.with_db(|db| {
        db.update_package(
            &id,
            value(&pairs, "name"),
            Some(value(&pairs, "publisher")),
            value(&pairs, "version"),
            start,
        )
    })?;
    let mut response = said(say("said-saved"))?;
    response
        .headers_mut()
        .insert("HX-Refresh", HeaderValue::from_static("true"));
    Ok(response)
}

pub async fn package_number(
    AxumState(state): Shared,
    UrlPath(id): UrlPath<String>,
    Form(pairs): Form<Pairs>,
) -> Answer {
    let number = value(&pairs, "number")
        .parse()
        .map_err(|_| Refusal::bad(say("said-number-whole")))?;
    state.with_db(|db| db.set_number(&id, value(&pairs, "song_id"), number))?;
    said_with(&say("said-numbered"), &members(&state, &id, true)?)
}

pub async fn package_remove(
    AxumState(state): Shared,
    UrlPath(id): UrlPath<String>,
    Form(pairs): Form<Pairs>,
) -> Answer {
    state.with_db(|db| db.remove_from_package(&id, value(&pairs, "song_id")))?;
    said_with(&say("said-removed"), &members(&state, &id, true)?)
}

pub async fn package_renumber(AxumState(state): Shared, UrlPath(id): UrlPath<String>) -> Answer {
    state.with_db(|db| db.renumber(&id))?;
    said_with(&say("said-renumbered"), &members(&state, &id, true)?)
}

fn favorite_of(pairs: &Pairs) -> Result<i64, Refusal> {
    value(pairs, "favorite")
        .parse()
        .map_err(|_| Refusal::bad(say("said-choose-favorite")))
}

pub async fn package_source_add(
    AxumState(state): Shared,
    UrlPath(id): UrlPath<String>,
    Form(pairs): Form<Pairs>,
) -> Answer {
    source(&state, &id, &pairs, true)
}

pub async fn package_source_remove(
    AxumState(state): Shared,
    UrlPath(id): UrlPath<String>,
    Form(pairs): Form<Pairs>,
) -> Answer {
    source(&state, &id, &pairs, false)
}

/// Adds or removes one source, and answers with a sentence and the panel redrawn out of band, as
/// KaraokeMachine's `sourced`: the page stays on the Sourced from tab, so one list after another can
/// be added.
fn source(state: &State, id: &str, pairs: &Pairs, member: bool) -> Answer {
    let favorite = favorite_of(pairs)?;
    state.with_db(|db| db.set_package_source(id, favorite, member))?;
    let name = state
        .with_db(Db::favorites)?
        .into_iter()
        .find(|f| f.id == favorite)
        .map(|f| f.name)
        .unwrap_or_default();
    let key = if member {
        "said-source-added"
    } else {
        "said-source-removed"
    };
    said_with(
        &sentence(&Said::new(key).with("name", name)),
        &sourcing(state, id, true)?,
    )
}

pub async fn sync_package(AxumState(state): Shared, UrlPath(id): UrlPath<String>) -> Answer {
    let n = state.with_db(|db| db.sync_package(&id))?;
    said_with(
        &if n == 0 {
            say("said-nothing-new")
        } else {
            count("said-added", n as u64)
        },
        &members(&state, &id, true)?,
    )
}

/// The file the Build tab's box names, under the folder when relative, `.pmpkg` when it has no
/// extension.
fn out_file(state: &State, pairs: &Pairs) -> Result<PathBuf, Refusal> {
    let root = state.root().ok_or_else(Refusal::no_folder)?;
    let file = value(pairs, "file").trim();
    if file.is_empty() {
        return Err(Refusal::bad(say("said-say-where")));
    }
    let mut out = PathBuf::from(file);
    if out.is_relative() {
        out = root.join(out);
    }
    if out.extension().is_none() {
        out.set_extension("pmpkg");
    }
    Ok(out)
}

/// Builds the package `id` into `out`: what was written, or every reason it was not, said.
async fn build_into(
    state: &Arc<State>,
    id: String,
    out: PathBuf,
) -> Result<Result<build::Built, String>, Refusal> {
    let worker = Arc::clone(state);
    let built = tokio::task::spawn_blocking(move || {
        worker.with_db(|db| match build::build(db, &id, &out) {
            Ok(built) => Ok(Ok(built)),
            Err(build::BuildError::Db(e)) => Err(e),
            Err(e) => Ok(Err(e)),
        })
    })
    .await
    .map_err(|e| Refusal::new(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))??;
    Ok(built.map_err(|e| match e {
        build::BuildError::Refused(problems) => {
            let mut lines = vec![say("build-refused")];
            lines.extend(problems.iter().map(|p| p.said(crate::server::words())));
            lines.join("\n")
        }
        other => other.to_string(),
    }))
}

/// What a build wrote, said.
fn built_said(built: &build::Built) -> String {
    sentence(
        &Said::new("said-built")
            .with("name", &built.manifest.package.name)
            .with("count", built.manifest.songs.len())
            .with("path", built.path.display()),
    )
}

/// A message that went well, for `#build-result`.
fn went_well(text: &str) -> Answer {
    Ok(Html(format!("<div class=\"message ok\">{}</div>", escape(text))).into_response())
}

/// A message that did not, for `#build-result`, its lines kept.
fn went_wrong(text: &str) -> Answer {
    Ok(Html(format!(
        "<div class=\"message error\"><pre>{}</pre></div>",
        escape(text)
    ))
    .into_response())
}

pub async fn build_package(
    AxumState(state): Shared,
    UrlPath(id): UrlPath<String>,
    Form(pairs): Form<Pairs>,
) -> Answer {
    let out = out_file(&state, &pairs)?;
    match build_into(&state, id, out).await? {
        Ok(built) => went_well(&built_said(&built)),
        Err(why) => went_wrong(&why),
    }
}

/// `POST /packages/{id}/send`: the package built into the Build tab's file, then sent to the song
/// library chosen in Settings, with its code. **Built every time**, as cheap as a few MIDI files:
/// the Builder does not track whether a package changed since its last build, and a library given
/// an older file than the page shows is the mistake this would otherwise make.
///
/// **Only ever a library** (`docs/decisions/curation.md`): the address is the one Settings chose
/// after its `/discover` said `pm-library`, and it is asked again here, by its id.
pub async fn send_package(
    AxumState(state): Shared,
    UrlPath(id): UrlPath<String>,
    Form(pairs): Form<Pairs>,
) -> Answer {
    let out = out_file(&state, &pairs)?;
    let built = match build_into(&state, id, out).await? {
        Ok(built) => built,
        Err(why) => return went_wrong(&why),
    };
    let (client, chosen) = match state.reach_library().await {
        Ok(Some(reached)) => reached,
        Ok(None) => return went_wrong(&say("library-none-chosen")),
        Err(why) => return went_wrong(&sentence(&why.said())),
    };
    let bytes = tokio::fs::read(&built.path)
        .await
        .map_err(|e| Refusal::new(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let name = built.path.file_name().map_or_else(
        || "package.pmpkg".to_owned(),
        |n| n.to_string_lossy().into_owned(),
    );
    match client.upload_package(&name, bytes).await {
        Ok(report) => went_well(&sentence(
            &Said::new("said-sent-to-library")
                .with("name", &built.manifest.package.name)
                .with("library", library_name(&chosen))
                .with("url", client.base())
                .with("report", report.trim()),
        )),
        Err(why) => {
            let mut said = sentence(&why.said());
            if why.about_the_code() {
                said.push('\n');
                said.push_str(&say("library-code-again"));
            }
            went_wrong(&said)
        }
    }
}

/// What a library is called on a page: its name, else what a library that gives none is called.
fn library_name(chosen: &pm_curation::chosen::Chosen) -> String {
    if chosen.name.trim().is_empty() {
        pm_api::discover::LIBRARY_SERVICE.fallback_name.to_owned()
    } else {
        chosen.name.clone()
    }
}

// --- Scan ---------------------------------------------------------------------------------------

fn progress_panel(state: &State) -> ProgressPanel {
    let Some(p) = state.scan() else {
        return ProgressPanel {
            running: false,
            percent: 0,
            phase: String::new(),
            tally: say("scan-none-yet"),
            failed_said: None,
            stopping: false,
            error: None,
            canceled: false,
            finished: false,
            steps: Vec::new(),
            found_any: false,
        };
    };
    let step = p.step.load(Ordering::Relaxed);
    let found = p.found.load(Ordering::Relaxed);
    let to_read = p.to_read.load(Ordering::Relaxed);
    let read = p.read.load(Ordering::Relaxed);
    let failed = p.failed.load(Ordering::Relaxed);
    let running = p.running();
    let error = p.error.lock().ok().and_then(|e| e.clone());
    let canceled = !running && p.stopping() && step < scan::STEPS.len();
    let percent = if !running {
        100
    } else if step == 1 && to_read > 0 {
        u32::try_from(read * 100 / to_read).unwrap_or(100)
    } else if step > 1 {
        100
    } else {
        0
    };
    let timing = p.timing.lock().map(|t| t.1.clone()).unwrap_or_default();
    let steps = scan::STEPS
        .iter()
        .enumerate()
        .map(|(i, (_, name))| {
            let state = if i < step {
                if i < timing.len() { "done" } else { "skipped" }
            } else if i == step && running {
                "running"
            } else if running {
                "waiting"
            } else {
                "skipped"
            };
            let took = timing.get(i).map(|d| format!("{:.1} s", d.as_secs_f64()));
            (say(name), state, took)
        })
        .collect();
    ProgressPanel {
        running,
        percent,
        phase: scan::STEPS
            .get(step)
            .map_or_else(|| say("scan-finished"), |s| say(s.1)),
        tally: sentence(
            &Said::new("scan-tally")
                .with("found", found)
                .with("read", thousands(read))
                .with("total", thousands(to_read)),
        ),
        failed_said: (failed > 0)
            .then(|| sentence(&Said::new("scan-failed").with("count", thousands(failed)))),
        stopping: p.stopping(),
        error,
        canceled,
        finished: !running,
        steps,
        found_any: found > 0,
    }
}

fn thousands(n: usize) -> String {
    views::thousands(n)
}

fn failures_panel(state: &State) -> Result<FailuresPanel, Refusal> {
    Ok(FailuresPanel {
        failures: state.with_db(|db| db.failures(false))?,
        dismissed: state.with_db(|db| db.failures(true))?,
    })
}

pub async fn scan_page(AxumState(state): Shared) -> Response {
    let drawn = (|| {
        html(&ScanPage {
            chrome: state.chrome("scan"),
            running: state.scanning(),
            last_scan: state
                .with_db(Db::last_scan)?
                .map(|when| sentence(&Said::new("scan-last-run").with("when", when))),
            reads: sentence(
                &Said::new("scan-reads").with("root", state.root().unwrap_or_default().display()),
            ),
            progress: progress_panel(&state).draw()?,
            failures: failures_panel(&state)?.draw()?,
        })
    })();
    page(&state, "scan", drawn)
}

pub async fn start_scan(AxumState(state): Shared, Form(pairs): Form<Pairs>) -> Answer {
    state.start_scan(!value(&pairs, "force").is_empty())?;
    html(&progress_panel(&state))
}

pub async fn scan_progress(AxumState(state): Shared) -> Answer {
    let panel = progress_panel(&state);
    let mut response = html(&panel)?;
    if panel.finished {
        // The header's counts and the failures changed: the page is drawn again, once, since a
        // finished panel no longer polls.
        response
            .headers_mut()
            .insert("HX-Refresh", HeaderValue::from_static("true"));
    }
    Ok(response)
}

pub async fn stop_scan(AxumState(state): Shared) -> Answer {
    if let Some(p) = state.scan() {
        p.stop.store(true, Ordering::Relaxed);
    }
    html(&progress_panel(&state))
}

pub async fn remove_failures(AxumState(state): Shared, Form(pairs): Form<Pairs>) -> Answer {
    state.with_db(|db| db.dismiss_failures(value(&pairs, "status"), true))?;
    html(&failures_panel(&state)?)
}

pub async fn restore_failures(AxumState(state): Shared, Form(pairs): Form<Pairs>) -> Answer {
    state.with_db(|db| db.dismiss_failures(value(&pairs, "status"), false))?;
    html(&failures_panel(&state)?)
}

// --- Settings -----------------------------------------------------------------------------------

pub async fn settings(AxumState(state): Shared) -> Response {
    let playing = state.playing_on();
    let drawn = (|| {
        let (settings, database, out_default) = state.with_db(|db| {
            let settings = Settings::load(db)?;
            let database = workspace::find_db(db.root())
                .map(|p| p.display().to_string())
                .unwrap_or_default();
            Ok((
                settings,
                database,
                workspace::out_dir(db.root()).display().to_string(),
            ))
        })?;
        let kmbuild = state
            .with_db(pm_curation::db::import::kmbuild_offered)?
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        let sound = match (state.player.problem(), state.player.notice()) {
            (Some(problem), _) => problem.to_owned(),
            (None, Some(notice)) => notice.to_owned(),
            (None, None) => say("settings-sound-ok"),
        };
        html(&SettingsPage {
            chrome: state.chrome("settings"),
            publisher: settings.publisher,
            default_tags: settings.default_tags.join(", "),
            out_folder: settings.out_folder,
            out_default,
            kept: sentence(&Said::new("settings-kept").with("database", &database)),
            database,
            kmbuild,
            sound,
            on_app: playing.on_app,
            app_port: playing.app_port.clone(),
            app_default: crate::server::default_app_port().to_string(),
            locales: sm_locale::Locale::ALL
                .iter()
                .map(|l| Choice {
                    value: l.tag().to_owned(),
                    label: l.endonym().to_owned(),
                    selected: *l == crate::server::locale(),
                })
                .collect(),
            library: library_panel(&state, String::new(), String::new(), true, false)?,
        })
    })();
    page(&state, "settings", drawn)
}

pub async fn save_settings(AxumState(state): Shared, Form(pairs): Form<Pairs>) -> Answer {
    let settings = Settings {
        publisher: value(&pairs, "publisher").to_owned(),
        default_tags: value(&pairs, "default_tags")
            .split(',')
            .map(|t| t.trim().to_owned())
            .filter(|t| !t.is_empty())
            .collect(),
        out_folder: value(&pairs, "out_folder").to_owned(),
    };
    state.with_db(|db| {
        settings.save(db)?;
        for tag in &settings.default_tags {
            db.tag_songs(&[], tag, true)?;
        }
        Ok(())
    })?;
    said(say("said-saved"))
}

/// Imports names and favorites from a KaraokeMachine `.kmbuild`; overwriting names asks first.
pub async fn import_kmbuild(AxumState(state): Shared, Form(pairs): Form<Pairs>) -> Answer {
    let path = value(&pairs, "kmbuild").trim();
    if path.is_empty() {
        return Err(Refusal::bad(say("said-kmbuild-none")));
    }
    let lists: Vec<i64> = pairs
        .iter()
        .filter(|(k, _)| k == "list")
        .filter_map(|(_, v)| v.parse().ok())
        .collect();
    let what = pm_curation::db::import::KmImport {
        names: !value(&pairs, "names").is_empty(),
        language: !value(&pairs, "language").is_empty(),
        notes: !value(&pairs, "notes").is_empty(),
        overwrite: !value(&pairs, "overwrite").is_empty(),
        favorites: !lists.is_empty(),
        lists: Some(lists),
    };
    if !what.fields() && !what.favorites {
        return Err(Refusal::bad(say("said-kmbuild-nothing")));
    }
    if what.fields() && what.overwrite && value(&pairs, "confirmed") != "1" {
        return html(&Confirm {
            said: say("confirm-kmbuild-overwrite"),
            action: "/settings/kmbuild".to_owned(),
            include: "#kmbuild-form",
            target: "#kmbuild-result".to_owned(),
        });
    }
    let done = state.with_db(|db| db.import_kmbuild(std::path::Path::new(path), &what))?;
    let mut text = Vec::new();
    if what.fields() {
        text.push(sentence(
            &Said::new("said-kmbuild-songs")
                .with("renamed", done.renamed)
                .with("languages", done.languages)
                .with("notes", done.notes)
                .with("missing", done.songs_missing),
        ));
        if done.languages_refused > 0 {
            text.push(sentence(
                &Said::new("said-kmbuild-languages-refused").with("count", done.languages_refused),
            ));
        }
    }
    if what.favorites {
        text.push(sentence(
            &Said::new("said-kmbuild-favorites")
                .with("made", done.favorites_made)
                .with("updated", done.favorites_updated)
                .with("filed", done.filed)
                .with("missing", done.favorites_missing),
        ));
        if done.favorites_empty > 0 {
            text.push(sentence(
                &Said::new("said-kmbuild-empty").with("count", done.favorites_empty),
            ));
        }
        if !done.taken.is_empty() {
            text.push(sentence(
                &Said::new("said-kmbuild-taken").with("names", done.taken.join(", ")),
            ));
        }
        if !done.gone.is_empty() {
            text.push(sentence(
                &Said::new("said-kmbuild-gone").with("names", done.gone.join(", ")),
            ));
        }
    }
    said(text.join(" "))
}

/// KaraokeMachine's favorites in the `.kmbuild` typed, as checkboxes. Ticked: the lists imported
/// before, or, before any was, every list with a song in this folder.
pub async fn kmbuild_lists(AxumState(state): Shared, Form(pairs): Form<Pairs>) -> Answer {
    let path = value(&pairs, "kmbuild").trim();
    if path.is_empty() {
        return html(&views::KmbuildLists {
            lists: Vec::new(),
            problem: say("said-kmbuild-none"),
        });
    }
    let found = state.with_db(|db| db.kmbuild_lists(std::path::Path::new(path)));
    let lists = match found {
        Ok(lists) => lists,
        Err(refusal) => {
            return html(&views::KmbuildLists {
                lists: Vec::new(),
                problem: refusal.message,
            });
        }
    };
    let any_imported = lists.iter().any(|l| l.imported.is_some());
    let lists = lists
        .into_iter()
        .map(|l| {
            let ticked = !l.taken
                && if any_imported {
                    l.imported.is_some()
                } else {
                    l.here > 0
                };
            (l, ticked)
        })
        .collect();
    html(&views::KmbuildLists {
        lists,
        problem: String::new(),
    })
}

/// `POST /settings/play`: where the row's ▶ plays, and the port the app listens on.
///
/// Nothing is asked of the app here: it answers only while the person has turned its API on, and a
/// Settings page that said "not answering" would be saying so about an app that is simply not
/// running yet. The ▶ says it, at the moment it matters.
pub async fn save_playing(AxumState(state): Shared, Form(pairs): Form<Pairs>) -> Answer {
    let playing = pm_curation::settings::Playing {
        on_app: value(&pairs, "play_on") == "app",
        app_port: value(&pairs, "app_port").trim().to_owned(),
    };
    state.with_db(|db| playing.save(db))?;
    let answer = say("said-saved");
    // The header names where the ▶ plays, so the page draws it again.
    let mut response = said(answer)?;
    response
        .headers_mut()
        .insert("HX-Refresh", axum::http::HeaderValue::from_static("true"));
    Ok(response)
}

/// The song library panel as it stands, with what just happened: `address` in the box, and the
/// code box where the typing goes when `code_again`.
fn library_panel(
    state: &State,
    address: String,
    message: String,
    ok: bool,
    code_again: bool,
) -> Result<String, Refusal> {
    let chosen = state.chosen_library().map_or_else(String::new, |chosen| {
        sentence(
            &Said::new("settings-library-chosen")
                .with("name", library_name(&chosen))
                .with("url", &chosen.url),
        )
    });
    Ok(views::LibraryPanel {
        chosen,
        address,
        message,
        ok,
        code_again,
    }
    .draw()?)
}

/// `POST /settings/discover`: the song libraries found on the home network, each a button that
/// chooses it. The first press starts looking; the panel asks again every few seconds.
pub async fn discover_libraries(AxumState(state): Shared) -> Answer {
    let chosen = state.chosen_library();
    html(&views::DiscoveredFragment {
        libraries: views::discovered_rows(state.libraries_found(), chosen.as_ref()),
    })
}

/// `POST /settings/library`: the song library packages are sent to, picked from the list
/// (`found`, which must answer with the id it was found under, `found_id`) or typed (`address`),
/// with its code.
///
/// **Asked before it is kept, and nothing is written for one that refuses**: it must answer
/// `/discover` as a song library, never an app, and take the code. A refused code is said and the
/// code box asked for again.
pub async fn choose_library(AxumState(state): Shared, Form(pairs): Form<Pairs>) -> Answer {
    let found = value(&pairs, "found").trim();
    let typed = value(&pairs, "address").trim().to_owned();
    let url = crate::library::base_url(if found.is_empty() { &typed } else { found });
    let code = value(&pairs, "code").trim().to_owned();
    let answer = |message: String, ok: bool, code_again: bool| -> Answer {
        Ok(Html(library_panel(
            &state,
            typed.clone(),
            message,
            ok,
            code_again,
        )?)
        .into_response())
    };
    if url.is_empty() {
        return answer(say("library-say-where"), false, false);
    }
    let client = crate::library::Client::new(&url, &code);
    let discovered = match client.discover().await {
        Ok(discovered) => discovered,
        Err(why) => return answer(sentence(&why.said()), false, false),
    };
    let expected = value(&pairs, "found_id").trim();
    if !found.is_empty() && !expected.is_empty() && discovered.id != expected {
        let why = crate::library::LibraryError::AnotherLibrary { url };
        return answer(sentence(&why.said()), false, false);
    }
    if let Err(why) = client.check_code().await {
        let mut said = sentence(&why.said());
        if why.about_the_code() {
            said.push(' ');
            said.push_str(&say("library-type-the-code"));
        }
        return answer(said, false, why.about_the_code());
    }
    let chosen = pm_curation::chosen::Chosen {
        url: client.base().to_owned(),
        id: discovered.id,
        name: discovered.name,
        code,
    };
    state.with_db(|db| pm_curation::chosen::save(db, &chosen))?;
    tracing::info!(url = %chosen.url, id = %chosen.id, "song library chosen");
    answer(
        sentence(
            &Said::new("said-library-chosen")
                .with("name", library_name(&chosen))
                .with("url", &chosen.url),
        ),
        true,
        false,
    )
}

/// `POST /settings/library/forget`: send packages to no library.
pub async fn forget_library(AxumState(state): Shared) -> Answer {
    state.with_db(pm_curation::chosen::forget)?;
    Ok(Html(library_panel(
        &state,
        String::new(),
        say("said-library-forgotten"),
        true,
        false,
    )?)
    .into_response())
}

/// `POST /settings/locale`: the language of these pages, remembered for this person.
pub async fn save_locale(AxumState(state): Shared, Form(pairs): Form<Pairs>) -> Response {
    let Some(chosen) = sm_locale::Locale::parse(value(&pairs, "locale")) else {
        return StatusCode::NO_CONTENT.into_response();
    };
    state.set_locale(chosen);
    (StatusCode::OK, [("HX-Refresh", "true")]).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shown_page_goes_in_the_query() {
        let filter = Filter {
            q: "abba".to_owned(),
            offset: 900,
            ..Filter::default()
        };
        assert_eq!(shown(&filter, 200), "q=abba&offset=200");
        assert_eq!(shown(&filter, 0), "q=abba", "the first page says nothing");
    }
}
