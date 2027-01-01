-- The curation database, `pm-package-builder.pmbuild`, in the root folder it curates.
--
-- KaraokeMachine's `km-curation` schema with the same table and column names wherever the two
-- products mean the same thing, so code can move between them. What PianoMachine scores (how well
-- a song's instruments separate into parts) is the suitability; KaraokeMachine's lyric and sync
-- columns are kept apart from it, as the lyrics suitability.
-- Applied on every open: every statement is idempotent.

PRAGMA foreign_keys = ON;

-- One row per file found under the root. `path` is relative to the root, `/`-separated.
CREATE TABLE IF NOT EXISTS files (
    id           INTEGER PRIMARY KEY,
    path         TEXT    NOT NULL UNIQUE,
    size         INTEGER NOT NULL,
    mtime        INTEGER NOT NULL,
    content_hash TEXT,
    song_id      TEXT    REFERENCES songs(id) ON DELETE SET NULL,
    -- `ok`, or why it could not be read: `unreadable`, `not_midi`, `no_notes`.
    scan_status  TEXT    NOT NULL,
    scan_error   TEXT,
    scanned_at   TEXT    NOT NULL,
    analysis_revision INTEGER
);
CREATE TABLE IF NOT EXISTS dismissed_failures (
    file_id      INTEGER PRIMARY KEY REFERENCES files(id) ON DELETE CASCADE,
    scan_status  TEXT    NOT NULL,
    dismissed_at TEXT    NOT NULL
);
CREATE INDEX IF NOT EXISTS files_song   ON files(song_id);
CREATE INDEX IF NOT EXISTS files_hash   ON files(content_hash);
CREATE INDEX IF NOT EXISTS files_status ON files(scan_status);
CREATE INDEX IF NOT EXISTS files_song_path ON files(song_id, path);

-- One row per distinct song: its id is the SHA-256 of its bytes, so identical files are one song.
-- `det_*` is what the scan found, the bare names are what a person decided.
CREATE TABLE IF NOT EXISTS songs (
    id                  TEXT PRIMARY KEY,
    kind                TEXT    NOT NULL DEFAULT 'midi',
    det_title           TEXT,
    det_artist          TEXT,
    stem                TEXT,
    title               TEXT,
    artist              TEXT,
    language            TEXT,
    default_transpose   INTEGER,
    -- The fixes that apply themselves, as the manifest writes them (JSON array).
    det_fixes           TEXT    NOT NULL DEFAULT '[]',
    duration_ms         INTEGER NOT NULL,
    note_count          INTEGER,
    channel_count       INTEGER,
    line_count          INTEGER,
    -- The suggested parts, as the manifest writes them (JSON array).
    det_parts           TEXT    NOT NULL DEFAULT '[]',
    -- The parts and the fixes a curator gave it on its page, in the same shapes; NULL is the
    -- suggestion, `det_parts` and `det_fixes`.
    parts               TEXT,
    fixes               TEXT,
    -- How many parts it has: the curator's, else the suggested.
    part_count          INTEGER NOT NULL DEFAULT 0,
    -- The suitability, 0-10, and its components, 0-2 each.
    suitability             INTEGER,
    suitability_arrangement INTEGER,
    suitability_channels    INTEGER,
    suitability_selectors   INTEGER,
    suitability_range       INTEGER,
    warnings            TEXT    NOT NULL DEFAULT '[]',
    -- How well its words serve singing along, 0-10, KaraokeMachine's lyrics (0-3) and sync (0-3)
    -- components, and what is wrong with them. Apart from the suitability, which it never moves.
    lyrics_suitability  INTEGER,
    suitability_lyrics  INTEGER,
    suitability_sync    INTEGER,
    lyrics_warnings     TEXT    NOT NULL DEFAULT '[]',
    -- The channel that plays the sung line, 0-based, KaraokeMachine's detection and its columns:
    -- NULL when it abstained, and `melody_abstained` then says why. Shown, never scored.
    melody_channel      INTEGER,
    melody_confidence   REAL,
    melody_abstained    TEXT,
    -- The signals that found it, a JSON array.
    melody_signals      TEXT    NOT NULL DEFAULT '[]',
    -- Chords, for picking songs whose chords show well on the piano rolls; shown, never scored.
    -- How many chord marks the file carries; how much of the song, in percent, the suggested part
    -- naming chords longest names them; and, with a chart, how far that part's chords agree with
    -- it, in percent (NULL without one, or with too little to compare).
    chord_marks         INTEGER,
    chord_coverage      INTEGER,
    chord_agreement     INTEGER,
    -- How far the chords detected over all the parts can be believed, in percent.
    chord_confidence    INTEGER,
    analysis_revision   INTEGER,
    -- The curator's rating, 0-10: the suitability's fifth component.
    user_score          INTEGER,
    notes               TEXT,
    lyrics              TEXT,
    merged_into         TEXT    REFERENCES songs(id) ON DELETE SET NULL,
    -- Near-identical files share a fingerprint; all but the best are `duplicate_of` it.
    fingerprint         TEXT,
    duplicate_of        TEXT    REFERENCES songs(id) ON DELETE SET NULL,
    version_count       INTEGER NOT NULL DEFAULT 1,
    file_count          INTEGER NOT NULL DEFAULT 0,
    sort_title          TEXT,
    sort_artist         TEXT,
    first_seen          TEXT    NOT NULL,
    last_scanned        TEXT    NOT NULL,
    updated_at          TEXT,
    deleted_at          TEXT
);
CREATE INDEX IF NOT EXISTS songs_suitability ON songs(suitability);
CREATE INDEX IF NOT EXISTS songs_lyrics_suitability ON songs(lyrics_suitability);
CREATE INDEX IF NOT EXISTS songs_user_score ON songs(user_score);
CREATE INDEX IF NOT EXISTS songs_duration   ON songs(duration_ms);
CREATE INDEX IF NOT EXISTS songs_chord_coverage ON songs(chord_coverage);
CREATE INDEX IF NOT EXISTS songs_fingerprint ON songs(fingerprint);
CREATE INDEX IF NOT EXISTS songs_duplicate_of ON songs(duplicate_of);
CREATE INDEX IF NOT EXISTS songs_file_count ON songs(file_count);
CREATE INDEX IF NOT EXISTS songs_sort_title ON songs(sort_title);
CREATE INDEX IF NOT EXISTS songs_countable
    ON songs(merged_into, duplicate_of) WHERE deleted_at IS NULL;

DROP TRIGGER IF EXISTS files_count_insert;
DROP TRIGGER IF EXISTS files_count_delete;
DROP TRIGGER IF EXISTS files_count_update;
CREATE TRIGGER files_count_insert AFTER INSERT ON files BEGIN
    UPDATE songs SET file_count = file_count + 1 WHERE id = new.song_id;
END;
CREATE TRIGGER files_count_delete AFTER DELETE ON files BEGIN
    UPDATE songs SET file_count = file_count - 1 WHERE id = old.song_id;
END;
CREATE TRIGGER files_count_update AFTER UPDATE OF song_id ON files
WHEN old.song_id IS NOT new.song_id BEGIN
    UPDATE songs SET file_count = file_count - 1 WHERE id = old.song_id;
    UPDATE songs SET file_count = file_count + 1 WHERE id = new.song_id;
END;

-- The title search.
CREATE VIRTUAL TABLE IF NOT EXISTS songs_fts USING fts5(
    title,
    artist,
    tokenize='unicode61 remove_diacritics 2'
);
DROP TRIGGER IF EXISTS songs_fts_insert;
DROP TRIGGER IF EXISTS songs_fts_delete;
DROP TRIGGER IF EXISTS songs_fts_update;
CREATE TRIGGER songs_fts_insert AFTER INSERT ON songs BEGIN
    INSERT INTO songs_fts(rowid, title, artist)
        VALUES (new.rowid, coalesce(nullif(new.title, ''), nullif(new.det_title, ''), new.stem, ''),
                           coalesce(new.artist, new.det_artist, ''));
END;
CREATE TRIGGER songs_fts_delete AFTER DELETE ON songs BEGIN
    DELETE FROM songs_fts WHERE rowid = old.rowid;
END;
CREATE TRIGGER songs_fts_update
AFTER UPDATE OF title, det_title, stem, artist, det_artist ON songs
BEGIN
    DELETE FROM songs_fts WHERE rowid = old.rowid;
    INSERT INTO songs_fts(rowid, title, artist)
        VALUES (new.rowid, coalesce(nullif(new.title, ''), nullif(new.det_title, ''), new.stem, ''),
                           coalesce(new.artist, new.det_artist, ''));
    UPDATE songs SET sort_title = NULL, sort_artist = NULL WHERE id = new.id;
END;

-- The lyric search.
CREATE VIRTUAL TABLE IF NOT EXISTS lyrics_fts USING fts5(
    text,
    tokenize='unicode61 remove_diacritics 2'
);
DROP TRIGGER IF EXISTS lyrics_fts_insert;
DROP TRIGGER IF EXISTS lyrics_fts_delete;
DROP TRIGGER IF EXISTS lyrics_fts_update;
CREATE TRIGGER lyrics_fts_insert AFTER INSERT ON songs BEGIN
    INSERT INTO lyrics_fts(rowid, text)
        SELECT new.rowid, new.lyrics WHERE new.lyrics IS NOT NULL AND new.lyrics <> '';
END;
CREATE TRIGGER lyrics_fts_delete AFTER DELETE ON songs BEGIN
    DELETE FROM lyrics_fts WHERE rowid = old.rowid;
END;
CREATE TRIGGER lyrics_fts_update AFTER UPDATE OF lyrics ON songs
WHEN new.lyrics IS NOT old.lyrics
BEGIN
    DELETE FROM lyrics_fts WHERE rowid = old.rowid;
    INSERT INTO lyrics_fts(rowid, text)
        SELECT new.rowid, new.lyrics WHERE new.lyrics IS NOT NULL AND new.lyrics <> '';
END;

DROP TRIGGER IF EXISTS songs_stamp_update;
CREATE TRIGGER songs_stamp_update
AFTER UPDATE OF title, artist, language, default_transpose, user_score, notes, merged_into,
                deleted_at, parts, fixes ON songs
WHEN old.title             IS NOT new.title
  OR old.parts             IS NOT new.parts
  OR old.fixes             IS NOT new.fixes
  OR old.artist            IS NOT new.artist
  OR old.language          IS NOT new.language
  OR old.default_transpose IS NOT new.default_transpose
  OR old.user_score        IS NOT new.user_score
  OR old.notes             IS NOT new.notes
  OR old.merged_into       IS NOT new.merged_into
  OR old.deleted_at        IS NOT new.deleted_at
BEGIN
    UPDATE songs SET updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') WHERE id = new.id;
END;

-- The corpus by folder, rebuilt after a scan that changed something.
CREATE TABLE IF NOT EXISTS folders (
    path    TEXT PRIMARY KEY,
    parent  TEXT,
    name    TEXT    NOT NULL,
    direct  INTEGER NOT NULL,
    beneath INTEGER NOT NULL,
    direct_suitability  REAL,
    beneath_suitability REAL
);
CREATE INDEX IF NOT EXISTS folders_parent ON folders(parent);

-- A favorite imported from a KaraokeMachine `.kmbuild` names that file in `imported_from`, and
-- KaraokeMachine's id for the list in `imported_id`, so importing again finds it even renamed. It is
-- read-only here: its songs and its name are KaraokeMachine's, and the next import replaces them.
CREATE TABLE IF NOT EXISTS favorites (
    id        INTEGER PRIMARY KEY,
    name      TEXT    NOT NULL,
    temporary INTEGER NOT NULL DEFAULT 0,
    imported_from TEXT,
    imported_id   INTEGER,
    imported_at   TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS favorites_name ON favorites(name);
CREATE TABLE IF NOT EXISTS song_favorites (
    song_id     TEXT    NOT NULL REFERENCES songs(id) ON DELETE CASCADE,
    favorite_id INTEGER NOT NULL REFERENCES favorites(id) ON DELETE CASCADE,
    PRIMARY KEY (song_id, favorite_id)
);
CREATE INDEX IF NOT EXISTS song_favorites_favorite ON song_favorites(favorite_id);

CREATE TABLE IF NOT EXISTS tags (
    name     TEXT PRIMARY KEY,
    sort_key TEXT NOT NULL DEFAULT ''
);
CREATE TABLE IF NOT EXISTS song_tags (
    song_id TEXT NOT NULL REFERENCES songs(id) ON DELETE CASCADE,
    tag     TEXT NOT NULL REFERENCES tags(name) ON DELETE CASCADE,
    PRIMARY KEY (song_id, tag)
);
CREATE INDEX IF NOT EXISTS song_tags_tag ON song_tags(tag);

-- A package, its songs by number, and the favorites it is sourced from. KaraokeMachine's volumes
-- are left out: a PianoMachine package is one file.
CREATE TABLE IF NOT EXISTS packages (
    id             TEXT PRIMARY KEY,
    name           TEXT    NOT NULL,
    publisher      TEXT,
    version        TEXT    NOT NULL DEFAULT '1',
    start_number   INTEGER NOT NULL DEFAULT 1,
    out_path       TEXT,
    built_at       TEXT,
    created_at     TEXT    NOT NULL
);
CREATE TABLE IF NOT EXISTS package_songs (
    package_id TEXT    NOT NULL REFERENCES packages(id) ON DELETE CASCADE,
    number     INTEGER NOT NULL,
    song_id    TEXT    NOT NULL REFERENCES songs(id) ON DELETE CASCADE,
    added_at   TEXT    NOT NULL,
    PRIMARY KEY (package_id, number),
    UNIQUE (package_id, song_id)
);
CREATE INDEX IF NOT EXISTS package_songs_song ON package_songs(song_id);
CREATE TABLE IF NOT EXISTS package_favorites (
    package_id  TEXT    NOT NULL REFERENCES packages(id) ON DELETE CASCADE,
    favorite_id INTEGER NOT NULL REFERENCES favorites(id) ON DELETE CASCADE,
    PRIMARY KEY (package_id, favorite_id)
);

CREATE TABLE IF NOT EXISTS settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
