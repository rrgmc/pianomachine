# From KaraokeMachine: what was copied, and what changed

> Part of the [architecture notes](../ARCHITECTURE.md). Product decisions live in
> [`docs/decisions/`](../decisions/); this file says how the thing is built.

PianoMachine **copies** KaraokeMachine's code rather than sharing it
([the decision](../decisions/foundations.md#code-from-karaokemachine-is-copied-not-shared)), and
names what it copies after the original
([the other decision](../decisions/repository.md#the-code-mirrors-karaokemachines)). This file
lists every copy, where it came from and how it has changed since. A shared library may come
later, once the shared parts settle, and this list is where that work starts. **Update it in the
same change as any new copy, or as any change to a copy that moves it further from the original.**

KaraokeMachine paths are relative to its repository; `km-` becomes `pm-`. "Changed lines" counts
the lines `diff` reports as added or removed against KaraokeMachine as of 2026-12-01. A small count
means the copy still tracks the original; a count near the size of both files means only the ideas
were kept.

## Copies

### Lyrics (`pm-song`)

PianoMachine's timeline is in **microseconds**. `km-song`'s is in **ticks** with a tempo map, and
its `LyricLine` carries more (word ends, granularity, a preview). That difference is the main thing
standing between the two copies and one shared crate.

| PianoMachine | KaraokeMachine | Copied | Changed | Changed lines |
|---|---|---|---|---|
| `pm-song/src/lyrics.rs` (54231ea, 2026-11-30) | `km-song/src/{karaoke,timeline,encoding}.rs` | Reading words from Soft Karaoke, lyric meta events or a `Words` track, in that order; the `\` and `/` breaks | Much reduced. A page is just a line. Unmarked files are cut at 1.2 s pauses or about 40 characters. Banners are dropped at both ends (at most 8 lines each), where KaraokeMachine skips them only at the front of a preview. A line that was only contact details is dropped, where KaraokeMachine keeps it. Words written once for each singer are drawn once, as KaraokeMachine's `once_per_singer` (its branch `lyric-tracks-per-singer`) does, taken whole; there is no `Dialect::words_per_singer` flag, since nothing here shows it | — (a rewrite) |
| `pm-song/src/lyrics/encoding.rs` | `km-song/src/encoding.rs` | `TextDecoder`: one encoding per file, `chardetng` | No text-file or UltraStar readers. Adds the package's `lyrics_encoding` (abaa65f) and the song's language as a hint (0bcff9d) | 584 of 535 / 378 |
| `pm-song/src/lyrics/redact.rs` (23b2dfd, 2026-12-01) | `km-song/src/redact.rs` | Masking emails, web addresses and telephone numbers | Docs only: KaraokeMachine's paragraphs about its TV, song book and search are cut | 66 of 256 / 276 |
| `pm-song/src/lyrics/spacing.rs` (23b2dfd) | `km-song/src/spacing.rs` and the word-end judgment in `timeline.rs` | `_` as a space, `SYLLABLE_DIVIDER` for files that space every syllable or none | The word-end judgment moved in from `timeline.rs` | 231 of 359 / 196 |
| `pm-song/src/lyrics/annotations.rs` (23b2dfd) | `km-song/src/karaoke.rs` | Key signatures, `%` chord marks and harmonica tabs taken out of the words | Only that part of `karaoke.rs`, which is 2,796 lines | — (an extract) |
| `pm-song/src/lyrics/notices.rs` (23b2dfd) | `km-song/src/karaoke.rs` and `text.rs`'s fold | Publisher's notices and banners | A cut-down `fold`. The banner test runs at both ends | — (an extract) |
| `pm-song/src/lyrics/recase.rs` (e86f2d4) | `km-song/src/timeline.rs` `recase_shouted` | Words in capitals drawn in sentence case, taken whole | Runs after banners are dropped | — (an extract) |
| `LyricLine::contact_redacted`, `Song::lyrics_divided` (15a89f2) | `km-song` `LyricLine::contact_redacted`, `LyricTimeline::word_ends` | What the lyrics suitability reads | A `bool` where KaraokeMachine keeps a `WordEnds` enum | — |

### Fixes (`pm-song`, `pm-pkg`)

| PianoMachine | KaraokeMachine | Copied | Changed |
|---|---|---|---|
| `pm-song/src/fixes.rs`, `automatic_fixes` (c74e350, 2026-11-30) | `km-fixes`, and its bank-select detector | `IgnoreBankSelect`, `MuteChannel`, `ForceProgram`, `RecenterBend` (KaraokeMachine's `RecentreBend`), unknown kinds kept whole | A stray bend is recentered after a fixed 0.5 s; KaraokeMachine waits one beat of the file. `automatic_fixes` also mutes a channel held at volume 0 under every note (`silent_channels`) |
| `pm-pkg/src/fixes.rs` | KaraokeMachine's manifest JSON for fixes | `{"fix":"mute_channel","channel":3}` | The UK name `recentre_bend` is kept in the JSON so the two formats agree |

### Suitability (`pm-suitability`)

| PianoMachine | KaraokeMachine | Copied | Changed | Changed lines |
|---|---|---|---|---|
| `lib.rs`, the `arrangement` component (cec06d9, 2026-11-30) | `km-suitability/src/suitability.rs`, its channels and arrangement components | KaraokeMachine's file-quality checks: enough channels, long enough, enough notes | Folded into one 0–2 component. Four part-separation components and the curator's rating are PianoMachine's own | — |
| `lyrics.rs`, `assess_lyrics` (15a89f2, 2026-12-01) | `km-suitability/src/suitability.rs`, the lyrics and sync components | Both components, their warnings and wording, credit and chord-chart detection | Scored apart from the suitability and scaled to 10. Sync uses every melodic channel, as KaraokeMachine does when it finds no melody channel. No encoding warning. No "lyrics without notes" warning. A `no_melody` warning of its own | 1,353 of 630 / 1,398 (the rest of KaraokeMachine's file is its other components and tests) |
| `thresholds.rs`, the lyrics section | `km-suitability/src/thresholds.rs` | The numbers | Constants rather than a `Thresholds` struct | — |
| `melody.rs`, `detect_melody` and `rank_melody` (e153cb2, 2026-12-01) | `km-suitability/src/melody.rs` | Melody detection whole: its gates, signals, weights, margin, abstentions and ranking | Measured in the song's milliseconds rather than ticks through a tempo map. Thresholds are the constants below rather than a parameter. Its tests are rewritten on synthetic songs, since KaraokeMachine's fixtures are not copied | 606 of 976 / 758 (most of it the tests) |
| `channel.rs`, `measure` (e153cb2, 2026-12-01) | `km-suitability/src/channel.rs` | The per-channel measurements melody detection reads | Measured from the song's paired notes rather than a pass over its events; no programs | 342 of 284 / 178 |
| `thresholds.rs`, the melody section (e153cb2, 2026-12-01) | `km-suitability/src/thresholds.rs` | The melody and singing-range numbers, and `is_vocal_range` | Constants rather than a `Thresholds` struct | — |

### Packages (`pm-pkg`)

| PianoMachine | KaraokeMachine | Copied | Changed | Changed lines |
|---|---|---|---|---|
| `src/container.rs` (501313d, 2026-11-30) | `km-kmpkg/src/container.rs` | The container format | `.pmpkg` with its own magic number. No linked entries | 915 of 465 / 1,094 |
| `src/manifest.rs` | `km-kmpkg`'s manifest | The shape: package metadata, then songs | PianoMachine's own schema, with parts | — |
| `src/manifest.rs` `PackageMeta::file_stem`, `name_slug`, `is_safe_name` (2026-12-02, KM `e153cb2`) | `km-kmpkg/src/manifest.rs` | The name a package's file is installed under: its name folded, a dash, its id, at most 80 characters | Comments shortened; `is_safe_name` is not used to refuse an id, which PianoMachine's manifest leaves free | — |

### Translations (`pm-locale`)

| PianoMachine | KaraokeMachine | Copied | Changed | Changed lines |
|---|---|---|---|---|
| `crates/platform/pm-locale/src/lib.rs` (d18c2ca, 2026-12-01) | `crates/platform/km-locale/src/lib.rs` | Fluent catalogs, choosing a locale from the cookie and Accept-Language | Re-exports `FluentValue`; comments reworded | 42 of 671 / 669 |
| `crates/platform/pm-locale/src/filters.rs` | `crates/platform/km-locale/src/filters.rs` | The askama `\|t` filter | Comments only | 14 of 166 / 166 |
| `pm-curation/i18n/{en,pt-BR}.ftl` (7dc82d2) | KaraokeMachine's catalogs | The style, and the keys wherever the meaning is the same | PianoMachine's own messages | — |
| `pm-display/src/words.rs` (03009ba, 2026-12-02) | `km-display/src/words.rs` | The screen's catalogs beside its code, `include_str!`-ed, the locale on each frame rather than in the crate, and the tests that both locales agree and no key is left unused | Keys are quoted where they are used and found by their prefix, as `karaokemachine/src/sync.rs` finds its own, rather than named constants; no drawable-character check, since the font is a system one with fallbacks | — |
| `pm-machine-core/src/words.rs` (03009ba) | `karaokemachine/src/sync.rs`'s catalog | The app's catalogs, and the test that every key the source quotes is in them (that test now in `pianomachine/tests/words.rs`, over both crates' sources) | Adds the one locale the window speaks, held in a static, and the system's preferred language from SDL; KaraokeMachine's is a machine setting with no system to ask | — |
| `pm-display/i18n/*.ftl`, `pm-machine-core/i18n/*.ftl` (03009ba) | KaraokeMachine's catalogs | The style | PianoMachine's own messages | — |

### The Package Builder (`pm-curation`, `pm-package-builder`)

| PianoMachine | KaraokeMachine | Copied | Changed | Changed lines |
|---|---|---|---|---|
| `crates/song/pm-curation` (849d374, 2026-12-01) | `crates/song/km-curation` | The database split (`db/sql.rs`, `filter.rs`, `favorites.rs`, `packages.rs`, `dupes.rs`), the scan (a song is the SHA-256 of its bytes), `workspace.rs`, `recent.rs`, `words.rs` | No volume, held-number or video columns. Adds parts, fixes, the suitability's components and a fingerprint. KaraokeMachine's lyrics and sync columns came back as the lyrics suitability (schema 2). One `Filter` instead of `Filter` and `FilterQuery`. A package is one file | `schema.sql` 414 of 245 / 1,042; `db/filter.rs` 1,554 of 396 / 1,324 |
| `tools/cmd/pm-package-builder` (3711359, 2026-12-01) | `tools/cmd/km-package-builder` | Server routes and their loopback, Host and Origin guards, handlers, views, templates (filter bar, A–Z, tabs, pages), `browse.rs`, `main.rs` | One open folder. No machine to reach, no video or CDG, no volumes. `browse.rs` cut down | — |
| `pm-package-builder/static/style.css` | `km-package-builder/static/style.css` | Whole | Unchanged | 0 of 1,332 |
| `pm-package-builder/static/ui.js` | `km-package-builder/static/ui.js` | Whole | One branch added (a bulk action asks for the rows again); US spelling in a comment | 5 of 437 / 434 |
| `pm-package-builder/static/htmx.min.js` and its license | the same | Whole | Unchanged | 0 |

### The app's API (`pm-api`, the app, the Builder)

| PianoMachine | KaraokeMachine | Copied | Changed |
|---|---|---|---|
| `crates/machine/pm-api` (752af32, 2026-12-01) | `crates/machine/km-api` | `axum` over `tokio`, JSON in and out; its modules (`routes`, `machine`, `dto`, `handlers`, `server`), paths (`/api/v1/debug/play-upload`, …) and the `Controller` seam with an in-memory `testing` machine | Cut to what PianoMachine needs: loopback only, so no passwords, access list or mDNS discovery. No `discover` at all (2026-12-03): the Builder is given a port on this computer, so there is nothing to find. Off until the person turns it on. Its own ports, 7370–7379 |
| `pianomachine/src/machine.rs` (516d9d1) | KaraokeMachine's machine implementing `km_api::Controller` | The app as the API sees it | — |
| `pm-package-builder/src/app.rs` (8011e8d) | `km-package-builder::app` | Asking whether the app is there and sending it a song to play | Two calls. A song is always sent, never named by its path: a MIDI file is small, so the app never reads the curated folder |

### Windows and the desktop (`pm-package-builder`)

Written for the Spec Editor (23e8559, 2026-11-30) and taken from it by the Package Builder; the
Spec Editor is retired.

| PianoMachine | KaraokeMachine | Copied | Changed |
|---|---|---|---|
| `build.rs` | `km-package-builder/build.rs` | The icon and version resource in the Windows executable; a missing `rc.exe` only warns | —; the resource step in `build/windows.rs`, a file only Windows compiles (2026-12-07) |
| `src/desktop.rs` | `km-package-builder`'s window | The wry/tao window, and the finding that it needs both icon slots | No tray, menu bar or Apple Event documents; the icons in `desktop/windows.rs` and `desktop/macos.rs`, and `show` taking `--browser`'s branch out of `lib.rs`, with `desktop/other.rs` for a build without a window (2026-12-07) |
| `Cargo.toml` features gating wry and tao | `crates/platform/km-webshell` | The pattern | No code |

### The screen (`pm-display`)

| PianoMachine | KaraokeMachine | Copied | Changed | Changed lines |
|---|---|---|---|---|
| `src/lyrics.rs` (eebb92c, 2026-11-30) | `km-display`'s lyrics | Alternating lines with a wipe, in KaraokeMachine's amber | The two rows became the two halves of one row (2026-12-01), above the falling notes rather than over them, at 1.6× text size | — |
| `src/text.rs` (2f93edd, 03cd0b6; in `pm-ui` since 2026-12-05) | `km-display/src/text.rs` | The system font and the `FALLBACK_CANDIDATES` chain | Hangul moved up to second, Thai added; far smaller; a third, tiny size (`Text::tiny`) | 1,902 of 454 / 1,761 |
| `src/text.rs` `Rendered` (2026-12-02; in `pm-ui` since 2026-12-05) | `km-display/src/text.rs` `TextCache` | Rendered strings kept as textures, bounded by area, least recently wanted dropped first, freed by hand under `unsafe_textures`, a reused lookup key | One per `Text`, so no font address in the key and no `clear`; no outline or ring; used counted per lookup rather than per frame; no CJK flag | — |
| `src/qr.rs` `QrMatrix` (2026-12-09) | `km-display/src/connect.rs` `QrMatrix`, `draw.rs` `draw_qr` | The grid of modules from the `qrcode` crate, `dark_runs` drawn as one rectangle a run, `is_dark`, a quiet zone of two modules | Encoded at error correction L, not M, for the most a code holds; the drawing is a method, in whole pixels a module so every module is alike, with no cache by address (a list keeps its matrix in an `Arc`) | — |

### The audio output (`pm-audio`)

| PianoMachine | KaraokeMachine | Copied | Changed |
|---|---|---|---|
| `pm-audio/src/output.rs` (2026-12-01) | `km-audio/src/audio.rs` (`ends_the_stream`, `on_error`), `karaokemachine/src/engine.rs` (the audio thread) | Only `DeviceNotAvailable` and `StreamInvalidated` end a stream; other errors are logged and it carries on. The stream is opened, kept and dropped on a thread of its own | No commands over a channel, no idle release, no retries on a timer: the thread only holds the stream, and the app opens another at once when one ends |
| `pm-audio/src/output.rs` `com::Mta` (2026-12-01) | `km-audio/src/level.rs` `platform::Com` | Joining COM's multithreaded apartment, and leaving only if this call joined | Held for the stream thread's whole life instead of one call; logs when the thread kept another apartment; in `output/windows.rs`, with an empty stand-in in `output/other.rs` (2026-12-07) |

### The bank download (`pianomachine`)

| PianoMachine | KaraokeMachine | Copied | Changed |
|---|---|---|---|
| `pm-machine-core/src/fetch.rs` (2026-12-01) | `karaokemachine/src/fetch.rs`, `km-banks/src/digest.rs`, Colombo's row of `km-banks/data/soundfont-banks.conf` | The named thread with its status behind a mutex, the size sanity check, the zip member extracted and checked, the load before the rename, the sweep of `.part` files | One bank, pinned in code rather than read from a table, fetched from this repository's own copy of the `bank-colombogmgs2-17.11` release (2026-12-03); sha256 only; the thread loads the bank and hands it over, and the app or Pocket changes to it. No request file, no installer tick box: it downloads whenever no bank is set, started for both programs by `pm-machine-core`'s `bank::start` (2026-12-06) |

### Settings (`pianomachine`)

| PianoMachine | KaraokeMachine | Copied | Changed |
|---|---|---|---|
| `pm-machine-core/src/settings.rs` (2026-12-01) | `karaokemachine/src/settings.rs` | `settings.json` in the config folder; `#[serde(default)]` on every struct, a `settings_version` stamped on save, a file that does not parse moved to `settings.json.bad`, the write through a temporary file and a rename; command line switches not written | Two small sections (`practice`, `display`) instead of a dozen; no `Paths`, no stepping up of older versions, no repairs on load; written only when the person changes a switch, never with the defaults at the start; `PM_SETTINGS` names the file, empty for none, as `PM_PACKAGE_BUILDER_RECENT`. Recent and the favorites are read and never written (2026-12-06): they moved to `song_lists.rs`'s `song-lists.json`, shared with Pocket, written the same way (a temporary file, of the process's, and a rename; a file that does not parse moved to `.json.bad`) |
| `pm-machine-core/src/backup.rs` (2026-12-03) | `km-remote-pages/src/backup.rs` | The favorites file: a JSON document with a `note`, a `kind` that identifies it, a `format` read and never enforced, `written_at` in RFC 3339, the folders with their songs and each song's title and artist written and ignored on the way in; folder names matched case aside; the dated file name | Rewritten small (— a rewrite). Songs are keyed by the catalog key alone (no song code, package id or rejoin rungs); no report of unreadable rows, a song without a key is passed over; importing only adds (`merge`) where KaraokeMachine restores; the date worked out by hand rather than with `time` |
| `DisplaySettings::{window_rect, set_window_rect}`, `WindowRect`; `pm-machine-core/src/window.rs` `plain_window_rect`, `REACHABLE_STRIP`, `reachable_position`; in `pianomachine/src/lib.rs` `App::remember_window_rect` (2026-12-02) | `karaokemachine/src/settings.rs`'s window rect, `display.rs`'s `plain_window_rect`, `REACHABLE_STRIP`, `reachable_position` and `window_rect_to_remember`, `machine.rs`'s `remember_window_rect` | The window's place and size written at close and only when changed, a position as a pair or nothing, fullscreen, maximized and minimized skipped, a place whose title bar lands on no connected display centered | Kept in the `display` section rather than a `window` one; no fullscreen setting to restore, so `window_rect_to_remember` folds into the loop's last read; it lives in `pm-machine-core`'s `window.rs` rather than a display module; nothing kept on a tablet or a phone |

### Building and releasing

| PianoMachine | KaraokeMachine | Copied | Changed |
|---|---|---|---|
| `.github/workflows/ci.yml` (2026-12-05) | `.github/workflows/ci.yml` | One required check, `CI ok`, that every job feeds; jobs that skip themselves rather than path filters on the workflow; `guards`, `linux` and `desktop` jobs; the cache saved from master only | Classification by personal-rules' `changes.yml` rather than `dorny/paths-filter` and `ci-version-bump.sh`; `guards` is formatting only; `linux` runs on the Ubuntu runner, with no video build; `desktop` runs only on master and on changes that can break one platform; no `assets`, `supply-chain` or weekly schedule; the changelog check is a job of its own |
| `.github/workflows/release.yml`, the Linux packages (4de22bd) | `tools/platform/linux/apt-deps.sh` | SDL's full dependency list | — |
| `tools/platform/windows/inno.sh` | `tools/platform/windows/inno.sh` | Finding ISCC, reading the `.iss` back, the coverage check, the round trip's install, uninstall and cleanup trap | Kept as it is, but adds `inno_keep_install` and `inno_put_back_install` (2026-12-09): the round trip shares the AppId with an install on the developer's account, and without them its uninstall took that install's registration and Start menu group. KaraokeMachine's copy has the same fault |
| `tools/dist/bin.sh`, `task dist:bin` (2026-12-01) | `tools/dist/bin.sh`, `task dist:bin` | `dist/bin/<platform>` and `dist/bin-console/<platform>`, unversioned folders and versioned archives; the Taskfile's `SH` finding Git Bash on Windows | A rewrite, far smaller: it builds once and copies, since nothing but the executables and licenses has to travel; no `--no-video`, `--no-console` or per-product folders; adds `--no-midi`; `.tar.gz` off Windows. On macOS it puts each `.app` in `bin` and its bare executable in `bin-console`, as KaraokeMachine's rule 1 does, though by program name rather than by finding the bundles (2026-12-03) |
| The `-console` twins: `src/main.rs` and `src/bin/<program>-console.rs` of the app and the Package Builder (2026-12-01) | `karaokemachine`'s and `km-package-builder`'s | `#![windows_subsystem]` on the windowed one (on the tools only with `desktop`), a twin without it, `default-run`, `required-features = ["desktop"]` on the tools' twins | No `Shell` argument telling the library which one runs |
| `pm-display/src/icon.rs`, `examples/icons.rs`, `icon/`, the app's and `pm-pack`'s `build.rs` (2026-12-01) | `km-display`'s icon example, `set_window_icon`, `icon/` | One crate draws the icons and renders them into a root `icon/`; `set_window_icon`, warning rather than failing | Temporary drawings of rounded rectangles, as the tools' icons; drawn at run time, so no PNG and no `image`; the build scripts' resource step in `build/windows.rs` (2026-12-07) |
| Root `Cargo.toml` | KaraokeMachine's workspace | Dependency versions, the `rustysynth` fork, `sdl3-ttf-sys` without HarfBuzz and plutosvg | Versions and choices only, no code |

### The iPad app (`pm-machine-ios`, `ports/machine/ios`, the app)

Copied 2026-12-02 from KaraokeMachine at `5cb550c`. See [`ios.md`](ios.md).

| PianoMachine | KaraokeMachine | Copied | Changed |
|---|---|---|---|
| `crates/machine/pm-machine-ios` (`src/ffi.rs`, `src/lib.rs`, `include/pm_machine.h`, `tests/header_matches.rs`) | `crates/machine/km-machine-ios` | The `staticlib` shim: the C surface, `guard`, `read`, `SDL_main` calling `run_on_phone`, the header test | `pm_machine_open_package` is `km_machine_open_package` (2026-12-05); the picker is handed down with `pm_machine_set_package_picker` rather than called from a shell Rust attaches. A `midi` feature in place of `video` |
| `pm-machine-core/src/ioscfg.rs` | `karaokemachine/src/ioscfg.rs` | `publish` and `dirs`, a `OnceLock` of the two folders | No `attach_shell` and no shell to attach; the panic logger is in `phone.rs`, shared with Android, rather than here |
| `pm-machine-core/src/phone.rs` `run_on_phone`, `install_panic_logger`; `pm-machine-core/src/lib.rs` `install_logging`; `pianomachine/src/lib.rs` `run_on_phone` | `karaokemachine/src/lib.rs`, its Android and iOS section | One mobile entry point for both platforms, a logging `Once` | No log tap, no Android steps yet; the settings stand in for the command line and the API is off; the apps' `run_on_phone` in their own `phone.rs`, which only the phones compile (2026-12-07) |
| `crates/platform/pm-osopen` (2026-12-02, KM `e153cb2`; was the Package Builder's `browser.rs`) | `crates/platform/km-osopen` | Whole: `open`, `open_url`, the Windows quoting and its tests | Module docs name PianoMachine's two callers; the raw argument, `CREATE_NO_WINDOW` and the Windows-only tests in `windows.rs`, the plain argument and its test in `other.rs` (2026-12-07) |
| `pianomachine/src/lib.rs` `open_packages_folder`, `FILE_MANAGER` (2026-12-02) | `karaokemachine/src/display.rs` `show_packages_folder`, `FILE_MANAGER` | F10 shows the packages folder, made first if missing; not on iOS or Android | On the event loop rather than a thread; a failure goes on the song list's line or the song screen's notice. No Ctrl+F10 rescan: adding a package reads the catalog again |
| `pm-machine-core/src/opened.rs` `place_package`, `free_name`, `sweep_superseded` (2026-12-02, KM `e153cb2`) | `karaokemachine/src/dropped.rs` `place`, `free_name`, `sweep_superseded` | The copy named by the package, a same-id file replaced, another stepped over to `-2`…, `.part` then rename, older files of the package swept from the packages folder | No `debug.packages` or linked-package admission; the same bytes again copy nothing; a refusal is a catalog sentence |
| `pm-machine-core/src/opened.rs` `open_package`, `take_opened`; `lib.rs` `App::ask_package_file` (2026-12-05) | `karaokemachine/src/opened.rs`; `display.rs` `choose_package` | The static queue a file dialog or the iOS picker fills and the main loop drains into the drop's installer; SDL's dialog on the package type, several at once, one open at a time | A dialog failure is logged rather than reported on a channel; the dialog starts in the downloads folder |
| `ports/machine/ios/PianoMachine/main.m` `pm_show_package_picker`, `PMPackagePicked` (2026-12-05) | `ports/machine/ios/KaraokeMachine/KMPhoneShell.m` `choosePackage`, `documentPicker:didPickDocumentsAtURLs:` | `UIDocumentPickerViewController` on the package type, as a copy, several at once, each to the open-package export | A C function handed down and presented over the top view controller, with its delegate kept as the picker's associated object, rather than a method of a shell object |
| `pm-machine-core/src/opened.rs` `dropped_path` | `karaokemachine/src/display.rs` `dropped_path` | A `file://` URL from SDL's UIKit drop into a path, decoded as bytes | The escape is read with `from_str_radix` after a hex-digit check rather than by hand |
| `ports/machine/ios/project.yml`, `PianoMachine/main.m`, the asset catalog | `ports/machine/ios` | The XcodeGen spec, the folders, the audio session, `SDL_RunApp` | iPad only; no ffmpeg include, web view, local network or `KMPhoneShell`; `CoreMIDI` linked and a Bluetooth usage line; MIDI files opened as an alternative; the bundle version expanded from `PM_VERSION`, not a copy |
| `crates/machine/pm-pocket-ios` (2026-12-06) | `crates/machine/km-machine-ios`, through `pm-machine-ios` | `pm-machine-ios`'s shim for Pocket: the same five exports, `SDL_main` calling `pm_pocket::run_on_phone`; its header test reads `pm-machine-ios`'s header | No header of its own: both archives export `pm_machine.h`, so one `main.m` starts either app |
| `ports/machine/ios/project.yml` `PianoMachinePocket` (2026-12-06) | `ports/remote/ios/project.yml` (KM Remote, an iPhone app) | The short home-screen name ("KM Remote", "PM Pocket"), `UILaunchScreen`, portrait and both landscapes | A second target of the machine's project over the same `main.m`, rather than a project of its own; the package type imported, not exported |
| `tools/port/machine/ios/{build,assets}.sh`, `tools/port/font.sh` | `tools/port/machine/ios/{build,assets}.sh`, the font pin in `tools/setup/fetch-assets.sh` | The checks, the two slices, the xcframework, the unsigned compile; DejaVu Sans 2.37 with its digests | No ffmpeg; `--ipa` (2026-12-02) refuses a build without MIDI rather than without video, and writes `dist/ipa/ios`; `--sim-only` compiles the app for the simulator; the font is fetched by the scripts themselves, and no bank is staged. The pin and the cached fetch moved to `tools/port/font.sh` (2026-12-07), sourced by the iOS and Android `assets.sh` |
| `tools/dist/common.sh` `dist_ipa` (2026-12-02) | `tools/dist/common.sh` `dist_ipa` | The `Payload/` zip made with `ditto` | None |
| `.github/workflows/release.yml` `ios` job (2026-12-02) | its `ios` job | A macOS runner building the unsigned `.ipa` with no secret | One `.ipa`, not two; no asset cache, as nothing is fetched but the font |
| `tools/port/machine/ios/install.sh` | the deploy notes in KaraokeMachine's `ports/machine/ios` | The signed `xcodebuild` and `devicectl` install and launch | A script rather than notes |

### The Android apps (`pm-machine-android`, `pm-pocket-android`, `pm-androidlog`, `tools/port/machine/android`)

Copied 2026-12-07 from KaraokeMachine at `4874361` (`pm-androidlog` at `45c5542`, `km-androidlog`'s last change). The plan is
[`docs/plans/android.md`](../plans/android.md).

| PianoMachine | KaraokeMachine | Copied | Changed |
|---|---|---|---|
| The `sdl3` split in `pm-ui`, `pm-staff`, `pm-display`, `pm-machine-core`, `pianomachine` and `pm-pocket`'s `Cargo.toml` | `km-display`'s and `karaokemachine`'s `Cargo.toml` | The workspace's static SDL off Android, a shared `build-from-source` SDL on Android, declared in every crate naming `sdl3` | No Tizen arm, so the `cfg` is plain `not(target_os = "android")`; `sdl3-ttf-sys` stays one unconditional entry, as it only turns HarfBuzz and plutosvg off |
| `crates/machine/pm-machine-android`, `crates/machine/pm-pocket-android` | `crates/remote/km-remote-android`'s shape; `JNI_OnLoad` from `karaokemachine/src/androidctx.rs` | A `cdylib` per app, everything behind `cfg(target_os = "android")`, an empty library on a desktop; `JNI_OnLoad` returning JNI 1.6 | Built on `pm-machine-ios`'s and `pm-pocket-ios`'s shims, not on a WebView server: `SDL_main` calling `run_on_phone` in a panic guard, a `midi` feature. `JNI_OnLoad` hands the `JavaVM` to `pm_machine_core::androidctx::on_load` and needs no `jni` crate itself |
| `tools/port/ndk.sh` | `tools/port/ndk.sh` | Finding the NDK (the Gradle pin first, then the newest), its POSIX path, the toolchain file, `NDK_BIN`, `ndk_triple` | No GNU make (only ffmpeg wanted it); API 29, not 26; `ANDROID_NDK_ROOT` honored and macOS's and Linux's default SDK folders; the pin is read from `build.gradle.kts`; `arm64-v8a` and `x86_64` only. Also finds the SDK for Gradle (`sdk_require`, so no `local.properties`), adb (`sdk_adb`), and checks `JAVA_HOME` is a JDK 17 or 21 (`java_require`, KaraokeMachine's `_java-home` task, with the version read) |
| `tools/port/machine/android/build.sh` | `tools/port/machine/android/build.sh` | `cargo ndk -P`, Ninja and the NDK's toolchain file, the checks first, the report of what was built | Both apps' crates in one cargo run, both ABIs at once; no ffmpeg, no armv7, no video flag; `--no-midi` in its place. The four build fixes and the static-bionic `-L` are comments, and a `-L` in `RUSTFLAGS` is refused |
| `tools/port/machine/android/stage.sh` | `tools/port/machine/android/stage.sh` | SDL's two found in the build-script folders, the copy, the pruning of ABIs this run did not build | A folder per flavor (`app/src/<flavor>/jniLibs`), not `src/main`, so an APK carries one app; no ffmpeg or television warning; the NDK's `llvm-readelf` fails the staging unless `JNI_OnLoad`, `SDL_main` and the shell's two natives are exported, `libc.so` and `libSDL3.so` are needed, and every needed library is staged or the system's; `libc++_shared.so` staged only if needed |
| `build:android:native` in `Taskfile.yml` | its `build:android:native` | `build.sh` then `stage.sh`, `RELEASE` and `ARM64` | No `NO_VIDEO`; `assets.sh` runs in `apk.sh` instead, as the step before Gradle |
| `build:android`, `build:android:pocket`, `_java-home` in `Taskfile.yml` (2026-12-07) | its `build:android`, `build:android:gradle`, `_java-home` | The JDK checked first, then the native half, then Gradle's POSIX `gradlew` through bash with `-p`, on every platform | Gradle runs from `apk.sh`, which adds the version and the SDK, rather than from the Taskfile; a flavor per app (`pocket`, `machine`) in place of `flat` and `headset`; `_java-home` reads the JDK's version too (`java_require`). `install:android:pocket` has no counterpart there: it is `install:ios:pocket`'s shape over adb |
| `tools/port/machine/android/assets.sh` (2026-12-07) | `tools/port/machine/android/assets.sh` | Staging into `app/src/main/assets`, the `MANIFEST` of `size<TAB>path` lines, sorted, written last, itself left out | Only the font (from `tools/port/font.sh`), no asset tree, remote page or ffmpeg license, so no `check-assets.sh` and no bank warnings; the sort is `LC_ALL=C`, and the manifest is written beside the folder and moved in |
| `tools/port/machine/android/apk.sh`, `install.sh` (2026-12-07) | `build:android:gradle` in its Taskfile; `tools/port/machine/ios/install.sh` | `gradlew -p ports/machine/android assemble<Flavor><Type>` through bash; adb `install -r` and `am start` | Scripts of PianoMachine's own: `apk.sh` passes Cargo.toml's version as `-PappVersion` and exports the SDK; a release build is copied to `dist/apk/android` under its release name, where KaraokeMachine's `release.sh` renames from Gradle's folder; `install.sh` explains `INSTALL_FAILED_UPDATE_INCOMPATIBLE` |
| `ports/machine/android` (2026-12-07) | `ports/machine/android` | The Gradle project's shape: one `app` module, flavors over a shared `src/main`, SDL's template manifest attributes (`singleInstance`, `configChanges`), the theme, `MainActivity.getLibraries()`, the readable check that a flavor's libraries are staged, hooked before `merge*JniLibFolders`, AGP's default uncompressed libraries | Kotlin and Kotlin DSL with a version catalog, AGP 9.4.1 with built-in Kotlin and Gradle 9.6, not Java, Groovy and AGP 8.7; flavors `pocket` and `machine` (ids `.pocket` and none) with `jniLibs` per flavor, not `flat` and `headset` over `src/main/jniLibs`; `MainActivity` names the libraries and offers audio focus and `sendToBack` (no phone shell; its documents are the row below), the flavor's from `BuildConfig`; the manifest asks for `INTERNET` and Bluetooth MIDI's permissions and leaves touch and MIDI optional (no multicast, Wi-Fi, leanback, banner or controllers; the USB filter and package intents are rows of their own); version from `-PappVersion`, not written in; release signing as below; the assets' `MANIFEST` checked too; lint on, warnings as errors, SDL's Java ignored |
| `MainActivity.kt`'s documents and the manifest's `VIEW` filters, `pm-machine-core`'s `opened::hand`, `opened::refusal` and `androidctx::choose_package` (2026-12-07) | `MainActivity.java`'s `onCreate`, `onNewIntent`, `choosePackage`, `onActivityResult`, `stage`, `sweep` and `displayName`, its manifest's two `VIEW` filters | The launch intent swapped for a bare `MAIN` before SDL reads it; `onNewIntent`; `ACTION_OPEN_DOCUMENT` on every type under its own request code; staging into `incoming` as a `.part` renamed when whole, swept before each choice; the display name with separators taken out; refusing by name before reading | Kotlin; a MIDI or KAR file is staged and played too, with an `audio/midi` filter; the path reaches Rust through `nativeOpen` into a queue the main loop drains, not SDL's drop, which is lost before `SDL_Init`; Install is called from Rust through the package picker iOS publishes, not from a phone shell; the app refuses a wrong name itself (`open-not-song`) |
| The manifest's `USB_DEVICE_ATTACHED` filter (2026-12-07) | its manifest's filter of that name | Offering the app when a USB device is plugged in | With a `usb_midi.xml` device filter on MIDI Streaming interfaces, where KaraokeMachine's matches any device; for MIDI keyboards, not game controllers. The Bluetooth MIDI dialog has no counterpart there |
| `ports/machine/android/app/src/main/java/org/libsdl/app`, `app/proguard-rules.pro` (2026-12-07) | the same files, vendored there from SDL | SDL's Java and ProGuard rules, verbatim | Taken from SDL 3.4.22, the `sdl3-src` crate in `Cargo.lock`, rather than from KaraokeMachine's copy, so the Java matches the `libSDL3.so` built beside it |
| `crates/platform/pm-androidlog` | `crates/platform/km-androidlog` | `Logcat` (a `MakeWriter` taking the logcat tag), `LogcatWriter`, `drain_lines` and its tests, the `__android_log_write` sink and its desktop stub | No `install_panic_logger`, so no `tracing` dependency: `pm-machine-core`'s `phone.rs` has the panic logger, shared with iOS, and it reports through `tracing` already. Docs name the app and Pocket as the two tags' owners; the logcat sink in `android.rs` and its desktop stub in `other.rs` (2026-12-07) |
| `crates/machine/pm-machine-core/src/androidctx.rs` | `crates/machine/karaokemachine/src/androidctx.rs` | The `JavaVM*` kept from `JNI_OnLoad`, SDL's Activity promoted to a never-released global reference, both handed to `ndk-context` once (`Once`), reported rather than failed; `ndk-context` `=0.1.1` and `jni` `=0.22.4` pinned to what cpal resolves | In `pm-machine-core`, shared by both apps, and compiled everywhere (a no-op `publish` off Android) so `task check` covers it; `JNI_OnLoad` itself stays in each app's `cdylib` and calls `on_load`. The pin covers midir too (its `jni-min-helper`), and `publish` runs in `phone::run_on_phone`; everything Android compiles (`publish`, `call_activity`, the shell's screens, `handed`, and `publish_shell` and `send_to_back` taken out of `phone.rs`) in `androidctx/android.rs`, no-ops in `androidctx/other.rs` (2026-12-07) |
| `crates/machine/pm-machine-core/src/androidassets.rs` | `crates/machine/karaokemachine/src/androidassets.rs` | The APK's `MANIFEST` of `size<TAB>path` lines, assets read through `SDL_IOFromFile` (`IOStream`) and `io::copy`, skipped when the installed manifest matches, the size checked, the manifest withheld on any failure so the next start retries, files that left the manifest removed, unsafe paths refused (`Entry::parse`, `departed`, `is_safe_asset_path`) and the tests of those | In `pm-machine-core`, shared by both apps, called from `phone::run_on_phone` after `androidctx::publish`; unpacks into `assets` under `folders::device_dirs`' internal folder rather than a `Paths::asset_dir`, with no overlay folder to guard; `unpack` compiled everywhere and a no-op off Android, like `androidctx::publish`; the pure parts `pub` (and an `entries` helper) so the desktop build has no dead code, where KaraokeMachine's Tizen build used them; tests on the font's paths, not the SoundFont's and wallpapers'; the unpacking in `androidassets/android.rs`, a no-op in `androidassets/other.rs` (2026-12-07) |
| The Android branch of `candidates` and the `/system/fonts` fallbacks in `pm-ui/src/text.rs` | `karaokemachine`'s `Paths::asset(FONT_SUBPATH)`, handed to `km-display` as the preferred font | The font unpacked from the APK, looked for in the unpacked asset folder | DejaVu Sans, not `fonts/karaoke.ttf`; `pm-ui` asks SDL for the internal folder itself (`SDL_GetAndroidInternalStoragePath`) and looks under its `assets`, rather than the app handing a path down; iOS and Android share one branch over a `bundled_root`; Noto Sans and Serif CJK and Noto Sans Thai (and its UI and serif cuts) from `/system/fonts` join the fallback chain |
| `install_logging_as` and the `log_tag` of `phone::run_on_phone` in `pm-machine-core` | `karaokemachine`'s `install_logging` over `km-androidlog` | `pm-androidlog`'s `Logcat` as the writer on Android, no ANSI colors and no time | The tag is the caller's: `pianomachine` for the app, `pm-pocket` for Pocket; `install_logging` keeps the app's tag; the subscriber in `logging/android.rs` and `logging/other.rs` (2026-12-07) |
| `folders::device_dirs` and its `android` module in `pm-machine-core/src/folders.rs` | `android_internal_storage` and `android_external_storage` in `karaokemachine/src/settings/paths.rs`, and `Paths::discover`'s Android branch | `SDL_GetAndroidInternalStoragePath` for the private folder, `SDL_GetAndroidExternalStoragePath` for the public one, the write bit of `SDL_GetAndroidExternalStorageState` | Shaped as iOS's two folders (`ioscfg::Dirs`): settings, song lists and Colombo in the internal one, `packages` and `Views` in the external one, which is not a second packages folder as KaraokeMachine's is; an external folder that cannot be written is replaced by the internal one rather than scanned read-only; Android's `device_dirs` in `folders/android.rs`, iOS's and the desktop's in `folders/other.rs` (2026-12-07) |
| `crates/machine/pm-machine-core/src/audiofocus.rs`, `ports/machine/android/app/src/main/java/com/rrgmc/pianomachine/AudioFocus.kt`, `MainActivity`'s `requestAudioFocus` and `abandonAudioFocus` (2026-12-07) | `karaokemachine/src/audiofocus.rs`, `AudioFocus.java`, its `MainActivity`'s two methods | `Change`, `from_code`, `action` and its owed flag, the atomic the listener stores into, `request` answering yes when Java cannot be reached, `abandon`; the `AudioFocusRequest` for `USAGE_MEDIA`, not paused when ducked, the listener on the main looper, the `held` flag | No Tizen half; `Command` of its own in place of km-api's `TransportCommand`; a `Focus` holding `held` and `owed`, settled once a frame by both apps, which gives the focus back when the song is paused and on leaving the screen (`leave`), with its frames tested; the JNI call is `androidctx::call_activity`, shared with `phone::to_back`; the listener's export is in each app's `cdylib` (`ffi.rs`), not the rlib; Kotlin, the native an instance method; Android's half in `audiofocus/android.rs`, the stand-in in `audiofocus/other.rs` (2026-12-07) |
| `build.gradle.kts`'s release signing, `apk.sh`'s key file (2026-12-07) | its `app/build.gradle`'s `KM_ANDROID_KEYSTORE`; TickTapDrum's `keystore.properties` | The keystore from the environment, the key password defaulting to the store's, a named-but-missing keystore an error, the debug key otherwise | `PM_` names and a required alias; TickTapDrum's local properties file as the fallback, named `keystore.local.properties` (ignored by `*.local.*`), and found in the main checkout from a worktree |
| `tools/port/apk-signer.sh` (2026-12-07) | `tools/port/apk-signer.sh` | Naming the signer of an APK with the SDK's newest `apksigner` (both label forms), `--cn` alone, a missing `apksigner` said | `PM_ANDROID_KEYSTORE` in the debug-key line; run once per APK from `apk.sh` after a release build |
| `release.sh`'s `android` platform and `check_apks`, `release.yml`'s `android` job (2026-12-07) | its `release.sh`'s apksigner check, its `android` job | A debug-signed APK refused by `release.sh` and nowhere else, as is one with no `apksigner` to check it; the keystore decoded from a secret into the runner's temporary folder, the job failing without it; the NDK installed at the version Gradle pins | Secrets named as the owner's other Android repositories (`ANDROID_KEYSTORE_BASE64` and three more), all four read into the `PM_ANDROID_*` variables; Temurin 21, not 17; no ffmpeg, armv7, headset or remote; `arm64-v8a` only; the APKs come staged by `apk.sh` rather than renamed in `release.sh` |

## Layout and names only

These follow KaraokeMachine without copying code: the crate folders (`crates/song`, `playback`,
`machine`, `platform`, `tools/cmd`), the `docs/` split into decisions, architecture, plans and
research (edef875), and KaraokeMachine's names in general, with US spelling in place of its UK
spelling except in data the two products both read (d8b9949). `pm-midi` comes from TickTapDrum's
`dm-midi`, not from KaraokeMachine (d8e6e1c), and so does its Active Sensing watch,
`pm-midi`'s `liveness`. Its output level (`pm-midi`'s `level`) is this app's own: neither product
has one.

## Toward a shared library

What the list says about sharing, roughly from easiest to hardest:

- **Could be shared almost as they are**: `pm-locale` (only comments differ), the Package Builder's
  `style.css`, `ui.js` and htmx, `pm-osopen`, and the window code (`build.rs`, `desktop.rs`), once
  the two products agree on tray and menu bar.
- **Could be shared once the lyric model is shared**: the lyric clean-ups (`redact`, `spacing`,
  `notices`, `recase`, `annotations`), the encoding decoder, and the lyrics suitability. They need
  one time base (ticks with a tempo map, or microseconds) and one `LyricLine`, and KaraokeMachine's
  `ANALYSIS_REVISION` would then cover PianoMachine's packages too. It is the largest piece of work,
  since each product cleans the words a little differently (PianoMachine drops banners at both ends
  and lines that were only contact details), and the most valuable.
- **Could share a core with options**: `pm-api`'s server guard, discovery payload and the shape of
  its `Controller` seam, if the two APIs keep the same paths; the fixes (the same JSON; the recenter wait as a parameter)
  and the container (PianoMachine without linked entries).
- **Better kept apart**: the curation database, its filter and the Builder's handlers, views and
  templates, which follow KaraokeMachine's shape but hold each product's own columns and pages, and
  `pm-ui`'s text, which kept only the font chain and a smaller texture cache.
