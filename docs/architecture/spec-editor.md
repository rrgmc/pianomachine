# The Spec Editor: `pm-spec-editor`

> Part of the [architecture notes](../ARCHITECTURE.md). Product decisions live in
> [`docs/decisions/`](../decisions/); why the Builder is a local web page is
> [The Package Builder is a local web page](../decisions/curation.md#the-package-builder-is-a-local-web-page).

## The shape

`crates/machine/pm-spec-editor` is a library (the server, the song views, the part operations, test
play) and a binary (the command line, the window, opening a browser). `task spec-editor SPEC=…` runs it.

```text
pm-spec-editor [--soundfont BANK.sf2] [--browser] [--port N] [SPEC.json]
```

- **The server** is `axum` on a `tokio` runtime, bound to `127.0.0.1` only (port 0, any free one,
  unless `--port`). A request whose `Host` is not `127.0.0.1`, `localhost` or `[::1]` is refused, so
  a page elsewhere cannot reach it through a DNS name rebound to loopback; the API takes JSON bodies
  only, which a cross-site form cannot send.
- **Two executables** with the `desktop` feature: `pm-spec-editor` (GUI-subsystem on Windows) and
  `pm-spec-editor-console`, both a line on `pm_spec_editor::cli::main`, as the Package Builder's.
- **The page** is `index.html`, `app.js` and `style.css` under `src/page`, compiled in with
  `include_str!`: plain JavaScript, no build step and no network fetches.
- **The window** (`desktop` feature, `src/desktop.rs`) is `tao` and `wry`, KaraokeMachine's package
  builder window copied and cut down to the window, its geometry (fitted to 90% of the screen and
  centered) and its title, which follows the page's `document.title`. Links to anywhere but the
  Builder open in the default browser. The webview's profile is in the user's cache folder
  (`PianoMachine/cache/builder-webview` on Windows), not beside the executable.
- **The icon** is drawn in code (`src/icon.rs`: three note bars falling onto five keys, on a dark
  rounded square, sampled 4×4 a pixel), so every size is the same drawing. `examples/icon.rs`
  (`task spec-editor-icon`) writes it to `icon/pm-spec-editor.ico` (BMP frames 16–64, PNG 128 and 256, the
  same bytes every run) and `icon/pm-spec-editor-256.png`, both committed. `build.rs` puts the `.ico`
  and version information in the Windows executable with `winresource`, a missing `rc.exe` being a
  warning, as in KaraokeMachine. The window reads both of Windows' icon slots back out of the
  executable: the 16-pixel frame for the title bar (`ICON_SMALL`) and the system's large size for
  the taskbar and Alt+Tab (`ICON_BIG`); `tao` clears the big one unless it is given, and the
  taskbar then stretches the small one, which KaraokeMachine found out. An executable built without
  `rc.exe` gets the icon drawn at 32 pixels instead. macOS has no title bar icon and takes an
  application's from its bundle, which the Builder does not have yet.
- **File dialogs** (`src/dialog.rs`, shown in `desktop.rs`) are `rfd`'s native ones, behind the same
  feature and target gate as the window. A page cannot open one (and a webview's file input gives a
  name, not a path), so the page sends `POST /api/dialog` and the server asks the window through
  the `Dialogs` trait, which `desktop::run` installs with `State::set_dialogs`. The request goes to
  the event loop as a `Wake::Dialog`; the loop builds `rfd`'s *async* dialog with the window as its
  parent, so it opens in front and keeps the window modal, and hands the future to the server's
  runtime, so neither the loop nor a runtime thread blocks while it is open (the server keeps
  answering the transport's polls). The starting path is made absolute first: the Windows shell
  does not parse a folder written with `/`, and the dialog then opens wherever it last was. In a
  browser no one installs dialogs, `GET /api/state` says `dialogs: false`, the page hides its
  Browse buttons and paths are typed, as they still can be in the window.
- **Without the window** (no feature, Linux, `--browser`, or the window failing to open) it opens
  the default browser (`cmd /c start`, `open`, `xdg-open`, copied from KaraokeMachine's
  `km-osopen`) and serves until Ctrl+C.

`wry` and `tao` are optional dependencies **and** target-gated to Windows and macOS, as in
KaraokeMachine's `km-webshell`, so `--workspace --all-features` still builds on Linux, where the
feature turns nothing on. The binary keeps its console on Windows: the Builder is started from a
terminal or `task`, and its log is worth seeing.

## State

`server::State` holds one `Session` behind a mutex: the spec's path, the `Spec` itself, whether it
is dirty, the MIDI files read so far (`view::Sources`, kept by path until the file's modification
time changes) and which song is loaded in the player. **Edits change the spec in memory**; only
`POST /api/save` writes it. A new spec is saved at once, so its path is known to be writable.

## The API

| Route | Does |
|---|---|
| `GET /api/state` | the spec's path, dirty flag, package metadata, spec-level problems, every song's summary (number, title, artist, parts, suitability value, problems), the default build path, why there is no sound, the GM program names |
| `POST /api/open`, `/api/new`, `/api/close`, `/api/save` | open a spec; create one for picked files (`Spec::for_files` per file, so one unreadable file is skipped with its reason rather than failing all); forget it; write it |
| `POST /api/folder` | the `.mid`, `.midi` and `.kar` files of a folder and its subfolders, one level down, at most 5,000 |
| `PUT /api/package` | the package metadata |
| `POST /api/songs`, `DELETE /api/songs/{n}` | add songs (numbered after the highest) or remove one |
| `POST /api/songs/{n}/move` | move a song `by` places up (negative) or down the list, stopping at either end; its number stays |
| `POST /api/renumber` | number the songs 1 to N in list order; answers each `[old, new]` pair so the page follows the song it shows |
| `GET /api/songs/{n}`, `PUT /api/songs/{n}` | a song in full (`view::SongView`); replace it with the page's edited copy |
| `POST /api/songs/{n}/parts` | a part operation (`edit::PartOp`) |
| `POST /api/build` | `Spec::build` to the path given, or `<package id>.pmpkg` beside the spec; a refusal is 422 with every reason |
| `GET`/`POST /api/play`, `POST /api/play/mutes` | test play: status; play, pause, seek; the mutes |
| `POST /api/dialog` | a native dialog (`open_spec`, `save_spec`, `folder`, `songs`, `save_package`) starting at `start`; the paths picked, none when canceled; 501 in a browser |
| `POST /api/quit` | stop the server (and so the window) |

A failure is `{"error": "…"}` with the reason, which the page shows at the top.

**The page edits a song by sending it whole**: renaming a part, changing its program, editing a
selector, the song's fields, the rating (written as `suitability.rating`, which `spec::rating`
reads) and the fixes are changes to the `SpecSong` JSON, `PUT` back. The server deserializes it
through the manifest's own serde, so a fix with a channel past 15 is refused with the manifest's
reason. **Operations that work out new selectors are on the server** (`edit.rs`): split by key
(each selector's key range cut at the key), by time (cut at a moment, by note start; a selector
with no range gets `[0, end + 1)` first), by track (one part per track the part's notes come from,
each selector given that track), merge (selectors moved, duplicates dropped), add (a whole channel,
named by its first program) and re-suggest (`spec::suggested_parts`). A split that leaves one side
with no selector is refused; one that leaves a side with no notes is done, and the problem shows.

## What a song shows

`view::song_view` works everything out from the song with its fixes applied, on the file's own keys,
every time:

- **problems**: the manifest's checks for that song (`Manifest::problems`), `missing_sources`,
  `overlaps` and `empty_parts`; an unreadable file is its own problem;
- **suitability**: `pm_suitability::assess` with the song's transpose and rating;
- **parts**: each part's note count, channels, tracks and key range, and the notes in no part;
- **channels**: per channel and track, the note count, key range, polyphony (the most notes sounding
  at once), the channel's program changes with their times, and how many of its notes each part
  (or no part) takes;
- **automatic fixes**: `automatic_fixes` of the file, which the page marks in the list and offers
  to add when missing.

## Test play

`play::Player` owns a thread that opens the SoundFont (the one set, else `pm_bank`'s, with
`Player::notice` saying why, which the page shows) and `AudioOutput` and keeps it: a `cpal`
stream may not move between threads, so the server sends it orders over a channel and reads the
position and the playing flag from atomics the thread copies from `Shared` every 30 ms (only once
the player has taken the song last loaded, so a reload does not flash back to the start).

- **A song is loaded as a package plays it**: `pm_pkg::prepare` on the file's bytes and the edited
  entry. Overlapping parts are refused there, so the transport shows why instead of playing.
- **The notes in no part get one more part, last** (`play::with_unassigned`): their note-ons and
  note-offs are given its number, so they can be muted like any part. Mutes are a list of booleans,
  one per part and that one; the page sends solo as "everything else muted".
- **After an edit to the loaded song it is loaded again with `keep`**: the thread sends `Load`, the
  mutes, a `Seek` to where it was and `Play` if it was playing.
- **No device** (or not even the bundled bank) makes `Player::none(reason)`: every order is refused with that
  reason, the page shows it and disables the transport, and everything else works. The API tests
  run that way, with no audio device.

## Tests

`tests/server.rs` drives the router with `tower::ServiceExt::oneshot` over specs made from
synthetic MIDI written with `midly` in a temp folder: listing a folder, creating a spec, every part
operation and the problems they cause, editing and saving a song, opening it again, building a
package and opening it with `Package::open`, adding and removing songs, moving and renumbering
them, a missing file, play with no audio, the host check, and dialogs answered by a fake
`Dialogs` (and refused with none). What the tests cannot reach, the `rfd` dialogs themselves, was
checked by hand on Windows: they open over the window, in front, at the folder asked for.
