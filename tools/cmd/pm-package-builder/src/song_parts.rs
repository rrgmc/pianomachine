//! A song's parts page: a curator edits a song's parts, fixes and default transpose there, tries
//! them with test play, solo and mute, as the Spec Editor did, and sends the song to the
//! PianoMachine app to play with them. The song page only shows them, with a way here.
//!
//! Every edit is written to the database at once and answered with the parts panel drawn again,
//! problems and score worked out anew, and the suitability panel beside it swapped out of band. A
//! song playing here reloads where it was, so the edit is heard at once.

use std::sync::Arc;

use askama::Template;
use axum::Json;
use axum::extract::{Form, Path as UrlPath, State as AxumState};
use axum::response::{Html, IntoResponse, Response};
use pm_curation::build;
use pm_curation::db::edits::SongEdits;
use pm_curation::inspect::{Inspection, inspect};
use pm_curation::model::SongDetail;
use pm_curation::parts::{PartOp, apply, clock, key_name};
use pm_curation::words::Said;
use pm_pkg::{PartRecord, SelectorRecord};
use pm_song::{CHANNELS, Fix, GM_PROGRAMS, Song};
#[allow(unused_imports, reason = "askama resolves `|t` through this name")]
use sm_locale::filters;

use crate::server::{Refusal, State};
use crate::views::{Draw, RowContext, ScorePanel, said, say};

type Shared = AxumState<Arc<State>>;
type Pairs = Vec<(String, String)>;
type Answer = Result<Response, Refusal>;

/// The parts panel of the song page.
#[derive(Template)]
#[template(path = "song_parts.html")]
pub struct PartsPanel {
    /// The song.
    pub id: String,
    /// Whether a curator edited the parts.
    pub parts_edited: bool,
    /// Whether a curator edited the fixes.
    pub fixes_edited: bool,
    /// Why the last edit was refused.
    pub refused: Option<String>,
    /// Why none of the song's files reads, when none does.
    pub unreadable: Option<String>,
    /// What stops a package from taking the parts.
    pub problems: Vec<String>,
    /// The parts, in order.
    pub rows: Vec<PartRow>,
    /// Notes in no part.
    pub unassigned: usize,
    /// What each channel of the file plays.
    pub channels: Vec<ChannelLine>,
    /// The channels a part can be added for: value (0–15) and label.
    pub add_choices: Vec<(u8, String)>,
    /// The channel the Add select starts on: one with notes in no part, if any.
    pub add_first: u8,
    /// Every channel, 1–16, for a fix or a selector: value (0–15) and label.
    pub all_channels: Vec<(u8, String)>,
    /// The GM programs, by number.
    pub programs: Vec<(u8, &'static str)>,
    /// The fixes it plays with.
    pub fixes: Vec<FixLine>,
    /// The fixes the file calls for that it does not play with: their JSON and what they do.
    pub missing_fixes: Vec<(String, String)>,
    /// The default transpose.
    pub transpose: i8,
    /// How long it plays, as `m:ss`, and in milliseconds.
    pub length: String,
    /// In milliseconds.
    pub duration_ms: u64,
    /// Whether test play plays here, with solo and mute, rather than on the app.
    pub plays_here: bool,
    /// Why there is no test play here, when there is none.
    pub no_sound: Option<String>,
    /// The other versions whose parts can be copied: id, title, and how many parts.
    pub versions: Vec<(String, String, u32)>,
}

/// A part, as its row shows it.
pub struct PartRow {
    /// Its position, from 0.
    pub index: usize,
    /// Its name.
    pub name: String,
    /// Its GM program; `None` for percussion.
    pub program: Option<u8>,
    /// How many notes it takes.
    pub notes: usize,
    /// Its keys, lowest to highest, by name.
    pub keys: String,
    /// The middle of its keys, by name: where a split by key starts.
    pub middle_key: String,
    /// Its channels, 1–16.
    pub channels: String,
    /// Its tracks.
    pub tracks: String,
    /// Whether it plays the channel of the sung line.
    pub sings: bool,
    /// Its selectors.
    pub selectors: Vec<SelectorLine>,
    /// The other parts it can be merged into: position and `n. name`.
    pub others: Vec<(usize, String)>,
    /// The first channel of its selectors, where a new selector starts.
    pub first_channel: u8,
}

impl PartRow {
    /// Its instrument, by name, or drums.
    #[must_use]
    pub fn instrument(&self) -> String {
        self.program.map_or_else(
            || say("song-drums"),
            |p| GM_PROGRAMS[usize::from(p & 0x7F)].to_owned(),
        )
    }

    /// Whether it plays program `n`.
    #[must_use]
    pub fn has_program(&self, n: &u8) -> bool {
        self.program == Some(*n)
    }
}

/// A selector, as the fields that edit it show it.
pub struct SelectorLine {
    /// Its position in the part.
    pub index: usize,
    /// Its channel, 0–15.
    pub channel: u8,
    /// Its track, empty for every track.
    pub track: String,
    /// Its lowest and highest key, by name, empty for every key.
    pub low: String,
    /// The highest.
    pub high: String,
    /// From when, in seconds, empty for the whole song.
    pub from: String,
    /// Until when.
    pub to: String,
}

/// A channel and track of the file, as the inspector shows it.
pub struct ChannelLine {
    /// The channel, 1–16.
    pub channel: u8,
    /// The track.
    pub track: u16,
    /// How many notes.
    pub notes: usize,
    /// Its keys, by name.
    pub keys: String,
    /// The most notes at once.
    pub polyphony: usize,
    /// Its instruments, with when.
    pub programs: String,
    /// Where its notes go.
    pub parts: String,
    /// Whether some of its notes are in no part.
    pub loose: bool,
}

/// A fix, as its line shows it.
pub struct FixLine {
    /// Its position.
    pub index: usize,
    /// What it does.
    pub said: String,
    /// Whether the file calls for it by itself.
    pub automatic: bool,
}

/// Where test play stands, for the page's transport.
#[derive(serde::Serialize)]
pub struct TestStatus {
    /// Whether this song is the one loaded here.
    here: bool,
    /// Whether it plays.
    playing: bool,
    /// Where, in milliseconds.
    position_ms: u64,
}

/// A fix in words.
fn fix_said(fix: &Fix) -> String {
    let program = |p: u8| GM_PROGRAMS[usize::from(p & 0x7F)];
    said(&match *fix {
        Fix::IgnoreBankSelect { channel } => {
            Said::new("fix-ignore-bank").with("channel", channel + 1)
        }
        Fix::MuteChannel { channel } => Said::new("fix-mute-channel").with("channel", channel + 1),
        Fix::ForceProgram {
            channel,
            program: p,
        } => Said::new("fix-force-program")
            .with("channel", channel + 1)
            .with("program", program(p)),
        Fix::RecenterBend { channel } => {
            Said::new("fix-recenter-bend").with("channel", channel + 1)
        }
        Fix::Unknown(_) => Said::new("fix-unknown"),
    })
}

/// `a–b` by key name, or a dash.
fn keys_said(keys: Option<[u8; 2]>) -> String {
    keys.map_or_else(
        || "–".to_owned(),
        |[a, b]| format!("{}–{}", key_name(a), key_name(b)),
    )
}

/// Seconds with at most three decimals, as a field shows them.
fn seconds(ms: u64) -> String {
    let text = format!("{:.3}", ms as f64 / 1000.0);
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// A key typed as a number (60) or a name (`C4`, `F#2`, `Bb3`), or `None` when it is neither.
fn parse_key(text: &str) -> Option<u8> {
    let text = text.trim();
    if let Ok(n) = text.parse::<u8>() {
        return (n <= 127).then_some(n);
    }
    let mut chars = text.chars();
    let letter = chars.next()?.to_ascii_uppercase();
    let base: i32 = match letter {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let rest: String = chars.collect();
    let (shift, octave) = if let Some(o) = rest.strip_prefix('#') {
        (1, o)
    } else if let Some(o) = rest.strip_prefix('b') {
        (-1, o)
    } else {
        (0, rest.as_str())
    };
    let octave: i32 = octave.parse().ok()?;
    u8::try_from((octave + 1) * 12 + base + shift)
        .ok()
        .filter(|&k| k <= 127)
}

/// Seconds typed (with a point or a comma) as milliseconds.
fn parse_ms(text: &str) -> Option<u64> {
    let s: f64 = text.trim().replace(',', ".").parse().ok()?;
    (s.is_finite() && s >= 0.0).then(|| (s * 1000.0).round() as u64)
}

fn value<'a>(pairs: &'a Pairs, key: &str) -> &'a str {
    pairs
        .iter()
        .find(|(k, _)| k == key)
        .map_or("", |(_, v)| v.as_str())
}

fn number<T: std::str::FromStr>(pairs: &Pairs, key: &str) -> Result<T, Refusal> {
    value(pairs, key)
        .trim()
        .parse()
        .map_err(|_| Refusal::bad(said(&Said::new("part-refused-form"))))
}

/// The panel for song `id`, with `refused` saying why the last edit was not made.
fn panel(state: &State, id: &str, refused: Option<String>) -> Result<PartsPanel, Refusal> {
    let (detail, edits, raw) = state.with_db(|db| {
        let detail = db.song(id)?;
        let edits = db.edits(id)?;
        let raw = db.raw_song(id)?;
        Ok((detail, edits, raw))
    })?;
    let (Some(detail), Some(edits)) = (detail, edits) else {
        return Err(Refusal::not_found(said(
            &Said::new("refused-no-song").with("id", id),
        )));
    };
    let on_app = state.playing_on().on_app;
    let no_sound = if on_app {
        Some(say("parts-test-on-app"))
    } else {
        state.player.problem().map(str::to_owned)
    };
    let mut panel = PartsPanel {
        id: id.to_owned(),
        parts_edited: edits.parts_edited,
        fixes_edited: edits.fixes_edited,
        refused,
        unreadable: None,
        problems: Vec::new(),
        rows: Vec::new(),
        unassigned: 0,
        channels: Vec::new(),
        add_choices: Vec::new(),
        add_first: 0,
        all_channels: (0..CHANNELS as u8)
            .map(|c| (c, said(&Said::new("parts-channel").with("channel", c + 1))))
            .collect(),
        programs: GM_PROGRAMS
            .iter()
            .enumerate()
            .map(|(n, name)| (u8::try_from(n).unwrap_or(0), *name))
            .collect(),
        fixes: Vec::new(),
        missing_fixes: Vec::new(),
        transpose: edits.transpose,
        length: String::new(),
        duration_ms: 0,
        plays_here: no_sound.is_none(),
        no_sound,
        versions: detail
            .versions
            .iter()
            .map(|v| (v.id.clone(), v.title.clone(), v.part_count))
            .collect(),
    };
    let Some(raw) = raw else {
        panel.unreadable = Some(said(&Said::new("build-no-file")));
        return Ok(panel);
    };
    fill(&mut panel, &detail, &edits, &raw);
    Ok(panel)
}

/// Fills the panel from what the song plays with.
fn fill(panel: &mut PartsPanel, detail: &SongDetail, edits: &SongEdits, raw: &Song) {
    let seen: Inspection = inspect(
        raw,
        &edits.parts,
        &edits.fixes,
        edits.transpose,
        edits.rating,
    );
    panel.problems = seen.problems.iter().map(said).collect();
    panel.unassigned = seen.unassigned;
    panel.duration_ms = seen.duration_ms;
    panel.length = clock(seen.duration_ms / 1000 * 1000);
    let names: Vec<String> = edits
        .parts
        .iter()
        .enumerate()
        .map(|(i, p)| format!("{}. {}", i + 1, p.name))
        .collect();
    panel.rows = edits
        .parts
        .iter()
        .zip(&seen.parts)
        .enumerate()
        .map(|(i, (part, info))| PartRow {
            index: i,
            name: part.name.clone(),
            program: part.program,
            notes: info.notes,
            keys: keys_said(info.keys),
            middle_key: key_name(info.keys.map_or(60, |[a, b]| {
                u8::try_from((u16::from(a) + u16::from(b)).div_ceil(2)).unwrap_or(60)
            })),
            channels: join(info.channels.iter().map(|c| c + 1)),
            tracks: join(info.tracks.iter()),
            sings: detail
                .melody_channel
                .is_some_and(|c| part.selectors.iter().any(|s| s.channel == c)),
            selectors: part
                .selectors
                .iter()
                .enumerate()
                .map(|(j, s)| SelectorLine {
                    index: j,
                    channel: s.channel,
                    track: s.track.map(|t| t.to_string()).unwrap_or_default(),
                    low: s.keys.map(|[a, _]| key_name(a)).unwrap_or_default(),
                    high: s.keys.map(|[_, b]| key_name(b)).unwrap_or_default(),
                    from: s.time_ms.map(|[a, _]| seconds(a)).unwrap_or_default(),
                    to: s.time_ms.map(|[_, b]| seconds(b)).unwrap_or_default(),
                })
                .collect(),
            others: names
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != i)
                .map(|(j, n)| (j, n.clone()))
                .collect(),
            first_channel: part.selectors.first().map_or(0, |s| s.channel),
        })
        .collect();
    let part_name = |p: Option<usize>| {
        p.and_then(|i| names.get(i).cloned())
            .unwrap_or_else(|| say("parts-in-no-part"))
    };
    let mut loose_channels = Vec::new();
    panel.channels = seen
        .channels
        .iter()
        .map(|row| {
            let loose = row.parts.iter().any(|(p, _)| p.is_none());
            if loose && !loose_channels.contains(&row.channel) {
                loose_channels.push(row.channel);
            }
            ChannelLine {
                channel: row.channel + 1,
                track: row.track,
                notes: row.notes,
                keys: keys_said(Some(row.keys)),
                polyphony: row.polyphony,
                programs: if row.drums {
                    say("song-drums")
                } else {
                    row.programs
                        .iter()
                        .map(|&(at, p)| {
                            format!(
                                "{} ({})",
                                GM_PROGRAMS[usize::from(p & 0x7F)],
                                clock(at / 1000 * 1000)
                            )
                        })
                        .collect::<Vec<_>>()
                        .join(", ")
                },
                parts: row
                    .parts
                    .iter()
                    .map(|&(p, n)| format!("{} ({n})", part_name(p)))
                    .collect::<Vec<_>>()
                    .join(", "),
                loose,
            }
        })
        .collect();
    let mut channels: Vec<u8> = seen.channels.iter().map(|r| r.channel).collect();
    channels.dedup();
    panel.add_choices = channels
        .iter()
        .map(|&c| {
            let instrument = if raw.is_drums(c) {
                say("song-drums")
            } else {
                seen.channels
                    .iter()
                    .find(|r| r.channel == c)
                    .and_then(|r| r.programs.first())
                    .map_or_else(
                        || GM_PROGRAMS[0].to_owned(),
                        |&(_, p)| GM_PROGRAMS[usize::from(p & 0x7F)].to_owned(),
                    )
            };
            let mut label = said(
                &Said::new("parts-add-choice")
                    .with("channel", c + 1)
                    .with("instrument", instrument),
            );
            if loose_channels.contains(&c) {
                label.push_str(&say("parts-add-choice-loose"));
            }
            (c, label)
        })
        .collect();
    panel.add_first = loose_channels
        .first()
        .or(channels.first())
        .copied()
        .unwrap_or(0);
    let automatic: Vec<serde_json::Value> = seen.automatic_fixes.clone();
    panel.fixes = edits
        .fixes
        .iter()
        .enumerate()
        .map(|(i, f)| FixLine {
            index: i,
            said: fix_said(f),
            automatic: automatic.contains(&pm_pkg::fixes::to_json(f)),
        })
        .collect();
    let present: Vec<serde_json::Value> = edits.fixes.iter().map(pm_pkg::fixes::to_json).collect();
    panel.missing_fixes = automatic
        .into_iter()
        .chain(seen.suggested_fixes.iter().cloned())
        .filter(|f| !present.contains(f))
        .filter_map(|f| {
            let fix = pm_pkg::fixes::from_json(f.clone()).ok()?;
            Some((f.to_string(), fix_said(&fix)))
        })
        .collect();
}

fn join<T: ToString>(items: impl Iterator<Item = T>) -> String {
    let all: Vec<String> = items.map(|i| i.to_string()).collect();
    if all.is_empty() {
        "–".to_owned()
    } else {
        all.join(", ")
    }
}

/// The parts panel of song `id`, drawn, for its parts page.
pub fn panel_drawn(state: &State, id: &str) -> Result<String, Refusal> {
    Ok(panel(state, id, None)?.draw()?)
}

/// What the song page shows of its parts: the settings as they stand, and the way to the parts
/// page that edits them.
#[derive(Template)]
#[template(path = "song_parts_summary.html")]
pub struct PartsSummary {
    /// The parts, as the editor sees them.
    pub parts: PartsPanel,
}

/// The parts summary of song `id`, drawn, for its song page.
pub fn summary_drawn(state: &State, id: &str) -> Result<String, Refusal> {
    Ok(PartsSummary {
        parts: panel(state, id, None)?,
    }
    .draw()?)
}

/// The parts panel, and the suitability panel swapped out of band beside it.
fn answer(state: &State, id: &str, refused: Option<String>) -> Answer {
    let parts = panel(state, id, refused)?.draw()?;
    let detail = state
        .with_db(|db| db.song(id))?
        .ok_or_else(|| Refusal::not_found(id.to_owned()))?;
    let score = ScorePanel::of(&detail, row_context(state), true).draw()?;
    Ok(Html(format!("{parts}{score}")).into_response())
}

fn row_context(state: &State) -> RowContext {
    RowContext {
        playing: None,
        on_app: state.playing_on().on_app,
        ratings: crate::views::ratings(),
        languages: Vec::new(),
    }
}

/// Plays song `id` again where it was, when it is the one loaded here, with every part heard: an
/// edit may have changed which notes the solo and mute named.
fn reload(state: &State, id: &str) {
    if state.loaded().as_deref() != Some(id) || state.playing_on().on_app {
        return;
    }
    let Ok(Ok((entry, midi))) = state.with_db(|db| Ok(build::entry_of(db, id, 1))) else {
        return;
    };
    let Ok(loaded) = pm_pkg::prepare(&midi, &entry) else {
        return;
    };
    let parts = entry.parts.len();
    if state.player.load(loaded, true).is_ok() {
        let _ = state.player.mutes(vec![false; parts + 1]);
    }
}

/// Runs an edit that may be refused with a reason: the panel comes back either way, saying why
/// when it was refused.
fn edited(state: &State, id: &str, edit: impl FnOnce() -> Result<(), Refusal>) -> Answer {
    match edit() {
        Ok(()) => {
            reload(state, id);
            answer(state, id, None)
        }
        Err(refusal) if refusal.status == axum::http::StatusCode::UNPROCESSABLE_ENTITY => {
            answer(state, id, Some(refusal.message))
        }
        Err(refusal) => Err(refusal),
    }
}

/// The parts operation a form asks for.
fn op_of(pairs: &Pairs) -> Result<Vec<PartOp>, Refusal> {
    let part = || number::<usize>(pairs, "part");
    let bad = |key: &'static str| Refusal::bad(said(&Said::new(key)));
    Ok(match value(pairs, "op") {
        "split_key" => vec![PartOp::SplitKey {
            part: part()?,
            key: parse_key(value(pairs, "key")).ok_or_else(|| bad("part-refused-key-name"))?,
        }],
        "split_time" => vec![PartOp::SplitTime {
            part: part()?,
            ms: parse_ms(value(pairs, "seconds")).ok_or_else(|| bad("part-refused-seconds"))?,
        }],
        "split_track" => vec![PartOp::SplitTrack { part: part()? }],
        "merge" => vec![PartOp::Merge {
            into: number(pairs, "into")?,
            from: part()?,
        }],
        "delete" => vec![PartOp::Delete { part: part()? }],
        "up" | "down" => vec![PartOp::Move {
            part: part()?,
            up: value(pairs, "op") == "up",
        }],
        "add" => vec![PartOp::Add {
            channel: number(pairs, "channel")?,
        }],
        "part" => {
            let program = match value(pairs, "program") {
                "" => None,
                p => Some(p.parse::<u8>().map_err(|_| bad("part-refused-form"))?),
            };
            vec![
                PartOp::Rename {
                    part: part()?,
                    name: value(pairs, "name").to_owned(),
                },
                PartOp::Program {
                    part: part()?,
                    program,
                },
            ]
        }
        "selector" => {
            let optional_key = |key: &str| -> Result<Option<u8>, Refusal> {
                match value(pairs, key).trim() {
                    "" => Ok(None),
                    text => parse_key(text)
                        .map(Some)
                        .ok_or_else(|| bad("part-refused-key-name")),
                }
            };
            let optional_ms = |key: &str| -> Result<Option<u64>, Refusal> {
                match value(pairs, key).trim() {
                    "" => Ok(None),
                    text => parse_ms(text)
                        .map(Some)
                        .ok_or_else(|| bad("part-refused-seconds")),
                }
            };
            let keys = match (optional_key("low")?, optional_key("high")?) {
                (None, None) => None,
                (low, high) => Some([low.unwrap_or(0), high.unwrap_or(127)]),
            };
            let time_ms = match (optional_ms("from")?, optional_ms("to")?) {
                (None, None) => None,
                (from, to) => Some([from.unwrap_or(0), to.unwrap_or(u64::from(u32::MAX))]),
            };
            let track = match value(pairs, "track").trim() {
                "" => None,
                t => Some(t.parse::<u16>().map_err(|_| bad("part-refused-track"))?),
            };
            vec![PartOp::SetSelector {
                part: part()?,
                index: number(pairs, "index")?,
                selector: SelectorRecord {
                    channel: number(pairs, "channel")?,
                    track,
                    keys,
                    time_ms,
                },
            }]
        }
        "add_selector" => vec![PartOp::AddSelector {
            part: part()?,
            channel: number(pairs, "channel")?,
        }],
        "remove_selector" => vec![PartOp::RemoveSelector {
            part: part()?,
            index: number(pairs, "index")?,
        }],
        "resuggest" => vec![PartOp::Resuggest],
        _ => return Err(bad("part-refused-form")),
    })
}

/// `POST /songs/{id}/parts`: an operation on the song's parts.
pub async fn parts(
    AxumState(state): Shared,
    UrlPath(id): UrlPath<String>,
    Form(pairs): Form<Pairs>,
) -> Answer {
    edited(&state, &id, || {
        let ops = op_of(&pairs)?;
        state.with_db(|db| {
            let refused = |s: Said| pm_curation::db::DbError::Refused(s);
            let edits = db
                .edits(&id)?
                .ok_or_else(|| refused(Said::new("refused-no-song").with("id", &id)))?;
            let raw = db
                .raw_song(&id)?
                .ok_or_else(|| refused(Said::new("build-no-file")))?;
            let song = pm_curation::inspect::fixed(&raw, &edits.fixes);
            let mut parts: Vec<PartRecord> = edits.parts;
            for op in &ops {
                apply(&mut parts, &song, op, crate::server::words()).map_err(refused)?;
            }
            db.set_parts(&id, Some(&parts))
        })
    })
}

/// `POST /songs/{id}/parts/suggestion`: the suggested parts and the automatic fixes back.
pub async fn back_to_suggestion(AxumState(state): Shared, UrlPath(id): UrlPath<String>) -> Answer {
    edited(&state, &id, || {
        state.with_db(|db| db.back_to_suggestion(&id))
    })
}

/// `POST /songs/{id}/parts/copy`: the parts and fixes of another version of the song.
pub async fn copy_parts(
    AxumState(state): Shared,
    UrlPath(id): UrlPath<String>,
    Form(pairs): Form<Pairs>,
) -> Answer {
    let from = value(&pairs, "from").to_owned();
    edited(&state, &id, || {
        state.with_db(|db| db.copy_parts(&from, &id))
    })
}

/// `POST /songs/{id}/fixes`: a fix added or removed.
pub async fn fixes(
    AxumState(state): Shared,
    UrlPath(id): UrlPath<String>,
    Form(pairs): Form<Pairs>,
) -> Answer {
    edited(&state, &id, || {
        let bad = |key: &'static str| Refusal::bad(said(&Said::new(key)));
        let fix = match value(&pairs, "op") {
            "add" => {
                let channel: u8 = number(&pairs, "channel")?;
                if usize::from(channel) >= CHANNELS {
                    return Err(bad("part-refused-channel"));
                }
                Some(match value(&pairs, "kind") {
                    "mute_channel" => Fix::MuteChannel { channel },
                    "ignore_bank_select" => Fix::IgnoreBankSelect { channel },
                    "recentre_bend" => Fix::RecenterBend { channel },
                    "force_program" => Fix::ForceProgram {
                        channel,
                        program: number::<u8>(&pairs, "program")? & 0x7F,
                    },
                    _ => return Err(bad("part-refused-form")),
                })
            }
            "add_json" => Some(
                serde_json::from_str(value(&pairs, "fix"))
                    .ok()
                    .and_then(|v| pm_pkg::fixes::from_json(v).ok())
                    .ok_or_else(|| bad("part-refused-form"))?,
            ),
            "remove" => None,
            _ => return Err(bad("part-refused-form")),
        };
        let remove = (value(&pairs, "op") == "remove")
            .then(|| number::<usize>(&pairs, "index"))
            .transpose()?;
        state.with_db(|db| {
            let mut fixes = db
                .edits(&id)?
                .ok_or_else(|| {
                    pm_curation::db::DbError::Refused(Said::new("refused-no-song").with("id", &id))
                })?
                .fixes;
            if let Some(fix) = fix
                && !fixes.contains(&fix)
            {
                fixes.push(fix);
            }
            if let Some(i) = remove
                && i < fixes.len()
            {
                fixes.remove(i);
            }
            db.set_fixes(&id, Some(&fixes))
        })
    })
}

/// `POST /songs/{id}/transpose`: the default transpose.
pub async fn transpose(
    AxumState(state): Shared,
    UrlPath(id): UrlPath<String>,
    Form(pairs): Form<Pairs>,
) -> Answer {
    edited(&state, &id, || {
        let semitones = match value(&pairs, "semitones").trim() {
            "" => None,
            n => Some(
                n.trim_start_matches('+')
                    .parse::<i8>()
                    .map_err(|_| Refusal::bad(said(&Said::new("part-refused-transpose"))))?,
            ),
        };
        state.with_db(|db| db.set_transpose(&id, semitones))
    })
}

/// `GET /songs/{id}/test`: where test play stands.
pub async fn test_status(AxumState(state): Shared, UrlPath(id): UrlPath<String>) -> Response {
    let (position_us, playing) = state.player.status();
    let here = state.loaded().as_deref() == Some(id.as_str());
    Json(TestStatus {
        here,
        playing: here && playing,
        position_ms: if here { position_us / 1000 } else { 0 },
    })
    .into_response()
}

/// `POST /songs/{id}/test`: play, pause, seek or set the mutes of the song's test play here.
pub async fn test(
    AxumState(state): Shared,
    UrlPath(id): UrlPath<String>,
    Form(pairs): Form<Pairs>,
) -> Answer {
    if state.playing_on().on_app {
        return Err(Refusal::bad(say("parts-test-on-app")));
    }
    let failed = |e: String| Refusal::bad(said(&Said::new("said-cannot-play").with("reason", e)));
    let here = state.loaded().as_deref() == Some(id.as_str());
    let action = value(&pairs, "action");
    if !here && matches!(action, "play" | "seek") {
        let (entry, midi) = state
            .with_db(|db| Ok(build::entry_of(db, &id, 1)))?
            .map_err(|s| failed(said(&s)))?;
        let loaded = pm_pkg::prepare(&midi, &entry).map_err(|e| failed(e.to_string()))?;
        state.player.load(loaded, false).map_err(failed)?;
        state.set_loaded(Some(id.clone()));
    }
    match action {
        "play" => {
            state.player.play().map_err(failed)?;
            state.set_playing(Some(id.clone()));
        }
        "pause" => {
            if here {
                state.player.pause().map_err(failed)?;
                state.set_playing(None);
            }
        }
        "seek" => {
            let ms: u64 = number(&pairs, "ms")?;
            state.player.seek(ms.saturating_mul(1000)).map_err(failed)?;
        }
        "mutes" => {
            if here {
                let muted = value(&pairs, "muted")
                    .split(',')
                    .filter(|m| !m.is_empty())
                    .map(|m| m == "1")
                    .collect();
                state.player.mutes(muted).map_err(failed)?;
            }
        }
        _ => return Err(Refusal::bad(said(&Said::new("part-refused-form")))),
    }
    // The player's thread copies where it is every 30 ms: answer once it has taken the order.
    tokio::time::sleep(std::time::Duration::from_millis(60)).await;
    Ok(test_status(AxumState(state), UrlPath(id)).await)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_typed_by_number_or_by_name() {
        assert_eq!(parse_key("60"), Some(60));
        assert_eq!(parse_key("C4"), Some(60));
        assert_eq!(parse_key("c#4"), Some(61));
        assert_eq!(parse_key("Bb3"), Some(58));
        assert_eq!(parse_key("C-1"), Some(0));
        assert_eq!(parse_key("G9"), Some(127));
        assert_eq!(parse_key("A9"), None);
        assert_eq!(parse_key("H2"), None);
        assert_eq!(parse_key("128"), None);
        for key in 0..=127 {
            assert_eq!(parse_key(&key_name(key)), Some(key), "{}", key_name(key));
        }
    }

    #[test]
    fn seconds_are_typed_with_a_point_or_a_comma() {
        assert_eq!(parse_ms("12.5"), Some(12_500));
        assert_eq!(parse_ms("12,5"), Some(12_500));
        assert_eq!(parse_ms("-1"), None);
        assert_eq!(seconds(12_500), "12.5");
        assert_eq!(seconds(12_000), "12");
    }
}
