//! The browse filter: the Songs page's filter bar, as SQL.
//!
//! KaraokeMachine's `Filter` and `FilterQuery` in one: every field is kept as the form sends it, so
//! the page draws the bar back from the same struct it filtered with, and [`Filter::to_sql`] turns
//! it into a `WHERE` and an `ORDER BY`. A value it does not know narrows nothing.

use pm_song::ChordRating;
use rusqlite::types::Value;

use super::sql;

/// How many rows a page of the browse list holds.
pub const PAGE_SIZE: usize = 100;

/// The share of a song, in percent, its piano rolls must name chords over for `chords=shown`:
/// most karaoke arrangements hold a part that comps, and half of a sample of 200 named chords over
/// 93% of the song, so less picks out little.
pub const CHORDS_SHOWN: u8 = 90;
/// The agreement with the chart, in percent, `chords=agrees` asks for.
pub const CHORDS_AGREE: u8 = 70;
/// Under this share of a song, in percent, `chords=few` takes it.
pub const CHORDS_FEW: u8 = 50;

/// What the filter bar asked for. Every field is the form's own text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filter {
    /// Words in the title or artist.
    pub q: String,
    /// Only this artist, exactly (accents and case folded).
    pub artist: String,
    /// `title` (default), `artist`, `suitability`, `lyrics_suitability`, `user_score`, `duration`,
    /// `copies`, `parts`, `language`, `updated`, `added`, `chords`.
    pub sort: String,
    /// `A`–`Z`, or `#` for everything else; empty for all.
    pub initial: String,
    /// `8+`, `5-7`, `0-4` or `unset`.
    pub suitability: String,
    /// The lyrics suitability: `8+`, `5-7`, `0-4` or `unset`.
    pub lyrics_suitability: String,
    /// `set`, `unset`, or a number: at least that.
    pub user_score: String,
    /// A favorite's id.
    pub favorite: String,
    /// `in` any favorite, `filed` in one that is not a working list, `out` of all, `unfiled`.
    pub favorited: String,
    /// `1`, `2+`, `2-10`, `10+` files.
    pub copies: String,
    /// `1d`, `7d`, `30d` (found within), `30d+` (found before).
    pub added: String,
    /// `all` to list every version of a group rather than its best.
    pub versions: String,
    /// Only songs in no package.
    pub unpackaged: bool,
    /// Only songs thrown away.
    pub deleted: bool,
    /// Only songs with a file under this folder (relative, ending in `/`).
    pub folder: String,
    /// A language tag, `set` or `unset`.
    pub language: String,
    /// Tags every song must carry, comma-separated.
    pub tags: String,
    /// `1`, `2-4` or `5+` parts.
    pub parts: String,
    /// `edited` for songs whose parts or fixes a curator edited, `suggested` for the rest.
    pub curated: String,
    /// `yes` with words, `no` without, `backing` with words no part plays (the `no_melody`
    /// warning).
    pub words: String,
    /// `shown` for songs whose piano rolls would name chords over at least [`CHORDS_SHOWN`]% of
    /// the song, `chart` for songs whose file carries chord marks, `agrees` for those whose
    /// detected chords agree with the chart [`CHORDS_AGREE`]% or more, `few` for songs the rolls
    /// would name chords over under [`CHORDS_FEW`]% of, `good` and `poor` for songs whose chords,
    /// detected over all their parts, are mostly right or often wrong ([`pm_song::ChordRating`]).
    pub chords: String,
    /// Show each row's file name.
    pub filename: bool,
    /// Show each row's first words.
    pub firstwords: bool,
    /// Show each row's warnings.
    pub warnings: bool,
    /// Where the page starts.
    pub offset: usize,
}

/// A page of rows and how many match in all.
#[derive(Debug, Clone, Default)]
pub struct Page<T> {
    /// The rows.
    pub rows: Vec<T>,
    /// How many match.
    pub total: usize,
    /// Where this page starts.
    pub offset: usize,
}

impl Filter {
    /// Reads a filter from the pairs of a query string or a form body. Keys it does not know are
    /// ignored, so a body carrying other fields beside the bar's reads the same.
    pub fn from_pairs<'a>(pairs: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        let mut f = Self::default();
        let mut add_tags = Vec::new();
        for (key, value) in pairs {
            let v = value.trim().to_owned();
            match key {
                "q" => f.q = v,
                "artist" => f.artist = v,
                "sort" => f.sort = v,
                "initial" => f.initial = v,
                "suitability" => f.suitability = v,
                "lyrics_suitability" => f.lyrics_suitability = v,
                "user_score" => f.user_score = v,
                "favorite" => f.favorite = v,
                "favorited" => f.favorited = v,
                "copies" => f.copies = v,
                "added" => f.added = v,
                "versions" => f.versions = v,
                "unpackaged" => f.unpackaged = !v.is_empty(),
                "deleted" => f.deleted = !v.is_empty(),
                "folder" => f.folder = v,
                "language" => f.language = v,
                "tags" => f.tags = v,
                "add_tag" if !v.is_empty() => add_tags.push(v),
                "parts" => f.parts = v,
                "curated" => f.curated = v,
                "words" => f.words = v,
                "chords" => f.chords = v,
                "filename" => f.filename = !v.is_empty(),
                "firstwords" => f.firstwords = !v.is_empty(),
                "warnings" => f.warnings = !v.is_empty(),
                "offset" => f.offset = v.parse().unwrap_or(0),
                _ => {}
            }
        }
        if !add_tags.is_empty() {
            let mut tags = f.tag_list();
            for tag in add_tags {
                if !tags.contains(&tag) {
                    tags.push(tag);
                }
            }
            f.tags = tags.join(",");
        }
        f
    }

    /// The tags asked for.
    pub fn tag_list(&self) -> Vec<String> {
        self.tags
            .split(',')
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
            .collect()
    }

    /// The filter as a query string, without its offset unless `with_offset`.
    pub fn query_string(&self, with_offset: bool) -> String {
        let mut pairs: Vec<(&str, String)> = Vec::new();
        let mut text = |key: &'static str, value: &str| {
            if !value.is_empty() {
                pairs.push((key, value.to_owned()));
            }
        };
        text("q", &self.q);
        text("artist", &self.artist);
        text("sort", &self.sort);
        text("initial", &self.initial);
        text("suitability", &self.suitability);
        text("lyrics_suitability", &self.lyrics_suitability);
        text("user_score", &self.user_score);
        text("favorite", &self.favorite);
        text("favorited", &self.favorited);
        text("copies", &self.copies);
        text("added", &self.added);
        text("versions", &self.versions);
        text("folder", &self.folder);
        text("language", &self.language);
        text("tags", &self.tags);
        text("parts", &self.parts);
        text("curated", &self.curated);
        text("words", &self.words);
        text("chords", &self.chords);
        for (key, on) in [
            ("unpackaged", self.unpackaged),
            ("deleted", self.deleted),
            ("filename", self.filename),
            ("firstwords", self.firstwords),
            ("warnings", self.warnings),
        ] {
            if on {
                pairs.push((key, "1".to_owned()));
            }
        }
        if with_offset && self.offset > 0 {
            pairs.push(("offset", self.offset.to_string()));
        }
        pairs
            .iter()
            .map(|(k, v)| format!("{k}={}", encode(v)))
            .collect::<Vec<_>>()
            .join("&")
    }

    /// Whether anything narrows the list (the view boxes and the sort do not).
    pub fn narrows(&self) -> bool {
        let view = Self {
            sort: self.sort.clone(),
            filename: self.filename,
            firstwords: self.firstwords,
            warnings: self.warnings,
            offset: self.offset,
            ..Self::default()
        };
        *self != view
    }

    /// The `WHERE` clause (over `songs s`) and its bindings.
    pub fn to_sql(&self) -> (String, Vec<Value>) {
        let mut clauses: Vec<String> = Vec::new();
        let mut values: Vec<Value> = Vec::new();
        let bind = |values: &mut Vec<Value>, v: Value| {
            values.push(v);
            format!("?{}", values.len())
        };

        if self.deleted {
            clauses.push("s.merged_into IS NULL AND s.deleted_at IS NOT NULL".to_owned());
        } else {
            clauses.push(sql::browsable("s."));
        }
        if self.versions != "all" && self.favorite.is_empty() {
            clauses.push("s.duplicate_of IS NULL".to_owned());
        }
        if let Some(fts) = fts_query(&self.q) {
            let hole = bind(&mut values, Value::Text(fts));
            clauses.push(format!(
                "s.rowid IN (SELECT rowid FROM songs_fts WHERE songs_fts MATCH {hole})"
            ));
        }
        if !self.artist.is_empty() {
            let hole = bind(&mut values, Value::Text(pm_pkg::fold(&self.artist)));
            clauses.push(format!("s.sort_artist = {hole}"));
        }
        match self.initial.as_str() {
            "" => {}
            "#" => clauses.push("NOT (substr(s.sort_title, 1, 1) GLOB '[a-z]')".to_owned()),
            letter => {
                let hole = bind(&mut values, Value::Text(letter.to_lowercase()));
                clauses.push(format!("substr(s.sort_title, 1, 1) = {hole}"));
            }
        }
        for (column, band) in [
            ("s.suitability", &self.suitability),
            ("s.lyrics_suitability", &self.lyrics_suitability),
        ] {
            match band.as_str() {
                "8+" => clauses.push(format!("{column} >= 8")),
                "5-7" => clauses.push(format!("{column} BETWEEN 5 AND 7")),
                "0-4" => clauses.push(format!("{column} <= 4")),
                "unset" => clauses.push(format!("{column} IS NULL")),
                _ => {}
            }
        }
        match self.user_score.as_str() {
            "" => {}
            "set" => clauses.push("s.user_score IS NOT NULL".to_owned()),
            "unset" => clauses.push("s.user_score IS NULL".to_owned()),
            n => {
                if let Ok(n) = n.parse::<i64>() {
                    let hole = bind(&mut values, Value::Integer(n));
                    clauses.push(format!("s.user_score >= {hole}"));
                }
            }
        }
        if let Ok(id) = self.favorite.parse::<i64>() {
            let hole = bind(&mut values, Value::Integer(id));
            clauses.push(format!(
                "s.id IN (SELECT song_id FROM song_favorites WHERE favorite_id = {hole})"
            ));
        }
        let in_any = "EXISTS (SELECT 1 FROM song_favorites sf WHERE sf.song_id = s.id)";
        let in_filed =
            "EXISTS (SELECT 1 FROM song_favorites sf JOIN favorites f ON f.id = sf.favorite_id
                         WHERE sf.song_id = s.id AND f.temporary = 0)";
        match self.favorited.as_str() {
            "in" => clauses.push(in_any.to_owned()),
            "filed" => clauses.push(in_filed.to_owned()),
            "out" => clauses.push(format!("NOT {in_any}")),
            "unfiled" => clauses.push(format!("NOT {in_filed}")),
            _ => {}
        }
        match self.copies.as_str() {
            "1" => clauses.push("s.file_count <= 1".to_owned()),
            "2+" => clauses.push("s.file_count >= 2".to_owned()),
            "2-10" => clauses.push("s.file_count BETWEEN 2 AND 10".to_owned()),
            "10+" => clauses.push("s.file_count > 10".to_owned()),
            _ => {}
        }
        let since = |days: u32| format!("strftime('%Y-%m-%dT%H:%M:%SZ', 'now', '-{days} days')");
        match self.added.as_str() {
            "1d" => clauses.push(format!("s.first_seen >= {}", since(1))),
            "7d" => clauses.push(format!("s.first_seen >= {}", since(7))),
            "30d" => clauses.push(format!("s.first_seen >= {}", since(30))),
            "30d+" => clauses.push(format!("s.first_seen < {}", since(30))),
            _ => {}
        }
        if self.unpackaged {
            clauses.push("s.id NOT IN (SELECT song_id FROM package_songs)".to_owned());
        }
        if !self.folder.is_empty() {
            let (low, high) = sql::prefix_range(&self.folder);
            let low = bind(&mut values, Value::Text(low));
            let high = bind(&mut values, Value::Text(high));
            clauses.push(format!(
                "EXISTS (SELECT 1 FROM files f WHERE f.song_id = s.id AND f.path >= {low} AND f.path < {high})"
            ));
        }
        match self.language.as_str() {
            "" => {}
            "set" => clauses.push("nullif(s.language, '') IS NOT NULL".to_owned()),
            "unset" => clauses.push("nullif(s.language, '') IS NULL".to_owned()),
            tag => {
                let hole = bind(&mut values, Value::Text(tag.to_owned()));
                clauses.push(format!("s.language = {hole}"));
            }
        }
        for tag in self.tag_list() {
            let hole = bind(&mut values, Value::Text(tag));
            clauses.push(format!(
                "EXISTS (SELECT 1 FROM song_tags t WHERE t.song_id = s.id AND t.tag = {hole})"
            ));
        }
        match self.parts.as_str() {
            "1" => clauses.push("s.part_count <= 1".to_owned()),
            "2-4" => clauses.push("s.part_count BETWEEN 2 AND 4".to_owned()),
            "5+" => clauses.push("s.part_count >= 5".to_owned()),
            _ => {}
        }
        match self.curated.as_str() {
            "edited" => clauses.push("(s.parts IS NOT NULL OR s.fixes IS NOT NULL)".to_owned()),
            "suggested" => clauses.push("(s.parts IS NULL AND s.fixes IS NULL)".to_owned()),
            _ => {}
        }
        match self.words.as_str() {
            "yes" => clauses.push("(s.lyrics IS NOT NULL AND s.lyrics <> '')".to_owned()),
            "no" => clauses.push("(s.lyrics IS NULL OR s.lyrics = '')".to_owned()),
            "backing" => clauses.push("s.lyrics_warnings LIKE '%\"no_melody\"%'".to_owned()),
            _ => {}
        }
        match self.chords.as_str() {
            "shown" => clauses.push(format!("s.chord_coverage >= {CHORDS_SHOWN}")),
            "chart" => clauses.push("s.chord_marks > 0".to_owned()),
            "agrees" => clauses.push(format!("s.chord_agreement >= {CHORDS_AGREE}")),
            "few" => clauses.push(format!("s.chord_coverage < {CHORDS_FEW}")),
            "good" => clauses.push(format!("s.chord_confidence >= {}", ChordRating::GOOD)),
            "poor" => clauses.push(format!("s.chord_confidence < {}", ChordRating::FAIR)),
            _ => {}
        }
        (clauses.join(" AND "), values)
    }

    /// The `ORDER BY` for the sort asked for, ending on the id so a page is stable.
    pub fn order_by(&self) -> &'static str {
        match self.sort.as_str() {
            "artist" => "s.sort_artist IS NULL, s.sort_artist, s.sort_title, s.id",
            "suitability" => "s.suitability IS NULL, s.suitability DESC, s.sort_title, s.id",
            "lyrics_suitability" => {
                "s.lyrics_suitability IS NULL, s.lyrics_suitability DESC, s.sort_title, s.id"
            }
            "user_score" => "s.user_score IS NULL, s.user_score DESC, s.sort_title, s.id",
            "duration" => "s.duration_ms DESC, s.sort_title, s.id",
            "copies" => "s.file_count DESC, s.sort_title, s.id",
            "parts" => "s.part_count DESC, s.sort_title, s.id",
            "language" => "nullif(s.language, '') IS NULL, s.language, s.sort_title, s.id",
            "updated" => "s.updated_at IS NULL, s.updated_at DESC, s.sort_title, s.id",
            "added" => "s.first_seen DESC, s.sort_title, s.id",
            "chords" => "s.chord_coverage IS NULL, s.chord_coverage DESC, s.sort_title, s.id",
            _ => "s.sort_title, s.sort_artist, s.id",
        }
    }
}

/// Typed words as an FTS5 query: every word must start a word of the title or artist.
fn fts_query(q: &str) -> Option<String> {
    let words: Vec<String> = q
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| format!("\"{w}\"*"))
        .collect();
    (!words.is_empty()).then(|| words.join(" "))
}

/// Percent-encodes a query value.
pub fn encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(char::from(byte));
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_and_writes_the_query() {
        let f = Filter::from_pairs([
            ("q", "Águas de"),
            ("sort", "suitability"),
            ("tags", "rock"),
            ("add_tag", "slow"),
            ("unpackaged", "1"),
            ("offset", "200"),
            ("nobody", "x"),
        ]);
        assert_eq!(f.q, "Águas de");
        assert_eq!(f.tag_list(), vec!["rock", "slow"]);
        assert!(f.unpackaged && f.narrows());
        assert_eq!(
            f.query_string(true),
            "q=%C3%81guas%20de&sort=suitability&tags=rock%2Cslow&unpackaged=1&offset=200"
        );
        assert!(!Filter::from_pairs([("sort", "artist"), ("filename", "1")]).narrows());
        assert_eq!(
            fts_query("rock & roll"),
            Some("\"rock\"* \"roll\"*".to_owned())
        );
    }
}
