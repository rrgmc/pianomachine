# The Package Builder: `pm-package-builder`, `pm-curation`, `pm-locale`

> Part of the [architecture notes](../ARCHITECTURE.md). Why it works this way is
> [The Package Builder curates a folder, as KaraokeMachine's does](../decisions/curation.md#the-package-builder-curates-a-folder-as-karaokemachines-does).
> It mirrors KaraokeMachine's `km-package-builder` and `km-curation` module for module; where a
> name here matches one there, the two mean the same thing.

## The shape

| Crate | Holds | KaraokeMachine's |
|---|---|---|
| `crates/song/pm-curation` | the `.pmbuild` database, the scan, the package writer, the words | `km-curation` |
| `tools/cmd/pm-package-builder` | the server, handlers, views, askama templates, static files, window, test play | `km-package-builder` |
| `crates/platform/pm-locale` | locales, Fluent catalogs, the askama `\|t` filter | `km-locale` |

```text
pm-package-builder [--soundfont BANK.sf2] [--browser] [--port N] [--pick] [--init] [FOLDER | FILE.pmbuild]
pm-package-builder --register | --unregister
```

`task builder DIR=…` runs it, on `127.0.0.1:7371` (`DEFAULT_PORT`; `--port 0` for any free one,
see [the port decision](../decisions/repository.md#pianomachine-never-uses-karaokemachines-ports)).
With no folder it reopens the one opened last (the recent list in
the per-user data folder; `PM_PACKAGE_BUILDER_RECENT` names another file, empty for none). The
window (`desktop` feature, Windows and macOS), the icon, `build.rs` and test play (`play.rs`) are
the Spec Editor's, unchanged but for the window having no dialogs and no unsaved state. With the
window it is two executables, as `km-package-builder`: `pm-package-builder`, GUI-subsystem on
Windows, and `pm-package-builder-console` for a terminal, both a line on `pm_package_builder::main`.

`--register` and `--unregister` (`register.rs`, over `pm-register`) associate `.pmbuild` with the
executable for the current user and exit, as `km-package-builder`'s do; see
[`releases.md`](releases.md#file-associations-pm-register). A `.pmbuild` given on the command line
opens its folder (`pm_curation::workspace::root_of`); on macOS a double-clicked one arrives instead
as `tao`'s `Event::Opened`, which the window's loop answers by opening its folder and reloading
the page.

## The database

`pm-curation/src/schema.sql`, applied on every open, with `PRAGMA user_version` refusing a newer
one. KaraokeMachine's tables and column names where they mean the same: `files` (one per file found,
path relative to the root, size and mtime to skip unchanged files, `scan_status` for failures),
`songs` (id = SHA-256 of the bytes; `det_*` what the scan found, bare names what a person decided;
`sort_title`/`sort_artist` folded with `pm_pkg::fold`), `favorites`/`song_favorites`,
`tags`/`song_tags`, `packages`/`package_songs`/`package_favorites`, `folders`, `settings`, and the
FTS5 tables `songs_fts` (title search) and `lyrics_fts` (the Lyrics page). Triggers keep
`file_count`, the FTS tables and `updated_at` in step. PianoMachine's own columns: the suggested
`parts` (manifest JSON) and `part_count`, the automatic `fixes`, the four suitability components,
the lyrics suitability (`lyrics_suitability`, its components `suitability_lyrics` and
`suitability_sync`, and `lyrics_warnings`, KaraokeMachine's column names), the melody channel
(`melody_channel`, `melody_confidence` and `melody_abstained`, KaraokeMachine's, and
`melody_signals`, which it does not keep) and `fingerprint`;
`favorites.imported_from`, `imported_id` and `imported_at` mark a favorite imported from
KaraokeMachine: the file's absolute path and KaraokeMachine's id for the list. KaraokeMachine's volumes, held numbers, lyric and video columns are left out.

One connection per open folder (`server::State`), WAL, a 10 s busy timeout; a scan opens its own,
so pages read while it writes. `Db` is split into `impl` blocks per subject (`db/songs.rs`,
`favorites.rs`, `packages.rs`, `scan.rs`, `dupes.rs`) over shared SQL in `db/sql.rs` and the browse
filter in `db/filter.rs` (`Filter` keeps the form's own text, so the bar is drawn back from it).

`db/import.rs` imports from a KaraokeMachine `.kmbuild`, opened read-only and told from a `.pmbuild`
by its songs' `melody_channel`. A KaraokeMachine id is 32 hex digits, the start of this database's
64, so it is matched with a range on the primary key (`id >= km AND id < km || 'g'`). A list is
found again by `imported_from` and `imported_id`, else by an imported favorite of its name (a moved
file); its name here is `import::IMPORTED_PREFIX` (`KM: `) and KaraokeMachine's, a prefix
`favorites.rs` refuses for a favorite made here. `kmbuild_lists` describes KaraokeMachine's lists for Settings' checkboxes; `KmImport::lists`
says which to import. Fields and favorites go in one transaction, then `refold`, and the
`kmbuild` setting remembers the file. `favorites.rs` refuses filing, renaming and the
working-list mark on a favorite with `imported_from` set, so every route is covered by the database
rather than by the pages, which only grey those controls out. On the real corpus (8,500 names,
4,300 languages, 6,500 notes, 43 favorites) the first import takes about 30 s, mostly reading the
two files cold; a second, under a second.

## The scan

`scan::run` walks the root (passing over `_pmout` and hidden folders, a folder reached twice through
a link read once), skips files whose size, mtime and analysis revision are unchanged, reads the rest
on up to eight threads (`analyze`: the file's hash, `Song::from_bytes`, `automatic_fixes`,
`spec::suggested_parts`, `pm_suitability::assess` without a rating, `assess_lyrics`, the words, the
fingerprint) and
writes them from one thread. A file is read again when its stored analysis revision is not
`scan::ANALYSIS_REVISION`, raised with either rubric's revision.

`SCHEMA_VERSION` is in `PRAGMA user_version`; `db::MIGRATIONS` brings an older database up a version
at a time (version 2 added the lyrics suitability's columns, version 3 the mark of an imported
favorite, version 4 the melody channel), and a newer one is refused. A song's name comes from the best-looking file name among its copies
(`Artist - Title` beats a bare name), whatever order they are read in. Then it forgets files that
are gone, regroups near-identical songs (`Db::cluster`: same fingerprint, the first 128 notes'
channels and keys) and rebuilds the folder counts. `Progress` (atomics) is what the Scan page polls
every second; its steps and their timings are drawn as KaraokeMachine's.

The curator's rating is stored apart from the scored components, so rating a song rescores it in SQL
(`songs::rescore`, `pm_suitability`'s formula) without reading the file again.

## The pages

Routes are KaraokeMachine's paths. A page is an askama struct in `views.rs` drawn by a handler in
`handlers.rs`; a fragment for htmx to swap is the same with a smaller template. Bulk actions take
the ticked rows or every song the filter matches, the latter asking first with the count
(`confirm.html`), and answer with a sentence and `HX-Trigger: rows-changed`, on which the filter
form asks for the rows again where the page is (`ui.js`). Test play loads a song as a package
would (`build::entry_of`, `pm_pkg::prepare`) and lights its row's button.

**Play on the app**: with Settings' "Where songs play" on the app (`pm_curation::settings::Playing`,
the `play_on` and `app_url` settings), `handlers::play` goes to `play_on_app`, which builds the same
entry and sends it with the file through `app::Client::play_upload` (see [`api.md`](api.md)),
stopping whatever test play was playing; the row is not lit, as the app owns the playing. The
header's machine tag (`Chrome::app`) says where the ▶ plays; `POST /settings/play` saves the choice,
asks the app's `discover`, and refreshes the page.

Guards, as KaraokeMachine's: loopback only, a `Host` that is not the loopback refused, a write from
another origin refused (`Sec-Fetch-Site` or `Origin`), and every route but Open's sends to Open when
no folder is open (`HX-Redirect` for htmx).

## The words

The catalogs are `pm-curation/i18n/{en,pt-BR}.ftl` behind `pm_curation::words::messages`, as
`km-curation` holds KaraokeMachine's. A middleware (`server::speak`) puts the request's locale in a
task-local (the one chosen on Settings, else `Accept-Language`, else English); `views::Draw` renders
every template with that catalog in askama's values store, where `pm_locale::filters::t` reads it,
so fragments drawn into a page speak it too. Sentences with a number or a name are composed in Rust
(`words::Said`, a key and its values), which is also how the database and the package writer refuse
(`DbError::Refused(Said)`, `build::Problem`): they say a key, and the page says it in its language.

Tests: `pm-curation`'s `every_catalog_holds_exactly_the_english_keys` and the tool's
`every_key_in_the_markup_and_the_code_is_in_the_catalog` (keys read from the templates' `"…"|t`
and the code's `Said::new`/`say`/`count` calls), as KaraokeMachine's `words` tests.

## Tests

`pm-curation/tests/curation.rs` curates a synthetic corpus end to end: scan, identical copies and a
near-identical version, filters, a rating, favorites, a package sourced from one, built and opened
with `Package::open`, folders, a rescan that reads nothing, a file deleted, failures set aside, a
song thrown away. `pm-package-builder/tests/server.rs` drives the router over the same kind of
corpus with no audio device and with the person's recent list and language left alone
(`State::remember_nothing`): Open, scan, rows, row actions, a confirmed bulk tag, a package built,
every page, both languages, the language picker and the guards; and the ▶ set to the app, against
`pm-api`'s in-memory app on a free port, then with the app gone. Checked by hand: the pages in the
real tool over a 405-file sample of the corpus (scan in under a second), test play, the favorite
picker, the Portuguese pages.
