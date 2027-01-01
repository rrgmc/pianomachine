# The Package Builder: `pm-package-builder`, `pm-curation`, `pm-locale`

> Part of the [architecture notes](../ARCHITECTURE.md). Why it works this way is
> [The Package Builder curates a folder, as KaraokeMachine's does](../decisions/curation.md#the-package-builder-curates-a-folder-as-karaokemachines-does).
> It mirrors KaraokeMachine's `km-package-builder` and `km-curation` module for module; where a
> name here matches one there, the two mean the same thing.

## The shape

| Crate | Holds | KaraokeMachine's |
|---|---|---|
| `crates/song/pm-curation` | the `.pmbuild` database, the scan, the package writer, the words, the operations on a song's parts | `km-curation` |
| `tools/cmd/pm-package-builder` | the server, handlers, views, askama templates, static files, window, test play | `km-package-builder` |
| `crates/platform/pm-locale` | locales, Fluent catalogs, the askama `\|t` filter | `km-locale` |

```text
pm-package-builder [--soundfont BANK.sf2] [--browser] [--port N] [--pick] [--init] [FOLDER | FILE.pmbuild]
pm-package-builder --register | --unregister
```

`task builder DIR=…` runs it, on `127.0.0.1:7371` (`DEFAULT_PORT`; `--port 0` for any free one,
see [the port decision](../decisions/repository.md#pianomachine-never-uses-karaokemachines-ports)).
With no folder it reopens the one opened last (the recent list in
the per-user data folder; `PM_PACKAGE_BUILDER_RECENT` names another file, empty for none). With
the window it is two executables, as `km-package-builder`: `pm-package-builder`, GUI-subsystem on
Windows, and `pm-package-builder-console` for a terminal, both a line on `pm_package_builder::main`.

- **The window** (`desktop` feature, `src/desktop.rs`) is `tao` and `wry`, KaraokeMachine's package
  builder window cut down to the window, its geometry (fitted to 90% of the screen and centered)
  and its title, which follows the page's `document.title`. Links to anywhere but the Builder open
  in the default browser. The webview's profile is in the user's cache folder, not beside the
  executable. `wry` and `tao` are optional **and** target-gated to Windows and macOS, as in
  KaraokeMachine's `km-webshell`, so `--workspace --all-features` still builds on Linux. Without the
  window (no feature, Linux, `--browser`, or the window failing to open) it opens the default
  browser (`pm-osopen`, KaraokeMachine's `km-osopen`) and serves until Ctrl+C.
- **The icon** is drawn in code (`src/icon.rs`: note bars falling onto keys on a dark rounded
  square, sampled 4×4 a pixel); `examples/builder-icon.rs` (`task builder-icon`) writes the `.ico`
  and a 256-pixel PNG to `icon/`, both committed, and `build.rs` puts the `.ico` and version
  information in the Windows executable with `winresource`, a missing `rc.exe` only warning. The
  window reads both of Windows' icon slots back out of the executable, the 16-pixel frame for the
  title bar and the system's large size for the taskbar: `tao` clears the big one unless it is
  given, and the taskbar then stretches the small one.
- **Test play** (`play.rs`) is a thread that opens the SoundFont (the one set, else `pm_bank`'s, with
  `Player::notice` saying why) and the audio output and keeps them: a `cpal` stream may not move
  between threads, so handlers send it orders over a channel and read the position and the playing
  flag from atomics the thread copies every 30 ms. The notes in no part are given a last part of
  their own, so they can be muted too.

The window, the icon, `build.rs` and test play were written for the first, spec-based builder (the
Spec Editor, retired 2026-12-01; see
[the decision](../decisions/curation.md#the-spec-editor-is-retired)), and its per-song editing
moved here with it.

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
`det_parts` and the automatic `det_fixes` (manifest JSON), the curator's `parts` and `fixes` beside
them (NULL for the suggestion; see [Editing a song's parts](#editing-a-songs-parts)), `part_count`
(of the parts it plays with), the four suitability components,
the lyrics suitability (`lyrics_suitability`, its components `suitability_lyrics` and
`suitability_sync`, and `lyrics_warnings`, KaraokeMachine's column names), the melody channel
(`melody_channel`, `melody_confidence` and `melody_abstained`, KaraokeMachine's, and
`melody_signals`, which it does not keep), the chord stats (`chord_marks`, `chord_coverage`,
`chord_agreement` and `chord_confidence`; see [the scan](#the-scan)) and `fingerprint`;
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
fingerprint, `scan::chord_stats`) and
writes them from one thread. A file is read again when its stored analysis revision is not
`scan::ANALYSIS_REVISION`, raised with either rubric's revision.

`scan::chord_stats` runs `pm_song::detect_parts` over the suggested parts, as the player's rolls
detect chords, and keeps the share of the song the part naming chords longest names
(`chord_coverage`, percent). Where `pm_song::read_chart` reads the file's `chord_marks` as a chart
(half of them at least read as symbols, English or solfège), `pm_song::agreement` samples it
against that part's chords every 50 ms; the percent is kept as `chord_agreement` when at least
`MIN_CHORD_COMPARED_US` (20 s) were compared. The Songs filter's `chords` (`shown`, `chart`,
`agrees`, `few`; thresholds `CHORDS_SHOWN`, `CHORDS_AGREE`, `CHORDS_FEW` in `db/filter.rs`) and
the `chords` sort read them. `chord_confidence` is `pm_song::rate_chords`'s percent over every part,
which the filter's `good` and `poor` compare with `ChordRating`'s bounds.

`SCHEMA_VERSION` is in `PRAGMA user_version`; `db::MIGRATIONS` brings an older database up a version
at a time (version 2 added the lyrics suitability's columns, version 3 the mark of an imported
favorite, version 4 the melody channel, version 5 the curator's parts and fixes, the scan's
renamed to `det_parts` and `det_fixes`, version 6 the chord stats, version 7 the chord confidence), and a newer one is refused. A song's name comes from the best-looking file name among its copies
(`Artist - Title` beats a bare name), whatever order they are read in. Then it forgets files that
are gone, regroups near-identical songs (`Db::cluster`: same fingerprint, the first 128 notes'
channels and keys) and rebuilds the folder counts. `Progress` (atomics) is what the Scan page polls
every second; its steps and their timings are drawn as KaraokeMachine's.

The curator's rating is stored apart from the scored components, so rating a song rescores it in SQL
(`songs::rescore`, `pm_suitability`'s formula) without reading the file again. The scan scores the
suggestion; `record_song` then scores a song with a curator's parts, fixes or transpose again with
those (`Db::rescore_song`, from the file just read), so a rescan never puts the suggestion's score
on an edited song.

## The pages

Routes are KaraokeMachine's paths. A page is an askama struct in `views.rs` drawn by a handler in
`handlers.rs`; a fragment for htmx to swap is the same with a smaller template. Bulk actions take
the ticked rows or every song the filter matches, the latter asking first with the count
(`confirm.html`), and answer with a sentence and `HX-Trigger: rows-changed`, on which the filter
form asks for the rows again where the page is (`ui.js`). Test play loads a song as a package
would (`build::entry_of`, `pm_pkg::prepare`) and lights its row's button.

**Play on the app**: with Settings' "Where songs play" on the app (`pm_curation::settings::Playing`,
the `play_on` and `app_port` settings), `handlers::play` goes to `play_on_app`, which builds the same
entry and sends it with the file through `app::Client::play_upload` (see [`api.md`](api.md)),
stopping whatever test play was playing; the row is not lit, as the app owns the playing. The
header's machine tag (`Chrome::app`) says where the ▶ plays; `POST /settings/play` saves the choice
and the port and refreshes the page, asking the app nothing, since its API is off until the player
turns it on.

**Send to a song library** ([the decision](../decisions/curation.md#the-builder-sends-packages-to-a-song-library-never-to-an-app)),
the library half of KaraokeMachine's machine panel and its upload:

- **The choice** is `pm_curation::chosen` (KaraokeMachine's `km_curation::chosen`): one `Chosen`
  (`url`, `id`, `name`, `code`) as JSON in the `library` setting of the folder's database;
  `moved` follows it to a new address, `forget` clears it.
- **The client** is `library.rs`, beside `app.rs`: `discover` (refused unless `app` is
  `pm-library`, so an app is said to be one), `check_code` (`GET /api/v1/packages` with
  `x-pm-code`, which only a code the library knows, or this computer, gets an answer to) and
  `upload_package` (`POST /api/v1/admin/packages/upload`, one `file` part, a fifteen-minute
  timeout). `LibraryError` turns `code_needed` and `wrong_code` into `WrongCode`, said with the
  code box asked for again; `base_url` makes a typed address a base URL with port 7372.
- **Settings' panel** (`library_panel.html`, `views::LibraryPanel`) posts the code and either the
  address box or a found row (`found`, `found_id`) to `POST /settings/library`, which asks
  `/discover`, the id when a row was picked, and the code, and only then saves; the panel comes back
  whole with what happened. Inside it `#libraries-found` asks `POST /settings/discover` on load and
  every three seconds for `discovered.html`'s rows (`views::discovered_rows`).
- **Looking** is `State::libraries_found`: a `pm_api::discover::Finder` for `LIBRARY_SERVICE` at
  port 7372 (mDNS and the sweep), started by the first call and kept for the run, never by
  `State::new`, so a test opens no socket unless it asks.
- **Send** is `POST /packages/{id}/send` (`handlers::send_package`): `build_into` the Build tab's
  file, as Build does, then `State::reach_library`, which asks `/discover` at the address kept and,
  when the id does not answer there, looks for it among the libraries found for up to four seconds
  (`library::followed`) and follows it (`chosen::moved`); the bytes are read and uploaded, and the
  library's report shown under the buttons.

## Editing a song's parts

A song's parts page, `GET /songs/{id}/parts` (`handlers::song_parts_page`, `song_parts_page.html`,
reached by ♫ on a song row and *Edit the parts* on the song page), holds the parts panel
(`song_parts.rs`, `song_parts.html`), which edits a song's parts, fixes and default transpose, as
the Spec Editor did, against the database rather than a spec, and the suitability panel its edits
redraw. The song page shows the same data read only (`song_parts::summary_drawn`,
`song_parts_summary.html`, `#parts-summary`), so the page script's test play, which looks for
`#parts-panel`, starts only on the parts page.

- **The operations** are `pm_curation::parts`: `PartOp` (split by key, time or track, merge, delete,
  move, add a channel, rename, instrument, one selector set, added or removed, re-suggest) and
  `apply`, which works on the manifest's `PartRecord`s against the song with its fixes applied and
  answers a `Said` when it refuses, leaving the parts as they were. A merge joins selectors whose
  time ranges meet and drops a range that then covers the song, so merging the halves of a split
  gives back what was split; a split by track keeps a selector only for the tracks its channel plays
  on, and names the track only where its channel plays on several. `parts::problems` says what stops
  a package (no parts, a selector naming a channel or track the file lacks, notes two parts take,
  a part that takes none), and `build::build` refuses with them.
- **What the page shows** is `pm_curation::inspect::inspect`: each part's notes, keys, channels and
  tracks, the notes in no part, each channel and track's notes, keys, polyphony, programs over time
  and where its notes go, the file's own automatic fixes, and the score, worked out from the file
  on every request.
- **Storage** is `db/edits.rs`: `edits` reads what a song plays with (the curator's parts and fixes
  where set, else `det_parts` and `det_fixes`; the transpose and the rating); `set_parts`,
  `set_fixes`, `set_transpose`, `back_to_suggestion` and `copy_parts` write and then
  `rescore_song`, which reads the file, assesses it and stores the score, its components, its
  warnings and `part_count`. `copy_parts` refuses parts whose selectors name a channel or track the
  other file lacks. `build::entry_of`, which a package, test play and play on the app all take a
  song from, reads `edits`.
- **The routes** are `POST /songs/{id}/parts` (a form naming an `op`), `/parts/suggestion`,
  `/parts/copy`, `/fixes` and `/transpose`, each answering the panel drawn again with the
  suitability panel (`song_score.html`) swapped in out of band; a refusal comes back in the panel,
  said in the page's language. A song loaded in test play is loaded again where it was, every part
  heard (`song_parts::reload`, remembered by `State::loaded`).
- **Test play on the page** is `GET`/`POST /songs/{id}/test` (play, pause, seek, mutes), answered
  with the position as JSON once the player has taken the order. The page's script (`ui.js`, its
  fifth job) polls it four times a second for the transport, keeps which parts are soloed and
  muted and sends them whole, and starts again with every part heard when the panel is redrawn. A
  split by time starts at where the song is playing. With Settings' "Where songs play" on the app,
  the panel says solo and mute are the app's and shows no transport.
- **Play on the app** is `POST /songs/{id}/send` (`handlers::send_to_app`), the ▶ row button's
  `play_on_app` whatever Settings say: it stops what plays here, uploads `build::entry_of`'s entry
  and file, and answers a toast. With Settings on "here" it lights no ▶ for the app and redraws
  only the buttons of what it stopped.
- **The lists** mark an edited song (`SongRow::parts_edited`, ✎ by the part count), and the filter's
  `curated` (`edited` or `suggested`) finds either.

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
song thrown away; and a song's parts split, refused, stored, kept by a rescan that reads
everything, packaged, refused for overlapping, put back to the suggestion and copied to its
near-identical version. `pm-package-builder/tests/server.rs` drives the router over the same kind of
corpus with no audio device and with the person's recent list and language left alone
(`State::remember_nothing`): Open, scan, rows, row actions, a confirmed bulk tag, a package built,
every page, both languages, the language picker and the guards; and the ▶ set to the app, against
`pm-api`'s in-memory app on a free port, then with the app gone; and Send, against a real
`pm-library` on a free port seen from the home network (`Library::serve_seen_from`): an app refused
as a library, a wrong code refused and nothing kept, a found row answering with another id refused,
the library chosen, a package built and landing in it, a code it no longer takes said. Checked by
hand: a scratch `pm-library` and the Builder over `tools/dev/screenshots/` songs, a wrong code
refused on Settings and an eighteen-song package sent and replaced (2026-12-15). Earlier, by hand: the pages in the
real tool over a 405-file sample of the corpus (scan in under a second), test play, the favorite
picker, the Portuguese pages; and the parts panel over three corpus songs (a merge, a split by track,
renames, refusals, test play's play, seek, mutes and pause, the list's mark and filter).
