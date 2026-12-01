//! The SQL these queries are assembled from, and the rows they come back as.
//!
//! KaraokeMachine's `km-curation::db::sql`, cut to what PianoMachine stores: the expressions for
//! what a song is called are written once, because the browse list, a package's contents and the
//! search index disagreeing about a song's name is the confusion the tool exists to remove, and
//! `song_row` reads the columns `browse_columns` names, in that order.

use rusqlite::Row;

use crate::model::SongRow;

/// The title to put in front of somebody: what a person typed, else what the file said, else the
/// file's own name. `alias` is the table prefix, such as `"s."`, or empty.
pub fn eff_title(alias: &str) -> String {
    format!("coalesce(nullif({alias}title, ''), nullif({alias}det_title, ''), {alias}stem, '')")
}

/// The artist to put in front of somebody: what a person typed, else what the file name said.
pub fn eff_artist(alias: &str) -> String {
    format!("coalesce({alias}artist, {alias}det_artist)")
}

/// Whether the title shown is only the file's name.
pub fn title_is_filename(alias: &str) -> String {
    format!("(nullif({alias}title, '') IS NULL AND nullif({alias}det_title, '') IS NULL)")
}

/// The terms every browse query carries: not merged away, not thrown away.
pub fn browsable(alias: &str) -> String {
    format!("{alias}merged_into IS NULL AND {alias}deleted_at IS NULL")
}

/// The letter a song files under: `A`–`Z`, `0`–`9`, or `#`, read off the folded `sort_title`.
pub fn title_initial(alias: &str) -> String {
    let first = format!("substr({alias}sort_title, 1, 1)");
    format!(
        "CASE WHEN {first} GLOB '[0-9]' THEN {first}
              WHEN {first} GLOB '[a-z]' THEN upper({first})
              ELSE '#' END"
    )
}

/// The half-open range of paths under a folder prefix: a range rather than `LIKE`, which reads
/// `%` and `_` in a real folder's name as wildcards and cannot use the path index.
pub fn prefix_range(prefix: &str) -> (String, String) {
    let low = prefix.to_owned();
    let mut high = low.clone();
    match high.pop().and_then(|last| char::from_u32(last as u32 + 1)) {
        Some(next) => high.push(next),
        None => high = format!("{low}\u{10FFFF}"),
    }
    (low, high)
}

/// The folder a file sits in, ending in `/`; empty at the root.
pub fn parent_folder(path: &str) -> &str {
    path.rfind('/').map_or("", |cut| &path[..=cut])
}

/// Every folder at or above `folder`, the root (`""`) included.
pub fn ancestors(folder: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut so_far = String::new();
    for segment in folder.split('/').filter(|s| !s.is_empty()) {
        so_far.push_str(segment);
        so_far.push('/');
        out.push(so_far.clone());
    }
    out
}

/// The folder containing `folder`, or `None` for the root.
pub fn parent_of(folder: &str) -> Option<String> {
    if folder.is_empty() {
        return None;
    }
    let trimmed = folder.trim_end_matches('/');
    Some(
        trimmed
            .rfind('/')
            .map_or_else(String::new, |cut| trimmed[..=cut].to_owned()),
    )
}

/// A folder's last segment: `b` for `a/b/`.
pub fn folder_name(folder: &str) -> &str {
    let trimmed = folder.trim_end_matches('/');
    trimmed
        .rfind('/')
        .map_or(trimmed, |cut| &trimmed[cut + 1..])
}

/// How many ids go into one `IN (…)`, under SQLite's 999 parameters.
pub const ID_CHUNK: usize = 500;

/// `?n, ?n+1, …` for `count` ids starting at `?first`.
pub fn holes(first: usize, count: usize) -> String {
    (first..first + count)
        .map(|i| format!("?{i}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// How many columns [`browse_columns`] names: a query adding its own starts there.
pub const BROWSE_COLUMNS: usize = 24;

/// The `SELECT` list every browse row is built from; [`song_row`] reads it.
pub fn browse_columns() -> String {
    format!(
        "s.id,
         {} AS eff_title,
         {} AS eff_artist,
         (s.title IS NOT NULL OR s.artist IS NOT NULL) AS edited,
         s.duration_ms, s.suitability, s.user_score,
         (SELECT COUNT(*) FROM song_favorites sf WHERE sf.song_id = s.id) AS favorite_count,
         s.part_count,
         s.file_count,
         (SELECT f.path FROM files f WHERE f.song_id = s.id ORDER BY f.path LIMIT 1) AS path,
         (SELECT group_concat(f.path, char(10)) FROM files f WHERE f.song_id = s.id) AS paths,
         {} AS from_filename,
         s.language,
         CASE WHEN s.duplicate_of IS NULL THEN s.version_count
              ELSE coalesce((SELECT r.version_count FROM songs r WHERE r.id = s.duplicate_of), 1)
         END AS version_count,
         (SELECT COUNT(*) FROM song_favorites sf JOIN favorites f ON f.id = sf.favorite_id
           WHERE sf.song_id = s.id AND f.temporary = 0) AS permanent_count,
         s.duplicate_of,
         (s.lyrics IS NOT NULL AND s.lyrics <> '') AS has_words,
         s.warnings,
         (s.deleted_at IS NOT NULL) AS deleted,
         substr(s.lyrics, 1, 400) AS words_head,
         (SELECT group_concat(t.tag, char(10)) FROM song_tags t WHERE t.song_id = s.id) AS tags,
         s.lyrics_suitability,
         (s.parts IS NOT NULL OR s.fixes IS NOT NULL) AS parts_edited",
        eff_title("s."),
        eff_artist("s."),
        title_is_filename("s."),
    )
}

/// A browse row, from the columns [`browse_columns`] names.
pub fn song_row(row: &Row<'_>) -> rusqlite::Result<SongRow> {
    let words_head: Option<String> = row.get(20)?;
    let mut tags: Vec<String> = row
        .get::<_, Option<String>>(21)?
        .map(|t| t.lines().map(str::to_owned).collect())
        .unwrap_or_default();
    tags.sort();
    Ok(SongRow {
        id: row.get(0)?,
        title: row.get(1)?,
        artist: row.get(2)?,
        edited: row.get::<_, i64>(3)? != 0,
        duration_ms: u32::try_from(row.get::<_, i64>(4)?).unwrap_or(0),
        suitability: row
            .get::<_, Option<i64>>(5)?
            .and_then(|v| u8::try_from(v).ok()),
        user_score: row
            .get::<_, Option<i64>>(6)?
            .and_then(|v| u8::try_from(v).ok()),
        favorite_count: row.get(7)?,
        part_count: row.get(8)?,
        file_count: row.get(9)?,
        path: row.get::<_, Option<String>>(10)?.unwrap_or_default(),
        paths: row.get::<_, Option<String>>(11)?.unwrap_or_default(),
        from_filename: row.get::<_, i64>(12)? != 0,
        language: row.get(13)?,
        version_count: row.get(14)?,
        permanent_count: row.get(15)?,
        duplicate_of: row.get(16)?,
        has_words: row.get::<_, i64>(17)? != 0,
        warnings: row.get(18)?,
        deleted: row.get::<_, i64>(19)? != 0,
        first_words: words_head.as_deref().and_then(first_line),
        tags,
        lyrics_suitability: row
            .get::<_, Option<i64>>(22)?
            .and_then(|v| u8::try_from(v).ok()),
        parts_edited: row.get::<_, i64>(23)? != 0,
    })
}

/// The first line of words worth showing: not empty, at most 60 characters.
fn first_line(words: &str) -> Option<String> {
    let line = words.lines().map(str::trim).find(|l| !l.is_empty())?;
    let mut out: String = line.chars().take(60).collect();
    if line.chars().count() > 60 {
        out.push('…');
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_and_ranges() {
        assert_eq!(parent_folder("a/b/c.mid"), "a/b/");
        assert_eq!(parent_folder("c.mid"), "");
        assert_eq!(ancestors("a/b/"), vec!["", "a/", "a/b/"]);
        assert_eq!(parent_of("a/b/"), Some("a/".to_owned()));
        assert_eq!(parent_of("a/"), Some(String::new()));
        assert_eq!(parent_of(""), None);
        assert_eq!(folder_name("a/b/"), "b");
        assert_eq!(prefix_range("a/"), ("a/".to_owned(), "a0".to_owned()));
        assert_eq!(holes(2, 3), "?2, ?3, ?4");
        assert_eq!(first_line("\n  la la\nmore"), Some("la la".to_owned()));
    }
}
