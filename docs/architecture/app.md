# The app

> Part of the [architecture notes](../ARCHITECTURE.md). Product decisions live in
> [`docs/decisions/`](../decisions/); this file says how the thing is built.

`crates/machine/pianomachine` joins the other crates: one window, one event loop, two screens.
PianoMachine Pocket, `crates/machine/pm-pocket`, is a second app over the same machine; it is at
the end of this note.

Everything is in the library (`src/lib.rs`, `pianomachine::main`); the two executables are a line
each on it, because `#![windows_subsystem]` belongs to a binary's crate root. `pianomachine`
(`src/main.rs`) is GUI-subsystem on Windows, so a double-click opens no console, and
`pianomachine-console` (`src/bin/`) keeps one for `--help` and the log; `default-run` makes
`cargo run -p pianomachine` the first. `build.rs` puts `icon/pianomachine.ico` in the Windows
executable, and the window gets the same drawing at run time from `pm_display::set_window_icon`
(`pm-display/src/icon.rs`, drawn at 64 pixels; a failure only warns).

## What lives where: `pianomachine` and `pm-machine-core`

**What a second app needs is in `crates/machine/pm-machine-core`** (2026-12-06), so PianoMachine
Pocket ([the decision](../decisions/foundations.md#pianomachine-pocket-is-a-second-app-for-playing-along))
depends on it rather than on the full app. It is a library of modules, each `pub` and documented,
and draws no screen of its own; its `midi` feature is what `pianomachine/midi` turns on.

| `pm-machine-core` | What |
|---|---|
| `settings.rs` | `settings.json` (`Settings`, `Settings::load`, the sections, `WindowRect`, `FavoriteFolder`), and Pocket's `pocket-settings.json` read into it once (`Settings::read_taking_pocket`) |
| `song_lists.rs` | `song-lists.json`, Recent and the favorites folders, which the app and Pocket share (`SongLists`, `Edit`) |
| `folders.rs` | the data folder, `packages`, `soundfonts`, `package_dirs`, the song folder open |
| `bank.rs`, `fetch.rs` | the bank to start with, the same in both programs (`start`: `chosen_path`, given, set in Settings, or Colombo; the bundled bank's notice or problem; Colombo's download), reading it (`load_soundfont`, `choose_soundfont`, `Loading` on a thread, `Remember`), Colombo's place and download |
| `audio.rs`, `practice.rs`, `clock.rs` | the device lost and opened again, the practice aids as `Command`s, the song's time for the screen (`Clock`) and `FrameMeter` |
| `midi.rs` (`midi`) | `MidiState`, the port lists and their tags |
| `opened.rs`, `pick.rs`, `song_folder.rs` | a package added or a song opened from outside, the queue Install and iOS fill, a file picked and scored, the folders of loose files |
| `prepared.rs` | a song made ready to play (`Prepared`: its notes, its parts, the `Curation` it was prepared from, its id): from a package's entry, a loose file with the Builder's suggested parts (`read_file`), a song of the list (`read_listed`), a package's first (`first_of_package`); `song_hash`, `busiest_part`, `singing_parts` |
| `browser.rs`, `favorites_menu.rs`, `backup.rs`, `song_language.rs` | the song list's state: the query and filters, Recent, Favorites and their folders, their backup, the songs' languages |
| `song_list.rs` | the song list itself (`SongList`): the catalog, its check, the lists opened from it, the system's dialogs, what a click or a key does there, and its picture through `pm-display`; what only an app can do it tells as `Told` |
| `words.rs`, `language.rs`, `i18n/` | the catalogs (the full app's too, for now), the language spoken and its list |
| `window.rs`, `form.rs`, `touch.rs`, `pacing.rs` | SDL started and the window opened (`start`), a frame written to a file (`save_frame`), the window's place remembered, its safe area (`safe_area`, `SDL_GetWindowSafeArea` in the crate's second `unsafe` block; `safe_area_pixels`, and `draw_in` to draw in a room of it); its size, touch sizes and a faked safe area chosen at run time (`Form`: `--window`, `--touch`, `--phone`, `--safe-area`, `Insets`, whose `room` is what they leave of a window); touch gestures, when to draw |
| `ioscfg.rs`, `phone.rs`, `lib.rs` | the iOS container's folders, the run on a device (`run_on_phone`, the panic logger), `install_logging` |

**`pianomachine` keeps the full app**: `lib.rs` (the command line, `App`, `Loaded`, the event loop,
the screenshot), `bank.rs` (what the Settings panel does with the bank), `views.rs` and
`views_menu.rs` (song views), `machine.rs` (the API's controller) and `register.rs`. Its `lib.rs`
names the core's modules with `use`, so `crate::words`, `crate::settings` and the rest read as they
did. The file names below are the module's, in whichever crate holds it.

**The song list is one `SongList` in both apps** (2026-12-06). The full app's `App` holds it as
`songs`, hands it the clicks, keys and the frame's dialogs with the settings to remember in, and
after each call does what it told (`App::heed`: a notice, a problem, back to the song, a song to
open). Pocket's loop does the same. The lists over every screen that are the app's own (the
languages spoken, Views, the MIDI ports) stay in the app, drawn over the song list's.

**Both apps' song lists keep inside the window's safe area** (2026-12-07). Each lays the list out
in a room, the safe area in whole pixels (`Insets::room`, Pocket's `songs_rect`, the app's
`App::songs_rect`), draws it there through SDL's viewport (`window::draw_in`), and takes its
presses, pointer and scroll-bar drags back into that room (`in_songs`) before the song list reads
them; the clear still fills the window, so the edges are the list's background. The safe area is
read in the canvas's pixels (`window::safe_area_pixels`: the system's in window points, or
`Form::safe_area` when faked, scaled by the canvas's pixels a point, which on Android is 1 whatever
the display's scale). The app reads it from the window at each layout, Pocket at each frame, so a
turn of the device or a change of its bars (Android draws apps edge to edge from API 35) lays the
list out again; on a computer it is the whole window and nothing moves. **The full app's song
screen does not keep the safe area yet**: its stage, bars and panels still fill the window.

**A song is prepared once, for both apps** (2026-12-06): reading it from its package or its file
and grouping its notes into parts is `prepared::Prepared`, and the full app's `Loaded` (the song
with its parts' switches, lanes and views) is made from one (`impl From<Prepared> for Loaded`),
as Pocket's `All` is. The full app's opening a song of the list, a loose file, a song the API
sent and a screenshot's package all go through it.

Still in `pianomachine` and tangled with its screens, for Pocket to take or split when it needs
them: the command line (`Args`, `parse_args`), audio and MIDI opened in `run` (`App::open_audio`,
with MIDI's queues), the rest of `Loaded`, and `App`'s bank download handling. Pocket opens its
output without MIDI for now (`pm_pocket::player`).

## Starting

1. Parse the command line (`--soundfont`, `--packages`, `--play`, `--part`, `--mute`, `--solo`, `--lane`,
   `--drums`, `--speed`,
   `--transpose`, `--loop`, `--metronome`, `--no-count-in`, `--click-volume`, `--lyrics`, `--note-names`, `--colors`, `--screenshot`,
   `--search`, `--at`, `--api-port`, `--no-api`, a song; with the `midi` feature also `--midi-out`, `--midi-in`,
   `--midi-thru`, `--held` and `--port-list`; `--locale` and `--language-list`). `PM_SOUNDFONT` and
   `PM_PACKAGES` fill in what is not given. Then the language is set (below), before any word is
   said.
2. Open the window (`pm_machine_core::window::start`: where it was left, else 1280×720, or the size
   `--window` or `--phone` gives; resizable, high pixel density, with the app's icon) and load the
   font at 20 pt times the display scale, and the lyrics' font at 1.6 times that. The touch sizes
   are the device's unless `--touch` or `--phone` chose them.
3. Work out the package folders and scan the catalog. The data folder comes from `directories`'
   `BaseDirs::data_dir`, with `PianoMachine` (`pianomachine` on Linux) and `packages` under it,
   created when missing.
4. Load the SoundFont, kept in `App::soundfont`: the one set (`--soundfont`, `PM_SOUNDFONT`),
   else the file chosen in Settings (`Settings::soundfont`), else Colombo when it is in the data
   folder's `soundfonts` folder, else `pm_bank`'s (`choose_soundfont`), all in the core's
   `bank::start`, which Pocket calls too. With none set and no
   Colombo (and no `--no-download` or `--screenshot`), `fetch::Downloader` downloads Colombo on a
   thread of its own, at once on every platform (Settings' Download starts it again, `bank.rs`);
   each frame `App::poll_fetch` puts its progress in `App::bank_notice`, and
   once the thread has checked and loaded it, sends it to the player (`set_soundfont`, which
   brings the new synthesizer to where the song is) and keeps it in `App::soundfont`. The bundled
   bank's notice (a line for why, a line for Colombo and how to set a bank) is a problem, on both
   screens, when a bank was set and did not load, and otherwise `App::bank_notice`, shown on the
   browser only so the song's screen keeps its "Press Space to play". It is chosen before a
   screenshot too, so the browser's shows the notice. Then open the audio output with `App::open_audio`. With the `midi` feature the output is opened with its MIDI queues
   (`AudioOutput::open_with_midi`) and the MIDI thread is started on them, choosing the ports
   given. Problems from any step are kept and shown, not fatal; no device leaves the song waiting
   for Play to try again (below).
5. Start the API (`pm_api::Server`) on `127.0.0.1:7370`, or the `--api-port` given, with a
   `machine::Machine` over the catalog's song count; `App::orders` keeps the channel it sends on.
   A port that will not bind leaves the API off, with a notice. Not with `--no-api` or a
   screenshot. See [`api.md`](api.md).
6. Open the file given, if any, as a dropped one is opened (`App::open`, `opened.rs`): a `.pmpkg`
   is added (copied into the packages folder unless a folder the catalog reads holds it already,
   named by `PackageMeta::file_stem`, replacing an older version of the same package and removing
   its other files there, never over another package's; then the catalog is scanned again and the browser
   shown with a line naming it), anything else is loaded as a loose song. On macOS a double-clicked
   file arrives the same way, as SDL's drop event.

`--register` and `--unregister` (`register.rs`, over `pm-register`) are done during parsing, like
`--help`, and exit before any window: they associate `.pmpkg` with this executable for the current
user. See [`releases.md`](releases.md#file-associations-pm-register).

`--screenshot OUT.bmp` draws one frame and exits before audio is opened: the song at `--at`, or the
browser searching `--search` when no song is given. The practice aids, lyrics and color options
given apply to it, so they can be checked too. `task screenshot` wraps it (options after `--`); it
is how changes to the screens are checked without a person at the window.

## The language

`words.rs` (in `pm-machine-core`) holds the app's Fluent catalogs (`i18n/en.ftl`, `i18n/pt-BR.ftl`) and **the one locale
the whole window speaks**, in a static (`words::set_locale`, `words::locale`): sentences come from
all over the app (MIDI, the sound device, the practice aids, the bank download), so `say(id)` and
`say_with(id, values)` read it rather than have it threaded through each. `pm-display` stays
stateless: the locale rides on its `Overlay`, `BrowserView` and `HelpSheet`, and it words its own
labels from its own catalog. `pm-midi` says no sentence: a port's `Notice` and status `Tag` are
values the app words.

The locale is `--locale` for the run, else `locale` in `settings.json`, else the system's
(`words::system_locale`: the first of SDL's `SDL_GetPreferredLocales` that `Locale::best_match`
answers, read through `sdl3::sys` in the crate's one `unsafe` block), else English. **Ctrl+L**
opens `language::LanguageList` over either screen (`App::language_key` and `App::language_click`
take every key and left click while it is open, before the screen's own); a pick sets the locale,
writes the setting (`None` for the system's line) and says so in the new language. The next frame
is drawn in it; strings already kept (a notice, the start's problems) stay as they were said.

The General MIDI instrument names have a catalog of their own (`i18n/instruments/`, `gm-0` to
`gm-127` and `gm-drums`, the English one held equal to `pm_song::GM_PROGRAMS` by a test).
`words::instrument_name` says a part's name in the app's language, or in English while
`display.translate_instruments` is off (Ctrl+Shift+L, `--instrument-names`), when the name is a
General MIDI one, with or without the number `pm-song` adds to a repeated one; any other name is
left as it is. `Loaded::part_lines` passes every part's name through it.

Each catalog's tests check that both locales hold the same keys, that every key the source quotes
(by its prefix: `keys-`, `songs-`, `midi-`, …) is in the catalog, and that none is left unused.
The last two are `pianomachine/tests/words.rs`, which reads both crates' sources; it also
checks that a plural's `[one]` says its number (`{ $count } song`), never a written 1, since
Portuguese and French take 0 as `one` too.

## Two screens

`App.browsing` says which is shown; with no song loaded it is always the browser.

- **The browser** (`browser.rs`, `Browser`): the query, the filter, the matching songs (indices
  into the catalog), the selected one and the first in view, always the first of a line of the
  `Grid` the layout gives; and the songs opened last and the favorites folders (`folders`,
  `FavoriteFolder`: a name and its songs), by `pm_pkg::CatalogSong::key` (the MIDI file's content
  hash, else the package's id and the song's number). Recent (at most `RECENT_MOST`) and the
  folders are kept in `song-lists.json` beside the settings file (`song_lists::SongLists`, held by
  `SongList::lists`), which the app and Pocket share on a computer; each device has its own.
  Every change is a `song_lists::Edit`, by song key and folder name, which `SongLists::apply`
  makes on a fresh read of the file under `song-lists.json.lock` and writes through a temporary
  file of the process's and a rename; `Browser::set_lists` then takes the file's lists, keeping
  a folder's filter by name. `SongList::reload_lists` reads the file again and takes it when its
  text differs from what the app last read or wrote (not by modified time and length: two writes
  of one length within one clock tick look alike), which the apps call on showing the song list and on `FocusGained`. At the
  start `SongLists::open` moves what the settings file held (`Settings::recent`,
  `favorite_folders`, and through `Settings::take_favorites` the flat `favorites` list of earlier
  builds, now read and never written) into the file, merged into one the other app made, and
  writes the settings without them; there is always at least one folder. **The first folder,
  made when there is none, is stored unnamed** (`FavoriteFolder::first`, an empty `name`) until
  the person renames it, and every place that shows a folder's name says it through
  `FavoriteFolder::shown_name`, from the catalog's `favorites-first-folder` (`song_lists::FIRST_FOLDER`)
  in the language now: before, it was made with that word as its name, so a file made in English
  said "Favorites" in Portuguese, and kept saying it after a change of language. Edits still go
  by the stored name (empty for it); a rename to the name it shows changes nothing, and a new
  folder never takes that name (`unused_name` counts it). Data from before is taken over once,
  where it is read: a `song-lists.json` before shape 3 and the settings' `favorite_folders`
  make every folder named as the first folder is in any language ("Favorites", "Favoritas";
  `settings::is_first_name`, `adopt_first`) the one unnamed folder, their songs united in it:
  the app and Pocket in two languages each made one, and shape 2 kept the second named beside the
  unnamed one, so English showed two "Favorites" chips (found in 1.9.1). Shape 3 files are taken
  as written, so a folder the person later names "Favorites" stays theirs. The favorites file
  (`backup.rs`, format 2) marks that folder `first` and names it in the
  export's language for a person reading it and for older builds, which go by the name; an
  import puts a marked folder's songs into the first folder here, and a format 1 file's
  folders so named go there too, as above. A screenshot uses
  `SongLists::read_only`. A song taken out under its
  folder's filter stays in view until the filter or the search changes. The star and Ctrl+D call
  `App::toggle_favorite`, which always opens `favorites_menu::Menu::song`, the song's list of
  the folders (on the folder of the filter, under one), drawn as a `ChoiceList` (its `marked`
  lines are the folders the song is in) on either screen, taking keys, clicks and typed names
  before them, as the language list does. A folder's own list, `Menu::folder`, opens from the
  `BrowserHit::FolderMenu` at the end of the shown folder's chip (a `Style::ChipMore` keeps
  room for it, and the folders fold into one chip as if any of them were shown, so choosing one
  moves nothing), from `SongList::right_click` on any folder chip (a long press on a touch
  screen), or the menu key; its Scan line tells the app `Told::Scan` with the folder as kept,
  and the app reads the code into it (`take_link_into`). The third mode, `Menu::receiving`,
  asks where a folder received goes. `backup.rs` writes and reads the favorites file
  (KaraokeMachine's shape) and `backup::merge` adds an imported one to the folders; a folder's
  Import flattens the file into it first (`Document::into_folder`). The save and open dialogs are
  SDL's, asked for once a frame (`ask_favorites_file`, `poll_favorites_file`), for a `FileJob`
  that names its folder as kept, as the folders may change while the dialog is open. Text arrives as SDL text-input events, started
  once for the window, so typing follows the keyboard layout; key events drive the rest. Enter or a
  click calls `open_selected`, which loads the song from its package, puts it first in Recent and
  keeps its key in `App::song_key` for the title row's star.
- **The song**: key events and clicks on the Parts panel set the parts' roles, Space and the arrows
  drive the transport, Esc closes the side panel and nothing more, and Shift+Esc pauses and goes
  back to the browser (Tab returns); with `ON_SCREEN_KEYBOARD`, Esc with no panel open goes back too.

Once the window is up and the catalog scanned, `App::check_songs` starts a thread running the catalog's `Checker`, which
sends each song's `pm_pkg::Checked` down a channel; `collect_checks`, once a frame, records them in the
catalog and drops the channel when the thread is done. `Checked` carries whether the song plays and,
for a song whose package did not say, its two scores, its length and how many parts it has, so a
loose file is worth as much in the list as a curated one. `Browser::rows` gives a song found
unplayable its reason, and the browser draws it dimmed. A browser screenshot checks every song first,
on the main thread, so it shows them.

**The folder of loose files** (`song_folder.rs`) is a package of its own in the catalog, always the
last (`Catalog::folder`; `Catalog::curated_packages` counts the rest, which the packages' chips and
the subtitle use). `App::song_folder` holds the folder read: `--song-folder`, else the first of
`Settings::song_folders`, which the folders list keeps, most recent first, the open one at its head.
Opening or closing a folder rewrites that list and calls `App::rescan_catalog`, which reads the
packages and the folder afresh and starts the check again, since the songs are re-sorted and the
indices the browser holds no longer stand. A folder song opens through `Loaded::suggested`, as a
file picked on its own does, because nobody curated its parts.

`App::show(loaded, title)` is the one way a song becomes current, from a package or a loose file:
it makes the screen, clears the mutes, sends `Load`, and leaves the browser.

## Curated parts or by channel

A song with curated parts (from a package, or sent by the Builder) keeps what it was prepared from
in `Loaded::curation`: the MIDI bytes and the entry, behind `Arc`s, and its `pm_pkg::Grouping`.
`open_selected` gets them with `Package::read` and prepares them with `Loaded::curated`; an
`Order::Play` carries them beside the song the API already prepared. A loose file gets a curation
too: `App::load` makes it an entry with `pm_pkg::spec::suggested_entry` (the automatic fixes and the
suggested parts, as the Builder's scan suggests them) and prepares it with `Loaded::suggested`. Only
when that fails is it loaded by channel with no curation (`Loaded::loose`), so `Loaded::grouping` is
`None` and C only says so (`Controls::by_channel`).

`App::set_grouping` (C, or `ControlHit::ByChannel`) prepares the same
bytes again with `prepare_as` and the other grouping, and shows it through `App::show` with the same
title, with fresh switches, screen and keyboard fit, as any song opens. `App::carry_on` then puts
back the loop and transpose `show` cleared and sends `audio::carry_on_commands` (loop, transpose,
seek to where it was, and Play when it was playing), the tail `restore_commands` also sends after
its `Load`; as a SoundFont change, the switch only silences what was sounding. Nothing is read from
disk again.

## Parts' switches

`Loaded` holds the song, its parts, its `lanes` (`pm_machine_core::lanes::Lanes`: lanes A to F, the
lane each part is on, and the lane it was last on) and each part's own `muted` and `solo`. Anything
that changes them calls `Loaded::lanes_changed` (`App::lanes_changed` adds `sync_mutes` and the
lyrics' row), which makes `Loaded::derived` again: each part's `played` (on a lane that sounds) and
lane index, the effective `muted` and `solo` (`Lanes::muted` and `Lanes::soloed`: a lane's I play
silences its parts, a lane's Solo solos them, besides the parts' own switches), the lanes `ByLetter`
for the screen, which letters are on, and the lane of lyrics' index. `Loaded::shown` passes these:
`lanes = Letter::COUNT`, `lanes_on`, `lane`, `played` (empty while All parts is on), the per-lane
lists, `lyrics_lane`, `grid: Grid::default()`, and `layout`, the lanes' own; the audio's mutes
(`set_mutes`) are the same effective arrays. A song opens with no lane, on All parts with the Lanes
panel open (`OPENING_PANEL`); making lanes never turns All parts off.

**Where the lanes stand lives in `Lanes`** (`Lanes::layout`, a `pm_display::Layout`, see [the
display](display.md)), so it is kept, reset and put back with the lanes. `App::lanes_changed` first
calls `App::sync_layout`, `Lanes::sync_layout` with the stage's size: a lane with no box gets one,
halving the largest, and a box goes once its lane is neither there nor the gone lane kept to come
back; `Lanes::shown` (there and not hidden) is what the boxes close up by. Views keep the tree as
text (`v3::View::layout`, `"layout"`), and `--layout` (`lane_args`, letters only, each a lane the
other options made) sets it after the lanes are built.

**The Stage drags its dividers.** A press on the stage, after the lists, the frame and the panels
have passed on it, goes to `App::stage_press`, in the stage's own pixels: off All parts, a press
within `Screen::DIVIDER_SLOP` points of a divider's gap (`Loaded::divider_at`, over
`Screen::layout_area` with `Screen::BOX_GAP`, the nearest) starts `App::stage_drag` as
`StageDrag::Divider(id)`; mouse motion while it lasts calls `App::drag_stage`, which is
`Layout::drag` through `Loaded::drag_divider`, and the button's release ends it
(`App::end_stage_drag`). A finger is the mouse here: `App::touch_waits` does not hold a press the
stage grabs (`App::stage_grabs`), so the drag starts as the finger lands, as the seek bar's does.

**Arrange** is `App::arrange`, a `pm_display::Arrange` while arranging, given to the screen as
`Shown::arrange` and to the Lanes panel as `LanesView::arranging`. `LanesHit::Arrange` calls
`App::toggle_arranging`: it needs two lanes shown (`Loaded::shown_letters`, else the
`lanes-arrange-two` notice), turns All parts off, and closes the panel when it lies over the stage
(`App::side_width`'s `over`). While arranging, `stage_press` takes every press on the stage through
`Screen::arrange_hit`: *Done* calls `App::end_arranging`; *Shapes* opens the list of shapes
(`App::shapes_open`); a lane's box starts `StageDrag::Lane`, and motion moves its badge and finds
where it would land (`Loaded::drop_target`, `Layout::drop_at` off its own box), which the release
docks or swaps (`Loaded::drop_lane`). The list is `App::shapes_list`, a `ListPopup<ShapesHit>`
the app lays out itself under `Screen::arrange_button(ArrangeHit::Shapes)`, one item per
`Loaded::shapes` (`Layout::shapes` of the lanes shown, the current one checked by `same_shape`
against the layout with the hidden lanes taken out), each with `Lead::Shape` (`shape_picture`,
the shape over a unit box of the stage's aspect); it is tried before the frame, a click off it
closes it, the wheel and a finger scroll it (`App::scroll_shapes`, `App::list_scroll`), and a pick
is `Loaded::set_shape` (`Lanes::set_layout`, then `Lanes::sync_layout` for the hidden lanes). Esc
closes the lists over a panel, then the list of shapes, then ends arranging, before it closes a
panel. `App::settle_arranging` ends arranging, after any change of the lanes, All parts, and each
frame, once fewer than two lanes are shown or All parts is on; a song loaded ends it too. A view's
check (`Loaded::shows`) compares the layout, so a divider dragged, a lane moved or a shape picked
marks the view put back as changed.

The keys act on `Lanes` through `App`: a number key, or Enter on the cursor, is `PartAction::of`
its modifiers. Alone it is `Lanes::toggle` (off its lane, or back on the lane it was last on, else
on a new one), Alt `Lanes::step`, Alt+Shift `Lanes::put_on_new` (refused as `lanes-at-most` or
`lanes-alone`, `refusal`), Shift the part's own Mute and Ctrl its own Solo. `0` takes every part off
its lane (`clear_lanes`), Shift+`0` unmutes and Ctrl+`0` unsolos every part (their own switches; a
lane's stay). Alt+`[`, Alt+`]` and Alt+`0` do nothing now, and `ControlHit::RotateLanes` is ignored.
`App::lane_naming` is the lane whose name is being typed and the text so far (a click on
`Screen::lane_label_hit`, or Alt+N on the cursor's part's lane): it takes every key and the text
events until Enter or Esc, and a click elsewhere keeps it.

`lane_args` reads the lane options by letter, wired into `parse_args`: `LaneArgs::take` reads one of
`lane_args::OPTIONS` (`--lane B:3,4`, `--lane-name`, `--lane-type` with `notes`, `chords`, `chart`,
`detected`, `chord-part` or `lyrics`, `--lane-bass`, `--lane-instrument`, `--lane-clef`, `--i-play`,
`--lane-solo`, `--lane-hide`), refusing a lane given as a number with the letter form,
`--lane-type X:parts` with `detected`, and `--lyrics-lane` with `--lane-type D:lyrics`. `--part`
fills `LaneArgs::played`. `Loaded::switch_from` runs `lane_args::apply`, which builds them on the
song's `Lanes` through `Lanes::restore`, keeping the lanes no option changes: `--part`'s parts go on
lane A unless `--lane` places them, `chords` is the chart when the song has one, else detected, and
what cannot stand (parts on a lane of chords, a second lane of lyrics, a chart or lyrics the song
lacks, a setting for a lane there is not, I play or Solo on a lane that does not sound) is refused,
changing nothing (a screenshot fails, a run says so in a notice); `--mute` and `--solo` set the
parts' own switches.

`Loaded::sounding(now)` says which parts have a note sounding, or started within
`DrumTracks::FLASH_US`, for the panels' lights. `App::drums_always` (D, `--drums`) goes to
`Shown::drums_always`, keeping the row of drum pads shown across the foot of the screen. `Loaded`
also holds the cursor, starting on the busiest part: Page Up and Down call `move_part_cursor`, and
`App::show_part` unfolds the part's lane in the Lanes panel when it is open, else opens the Parts
panel scrolled to it (`PartsLayout::scroll_to`); a part picked on the screen does the same.

## Song views

`views.rs` keeps the views; `views_menu.rs` is the list drawn over the song. A song's id is
`views::song_hash`, the hex SHA-256 of its file's bytes, the Package Builder's song id:
`Loaded::prepared` takes it from the curation's MIDI and `App::load` from a loose file's bytes, so
the same file has the same views in every package and loose. `views::Store` holds one
`<hash>.json` a song (`SongViews`, `serde` with every field defaulted, a file that does not parse
moved aside as `.json.bad`, written through a temporary file) in the views folder:
`views::folder`, which is `PM_VIEWS` when set, else `Settings::views_folder`, else
`views::default_folder` (`PianoMachine/Views` in the documents folder); `PM_VIEWS` set and empty
makes `Store::keeps` false and nothing is read or written. `App::show` loads the song's views into
`App::song_views`, and `App::open_views` loads them again (finding the view put back by its name),
for a folder a cloud drive changes; they are written at once on every change, and a song left
with none has no file.

The files are views schema v3 (`views::v3`, `"views_version": 3`): each view's `lanes` by letter
(`ViewLane`: name, shows, from, drawn, bass, clef, I play, solo, hidden) and its `parts`
(`v3::PartSetting`: name and channels, `lane` as `"A"` or `null`, its own `muted` and `solo`, color,
chord part), and the drum pads; a setting at its default is left out, a name this build does not
know reads as the default, and unknown fields are read past. `v3::View::capture` makes one from
`Lanes` and each part's own switches (`v3::Capture`); `View::lanes` and `View::song_lanes` (each song
part's lane, through what `match_parts` found) give what `Lanes::restore` takes, and `View::restore`
calls it. `match_parts` takes any saved part (`views::Saved`), so it finds a v3 view's parts as it
did an old one's.

A v1 or v2 view (`views::View`: each part's play, mute, solo and 4 × 4 cell, per-cell arrays of
names, hidden, types, bass, instruments and clefs, the lyrics' cell and place, row heights, equal
boxes) is converted by `v3::View::from_old` through `Lanes::from_old`, in terms of the view's own
part list, so `match_parts` maps the converted parts unchanged: a part's role is
`OldRole::of(played, muted)` and its lane number its cell; each cell's settings become a `Lane`,
a `chart` cell a lane of chords from the chart, a `parts` cell (chords from the lane's own parts)
from every part (`detected`), a `chord-part` cell from the chord part; the lyrics on a lane become a
lane of lyrics, on their own cell that cell's, on a cell parts were played on a lane of their own
lettered right after it (cells are doubled for `from_old`, the lyrics taking the odd number). Row
heights, equal boxes and the grid are dropped. A v1 view's 3 × 3 lanes are moved to 4 × 4 cells
first (`View::migrate_v1_to_v2`, `row * 4 + col`). `views::read_view` reads a view of any version
as v3.

`SongViews` holds `v3::View`s: each view in a file is read through `views::read_view` with the
file's `views_version`, and they are written as v3. `Loaded::capture` gives `v3::View::capture` the
lanes and the parts' own switches. `Loaded::switches_of` finds each saved part with
`views::match_parts` (name and channels, else channels, else name, each only when one part
answers), puts the lanes back through `View::restore` (a part it does not find is on no lane), and
when that leaves no lane at all (no part on a lane, no lane of chords or lyrics) puts the busiest
part alone on lane A; it also says how many saved parts were not found. `Loaded::apply` sets them
and turns All parts off. `App::apply_view` switches the grouping first through `set_grouping` when
it differs, which shows the song again where it was, then applies and calls `lanes_changed`.

`Loaded::switches_of` works out the switches a view gives the song without setting them;
`Loaded::apply` sets them, and `Loaded::shows` compares them, with the grouping, against the
switches now (`Switches`: the lanes by letter, each part's lane, the own switches, colors, drum
pads and chord part). `App::changed_view` is the view put back when `shows` says they have changed:
the overlay's `view` (drawn under the parts left of Play all) and its list line then carry ` *`,
and the list has `Line::Update`, which `App::update_view` saves into it. A song shown again with
the same hash, grouped the other way, keeps `App::applied_view`.

### Each song's last setup

`views::last` keeps each song's last setup (the [decision](../decisions/parts.md#every-song-opens-as-it-was-left-and-views-keep-setups-by-name)):
`last::Store`, one `<hash>.json` a song in `last::folder`, the `Last` folder beside the views
folder: beside `PM_VIEWS` when it is set (set and empty keeps none), else beside
`views::default_folder`, whatever `Settings::views_folder` says, so it stays on the device and is
never exported, imported or moved with the views. A file is `last::File`: `views_version` 3, the
title, and the setup under `last` as a `v3::View` whose name is empty and left out (`View::name` is
`serde(default)`, skipped when empty). A file that does not read, or of another `views_version`,
loads as `None`: the song opens as new. A screenshot's run uses `Store::none`.

`App::show` calls `App::keep_last` first, so the song leaving writes its setup, then for a new song
(not the same hash shown again by `set_grouping`) `App::as_left` reads its last setup and, when it
was by channel or curated otherwise than the song was prepared, prepares it again so through
`Loaded::curated` before anything is sent to the audio. Without a last setup, Pocket's
`pocket_lanes::load` (by the same hash, its parts matched by name and program, up to
`Letter::COUNT` lanes) is read once, only when the run keeps last setups. The end of `show` calls
`App::set_up_as_left`: `Loaded::restore` (through `switches_of` with `named` false, so no busiest
part is put on lane A, and on All parts when the setup has no lane) or `Loaded::take_pocket`, then
`App::last_kept` is the setup as captured; a setup from Pocket is written at once, so the next
opening reads the last setup and Pocket's file, left in place, is never read again for that song.

`App::keep_last` captures the setup (`Loaded::capture` with an empty name) and writes it when it
differs from `App::last_kept`, even when it is the song as new (Reset included), so a song once set
up keeps a file. `App::poll_last` calls it every `LAST_EVERY` (a second) from the main loop; the
app going to the background and the loop's end call it too. Lanes or switches given on the
command line reset the song before `switch_from`, so they never land on a last setup.

The list's lines, its questions and the views' notices are the app catalog's `views-` keys; the
Views button and the name under the parts are `pm-display`'s `controls-views` and `screen-view`.
A new view's name, "View N", is said in the language spoken when it is saved.

`App::views_menu` (`Menu`) is the list or the import question; while open it takes every key
(`views_key`), text typed while a view is renamed (`type_view_name`), and the first look at a
click (`views_click`, a right-click on a view deleting it). Its `ChoiceList` is the overlay's
`choices`, before the MIDI port list. Delete is armed by the first press and done by a second within
`DELETE_CONFIRM_FOR`. Export, Import and choosing the views folder (from the Settings panel) set `App::folder_wanted`;
the main loop, which holds the window, opens SDL's folder dialog
(`sdl3::dialog::show_open_folder_dialog`) at the views folder, whose callback sends the folder
down a channel that `App::poll_folder` reads once a frame and hands to `App::use_folder`. Paths
shown are shortened by `views::short_path`. Export is `Store::export`. Import is
`Store::plan_import`, which sorts the folder's songs into new, the same and differing; with none
differing `Store::import` writes at once, otherwise the question is shown and its answer appends
(a view already there is skipped, a name used gets a number through `views::unused_name`) or
overwrites. `App::change_views_folder` puts a `Store` on the folder chosen, remembers it, and when
the old folder has views the new one lacks or has otherwise, plans an import from the old folder
and asks (`Menu::moving`) whether to bring them.

## The panels' state

`App::panel_state` fills `pm_display::PanelState` from the app's state each frame (the practice
aids and switches through `controls`, the click volume, the lanes' names, whether the song has a
chord part, the bank in `App::bank_name` and the download's line, `MidiState::panel_settings`, the
language and the views folder), so a value changed by a key while a panel is open shows at once.
`App::side_click` does what a row names through the same methods as the keys (`control` with a
`ControlHit`, `toggle_instrument_names`, `step_click_volume`, `step_roll_chords`,
`toggle_last_chord`, `start_lane_naming`, `open_port_list`, `MidiState::toggle_thru` and
`toggle_thin`), so a setting changed either way cannot differ. The language row opens
`language_list` over the song; the views folder row is `want_folder(Choose)`. `--panel` opens one
in a screenshot (`--panel slim` the slim Parts panel, `--panel slim-lanes` the slim Lanes panel, the
part in focus opened; `--panel-over` lays it over the notes rather than pinned beside them).

The panel buttons, Tab and F3 to F7 go Lanes, Parts, Practice, View, Settings (`PanelId::ALL`).
The Lanes and Parts panels are built each frame from `Loaded`: `App::lane_lines` (a `LaneLine` a
lane, its parts and settings), `lane_choices` (`LaneLine::choice`, the lanes a part's chip lists)
and `chord_part_choice`, into `LanesView` and `PartsView`. The app keeps what they cannot know:
`lanes_opened` (the cards unfolded), `lanes_slim`, `parts_opened`, `parts_slim`, the list open over
either panel (`lanes_list`, `parts_list`) and its scroll (`list_scroll`, which the wheel over the
list moves, clamped by `ListPopup::max_scroll`), and the part color picker. `lanes_click` and
`parts_click` handle every `LanesHit` and `PartsHit` through `Lanes` (`edit_lanes`, `put_part`,
`add_lane`, `Lanes::set_shows`), picking any list item closing the list; a new lane of chords takes
them from the chart when the song has one, else detected (`Loaded::chords_from`), and a new lane
unfolds. `PartsHit::Solo` and `Mute` are the part's own switches, `ChordPart` the song's chord part.
A right-click (or long press) on a part's lane chip in either panel puts the part alone on a new
lane.

## The practice aids

`Practice` (`practice.rs`) is the UI's copy of the practice aids' settings: each key changes it and
returns the `Command` that tells the audio thread; the bottom bar shows the speed and the loop,
and during a count-in a notice says "Count-in 3". `lasting` gives the commands for the settings that carry
from song to song, sent once the audio output is open. The speed carries over from song to song;
`--speed` sets it at the start, and a screenshot's bottom bar shows it. The loop and the transpose
belong to the song: `for_new_song` clears them, and a changed transpose makes the screen again. B is refused, with a notice, without an A at least a quarter of a
second before it; setting it sends the loop and a seek to A. `--loop A,B` (seconds,
`practice::parse_loop`, held to the same quarter second) sets both for the song given, through
the same `set_a` and `set_b`, and a screenshot draws them. `Shown::loop_marks` gives the screen
A and B, which it draws as lines across the falling notes as they come.

**Keys, the frame and the panels go the same way**: each aid's key calls `App::control` with the
`ControlHit` its row in a panel gives, so a click and a key cannot differ; Space is
`ControlHit::PlayPause`. The bottom bar's Restart is `ControlHit::Stop`, which pauses and seeks to
`Practice::home`, as Home does; its Loop button sets A, then B, then clears (`App::loop_button`).
A click on the song's screen tries a list open over it (Arrange's list of shapes included), then
the frame (`SongFrame::hit`, handled by `App::frame_click`), then the side panel
(`SidePanelLayout::hit`, handled by `App::side_click`), and only then the stage, in the stage's
own pixels, where Arrange and the dividers come first (`App::stage_press`). One panel is open at a
time (`App::panel`); the side panel's scroll is `App::panel_scroll`, moved by the wheel over it
and by a finger that pressed on it (`App::drag_on_panel`). A click on the seek bar seeks and
starts a drag (`App::dragging`, the last position sought); mouse motion while it lasts seeks again
through `SongFrame::seek_at` once the position has moved 50 ms, so a drag does not flood the player
with seeks, and the button's release ends it.

The Parts panel (`App::parts_panel`, a `PartsLayout`) is the open panel when `App::panel` is
`PanelId::Parts`, as it is when the app starts; Tab and the Parts tab open and close it
(`App::toggle_panel`), and its width button makes it slim (`App::parts_slim`, kept while closed),
with `App::parts_opened` the parts whose controls show on a line under them, cleared when a
song is loaded. Its clicks go to
`App::parts_click`, and its scroll shares `App::panel_scroll` with the side panels. Every panel is
docked beside the stage while `App::panels_pinned` is on (the default) and lies over it otherwise
(`App::parts_over`), ending under its rows when they are shorter than the window; a click off it,
beside or under it, goes to the notes. `App::side_width` gives the frame the
panel's width, which depends on its density and so on the body's height.

## The audio device lost and opened again

`App::device` (`audio.rs`, `Device`) is `Open` or `Lost { reason, paused_at_us }`. Each frame the
app asks the output for `failure`; when there is one, `lose_audio` keeps the position, drops the
output, sends the MIDI thread `notes_off`, and calls `open_audio` once at once: on Windows a
changed default device (headphones connected) is what ended the stream, so the new one is there,
and the song plays on if it was playing. If that fails, the reason is shown. While it is lost, `position`
reports where the song waits, `send` turns a seek into a move of that place and drops the rest
(the settings live in `Practice` and `Loaded` anyway), and `Device::problem` is shown on both
screens.

Space, while lost, calls `reopen_audio`, which is `open_audio`, the same function the start uses:
a new output, a synthesizer from the kept SoundFont, the mutes set in the new `Shared`, then
`restore_commands` (the lasting practice aids, `Load` with the same song number so the position
still counts, the loop if B is set, the transpose, a seek to where the song waited, and
`MidiOut(true)` when the MIDI output is open) and, if it opened, `Play`. With the `midi` feature the
new output's queues go to the running MIDI thread (`MidiState::replace_queues`), or start it if
the device never opened. `Device`'s transitions and `restore_commands` are tested without a
device.

## MIDI

Everything MIDI in the app is behind `#[cfg(feature = "midi")]`, most of it in `midi.rs`:
`MidiState` holds `pm-midi`'s `Midi`, the output and input chosen (patterns or names) and a
`Follow` for each. Every frame `App::poll_midi` asks it what changed: a `Command::MidiOut` to send
when the output comes or goes (the fallback to the built-in synthesizer and back), and notices. `O`
and `I` call `next_output` and `next_input`, which read the port lists afresh and pick the next
with `next_choice`; `T` calls `toggle_thru`. Shift+O and Shift+I, a click on a port's tag in the title
row (`FrameHit::Midi`, by `tag_direction`), or Change in the Settings panel open a `PortList` (`MidiState::port_list`:
the first line the built-in synthesizer or no input, then the ports read afresh, on the one
chosen), kept in `App::port_list` and drawn as the screen's `ChoiceList`. A `PortList` keeps what
each of its lines chooses, a `Choice`; the output's list (`PortList::outputs`) also reads the
input ports, and an output named as one of them gets a `Choice::PortAndInput` line under its own,
which takes the device both ways. While it is open the list
takes every key (`port_list_key`) and the first look at a click (`song_click`); a line picked goes
through `MidiState::pick`, the same `choose` the cycling keys use, so the notices are the same.
`--port-list out|in` draws one open in a screenshot. `tags` gives the title row's tags; `held` gives the keys
the screen marks (`Shown::held`). On quitting, the output's lateness is logged. `--held KEYS`
draws keys as held in a screenshot, to check the marks without an instrument.

Notices (`App::notify`) are short messages drawn with the others in the middle of the screen for
two and a half seconds.

## The sound bank chosen in Settings

`bank.rs` holds what the Settings panel does with the bank (`BankChoices`): **Download** starts
`fetch::Downloader` while Colombo is not on the device; **Choose…** (not on a device) asks for a
`.sf2` with SDL's file dialog, its answer coming over a channel as the folder dialog's does; and
**Default** forgets the file. The song list's **Open a file** (`BrowserHit::OpenFile`, Ctrl+O) asks
SDL's dialog for a `.mid`, `.midi` or `.kar` the same way (`App::ask_song_file`,
`App::poll_song_file`); `pick::Preview` reads the answer and scores it with `suggested_entry`'s parts
(`spec::score`, `spec::score_lyrics`), as it will open,
and is drawn as a `ChoiceList` whose first two lines, the scores, are headings, until *Open it*
hands the path to `App::load`. A bank is read on a thread of its own (`bank::Loading`), and
`App::poll_bank_load` hands it to the player with `set_soundfont` once read, then remembers the
choice. A Colombo download that finishes after a file was chosen is kept on disk but not played.

The main loop turns SDL's screen saver off while a song plays and on otherwise, and pauses the
song on `SDL_EVENT_WILL_ENTER_BACKGROUND`
([the decision](../decisions/interface.md#the-screen-stays-on-while-a-song-plays)).

**The main loop draws only when the screen may have changed** (`pacing.rs`, `Pacing`). A playing
song draws every frame. Otherwise a frame is drawn while something happens (an event, a fling, a
finger down, a spotlight fading, a key held on a MIDI instrument or let go, the song's position
moving) and for a second after (`LINGER`), and else four times a second (`IDLE_EVERY`), which
shows what changes on its own: a download's progress, a notice going away. Between frames not
drawn the loop sleeps about a frame (`REST`), so input is still taken at once. Profiled on an
iPad (6th generation), a paused song or the song list cost as much as a playing song, about 15%
of a core with SDL presenting sixty frames a second; resting it is about 1% (2026-12-05).

## A newer release

`updates.rs` looks for one with personal-ai-shared's `update-check` (a git dependency at a tag, as
TickTapDrum takes it), which fetches the `update.json` every release attaches
([releases](releases.md)) with `ureq` and rustls, compares versions, and keeps the once-a-day
throttle and the skipped version in the state it is handed. `Checker` runs `update_check::check`
on a thread of its own; each app calls `Checker::poll` every time round its loop (`poll_updates`,
`tend_updates`), which starts the automatic look 5 seconds after the start and every 6 hours, and
takes a finished look's answer: the state into `Settings::updates` (written when it changed), a
newer release to `updates::take`, which hands it to `SongList::offer_update` and says a notice only
for Check now's find while a song is open. The offer is one more `ChoiceList` the song list owns
(`updates::Offer`), after its own lists in the order they are drawn and take keys, so it never
covers a list the person opened. Its first line opens the address with SDL's `open_url`, which works
on the phones too. The app and Pocket each keep their own state, in their own settings file.
`PM_UPDATE_URL` names another manifest for a trial run.

## The compact layout

**The full app lays itself out as Pocket where its title row and three lanes stop fitting the
window** ([the decision](../decisions/foundations.md#one-app-laid-out-for-the-screen-it-is-on-pocket-becomes-the-full-apps-compact-mode);
what each panel keeps, [settled here](../decisions/interface.md#the-compact-layout-keeps-pockets-menu-and-sheets)).

- **The mode is `pm_machine_core::compact::Fit`**, `Whole` or `Compact`, from `Fit::of(text,
  room, scale)`: compact where the room (the window less its safe area) is narrower than the
  title row's least (`SongFrame::least_width`), or where three lanes, standing as three new lanes
  stand (`Layout::add`), would leave one under `LEAST_LANE_PT` (231 × 220 points: three octaves of
  white keys at Pocket's narrowest, and a second and a half of notes above keys a ninth of the
  lane) on the stage between the title row and the bar. Measured, a phone is compact either way up
  and a 7-inch tablet whole; a mouse's window turns compact below about 640 × 480 points.
- **`App::set_frame`**, wherever the frame's size was read (each event, each frame drawn, a
  screenshot), takes the size and the safe area (`window::safe_area_pixels`) from the canvas and
  sets `App::fit`; a change runs `App::fit_changed`: the menu folds, lists close, arranging ends,
  Parts becomes Lanes, the lanes take the new cap (`Lanes::set_max`: 3 compact, 6 whole, the lanes
  past it kept) and the layout is synced. The song, the lanes and the time are untouched.
- **The frame** is `FrameView::compact` (the room): no title row, Pocket's bar and the menu's
  button. `App::menu_layer` lays out `pm_display::menu` over it, with the screen showing and the
  panel open lit; it takes clicks first, `Tab` and `Esc` fold it.
- **The panels are sheets** in `frame.body`: Practice, View and Settings as
  `SidePanelLayout::sheet` of `App::shown_sheet` (the `Sheet` picked in the menu, `App::sheet`,
  else the panel's first: Speed and loop, View, MIDI and sound; `sheet_panel` maps a sheet to its
  panel, so `App::panel` stays the one state every key reads); Lanes as `LanesLayout::sheet`, its
  cards unfolded (`App::unfold_compact_lanes`) and its *Shape* button (`LanesHit::Arrange`, so
  `toggle_arranging`) hanging `App::compact_shapes_list`. Parts has no sheet: `toggle_panel` opens
  Lanes for it. `--panel` takes Pocket's sheet names and `--menu` unfolds the menu, for
  screenshots.
- **The Stage** draws `compact_layout(lanes, stage)`: the first three lanes by letter
  (`compact_letters`), the others left out of the drawn layout but kept, turned on a stage taller
  than wide. `App::sync_layout` adds lanes in landscape terms there, so one layout serves both
  ways up; `compact_shapes` are `Layout::shapes` of those three. Dividers do not drag, and All
  parts is drawn without its grid. A song opens with no panel over it.
- **The lyrics at the foot** (2026-12-12, milestone 3): `display.lyrics_position`, Pocket's key,
  is the View sheet's *Lyrics at* (`PanelState::lyrics_position`, `None` in a larger window, so
  the panel shows no such row). At the bottom (`App::lyrics_at_foot`) the screen keeps no row on
  top (`refresh_lyrics` gives it no font) and `FrameView::lyrics_foot` asks the compact frame for
  a strip, laid out as Pocket's (`SongFrame::lyrics`: in landscape one no taller than the bar shares
  its row, the bar keeping 45%; else over the bar, the stage ending above it), where `draw_song`
  draws them. A strip is kept only when the lyrics are on and not on a lane of their own, which
  `Screen::lyrics_have_lane` tells from the shown state; between frames (clicks)
  `Screen::lyrics_had_lane` says what the last frame drew. `fit_changed` refreshes the lyrics, so a
  window dragged larger puts them back on top.
- **Pocket's settings read once** (milestone 3): `Settings::load`, in the full app (no
  `use_file_name`), is `read_taking_pocket(settings.json, pocket-settings.json beside it)`. Unless
  `pocket_read` is set, each key of Pocket's file that the app's file does not hold is put in,
  section by section (`fill`), and the compact layout's own choices (`POCKETS_OWN`: the lyrics'
  place) are Pocket's whatever the app's file holds; the stamp, the mark and the old song lists
  (`NOT_TAKEN`) never are. The result is written at once with `pocket_read: true`; with no Pocket
  file the mark is set in memory and written with the next change. `PM_SETTINGS` naming a file
  reads Pocket's beside it, so a trial folder can hold both.
- **Not shared yet**: Pocket's own input paths (`Pocket::lanes_hit`, `sheet_hit`, `control`) are
  still Pocket's; the full app's compact layout runs on the full app's (`lanes_click`,
  `side_click`, `control`), and only the menu moved.

## Pocket: `pm-pocket`

**PianoMachine Pocket is the crate `crates/machine/pm-pocket`, its library `pm_pocket` and its
executables `pianomachine-pocket` and `pianomachine-pocket-console`** (2026-12-06), as the app's
two: everything is in the library, `pianomachine-pocket` is GUI-subsystem on Windows and its twin
keeps a console. `build.rs` puts `icon/pianomachine-pocket.ico` and Pocket's version information in
the Windows executable; the window takes the same drawing from
`pm_display::set_program_window_icon(.., Program::Pocket)` and is titled "PianoMachine Pocket"
and the version. Its `midi` feature turns on `pm-machine-core/midi` and `pm-midi`: MIDI out and in,
as the full app's.

- **Its start is the core's**: `pm_machine_core::window::start` opens the window (where it was
  left; the first time at an iPhone 15's 393×852 in portrait; or at `--window`/`--phone`'s size)
  turning to portrait and landscape on a device, and `SongList::open` reads the catalog, Recent,
  the favorites and the language. The bank is the full app's choice, by the same function (`bank::start`:
  `--soundfont` or `PM_SOUNDFONT`, Settings' file, Colombo once downloaded, else the bundled bank
  while Colombo downloads, unless `--no-download`; a screenshot chooses it too and downloads
  nothing), and the audio output is opened at the start, with MIDI when built with
  it (`open_with_midi`, `MidiState::start` with `--midi-out`, `--midi-in`, `--midi-thru`). The
  bank's changes are the core's `bank::Banks` (choose a file, the bundled bank, Colombo's
  download), which the full app's `bank.rs` now wraps too.
- **Its settings are `pocket-settings.json`** (`settings::use_file_name`, called first in `main`),
  the same `Settings` shape beside the app's file; the data folder is the app's, and so is
  `song-lists.json`, Recent and the favorites
  ([the decision](../decisions/interface.md#pocket-keeps-its-own-settings-and-shares-the-songs-banks-recent-and-favorites)).
- **One `Screen` at a time**: `Screen::Songs`, the song list (`SongList`, drawn with the product's
  name "PianoMachine Pocket"), `Screen::All` (All parts) and `Screen::Stage`; a song chosen from the list goes
  first in Recent. The loop hands each event to the screen showing and draws it. The language list
  (Ctrl+L) is Pocket's own, over the song list. `Pocket::go` switches screens and tells the player
  what is heard (`Heard::Whole` on All parts, `Heard::Lanes(muted, solo)` on the Stage). The screens and
  the menu take the full app's names, All parts, Stage and Lanes
  ([the decision](../decisions/interface.md#pockets-screens-take-the-full-apps-names-all-parts-stage-and-lanes));
  the code keeps `all` and `lanes` for the modules.
- **All parts** ([the decision](../decisions/interface.md#pockets-all-the-lane-over-the-pads-the-lyrics-and-the-bar-the-menu-at-the-bars-end))
  is `pm_pocket::all::All`: the `Prepared` song in `Arc`s, a `pm_display::Screen` fitted to it, and
  the `Shown` that makes the screen draw the every lane alone (`every: true`, nothing played,
  `Scheme::Part`, `auto_fit`, `drums_always`, the grid off). `All::layout` lays it out in the
  window less the safe area (`window::safe_area`, read each frame, or `Form::safe_area` when
  faked): the stage, the lyrics strip (`lyrics::draw_lyrics` in Pocket's 20-point font, one line,
  beside the bar when the area is wider than tall), and the bar, `Bar::lay_out` after the menu's
  button. Each frame `All::fit_lookahead` sets the screen's lookahead from the stage's height
  (`all::lookahead_for`, [the decision](../decisions/display.md#pockets-all-keeps-its-notes-tall-and-its-keys-narrow-in-portrait)).
  Clicks go to the menu first, then the bar: play and pause, and the seek bar, dragged as the full
  app's (`DRAG_SEEK_US`). Keys: Space or Enter plays and pauses, Home goes to the start, the arrows
  move 5 seconds, Tab folds and unfolds the menu, Esc or Backspace folds it or goes back to the
  songs, pausing.
- **The menu** is `pm_display::menu` (re-exported as `pm_pocket::menu`): `Item::ALL` (Songs, All parts, Stage, Lanes and the
  `Item::Sheet`s) laid out as rows of a finger's size under the song's title, in two columns where
  one does not fit (a phone in landscape), in a `Layer<MenuHit>` over a veil that dims the notes;
  folded, only its button. The screen showing and the panel open are lit.
- **The Stage** ([the decision](../decisions/interface.md#pockets-lanes-follow-the-full-apps-one-lanes-dialog-up-to-three-lanes-in-a-shape))
  is `pm_pocket::lanes::Stage`: the song, a `pm_display::Screen`, the full app's
  `pm_machine_core::lanes::Lanes` capped at three (`Lanes::with_max(parts, MAX_LANES)`), each
  part's own Mute and Solo, and what the screen and the sound read of them, made again by
  `Stage::changed` (the full app's `Derived`: played, lane numbers, mutes and solos with I play
  and the lane's Solo, `by_letter`, the lanes there are, the lyrics lane). `Stage::shown` passes
  them as the full app's Stage does (`lanes_on`, the per-letter lists, `lyrics_lane` with a
  `LyricsView` while a lane of lyrics exists, `Grid::default()`), with `layout` the lanes' layout
  as `Stage::layout_for` gives it: kept in landscape terms, and `Layout::turned` on a stage taller
  than wide. `Stage::sync_layout` reads the stage's size the same way (`lanes::landscape`), and
  Pocket calls it on a song's load and after every change (`Pocket::lanes_changed`). Its screen is
  `Screen::stretched`, as All's is ([the
  decision](../decisions/display.md#pockets-lanes-stretch-to-fill-their-width)): each lane fills
  its box, a white key held only at 1.05 of the keys' height rather than the full app's 0.35. The
  lookahead follows the shortest box (`fit_lookahead`, `all::lookahead_for` over its height). It
  is laid out by `all::lay_out` as All parts is, with the lyrics strip only while it is switched
  on and the song has lyrics.
- **The Lanes dialog** is the full app's Lanes panel: `pm_display::LanesLayout::sheet` over the
  area above the bar, from a `LanesView` Pocket builds as the full app does (`lane_lines`, the
  Stage's `PartLine`s, the cards unfolded but `Pocket::lanes_folded`, no cursor, no slim) and a
  `LanesSheet` (the shape's picture, `Layout::picture` of the layout as shown, with two lanes or
  more). Its `LanesHit`s go to `Pocket::lanes_hit`, which mirrors the full app's `lanes_click`
  (`edit_lanes`, `put_part`, `put_on_new_lane`, `add_lane`) and passes over the header buttons
  the sheet does not lay out; `LanesHit::Arrange` is the *Shape* button there, and opens
  `Pocket::shapes_list`, a `ListPopup<Option<usize>>` of `Layout::shapes` drawn with
  `Lead::Shape`, hung from `LanesLayout::shape_button`. A right-click or a long press on a part's
  lane chip puts it alone on a new lane (`Pocket::lanes_right_press`). The open list, Pocket's or
  the shapes', takes the wheel and a finger's drag (`Pocket::scroll_panel`).
- **The menu's panels** are `pm_display::SidePanelLayout::sheet`, which lays out the rows of one
  `Sheet` (`SpeedLoop`, `Transpose`, `Metronome`, `Sound`) of the full app's Practice and Settings
  panels from a `PanelState`, with a finger's targets padded where the full app's steppers are
  smaller. Their `SideHit`s go to `Pocket::sheet_hit` and `Pocket::control`, as the full app's.
- **Each song's lanes** are `pm_pocket::remembered`, which is `pm_machine_core::pocket_lanes` (in
  the core so the full app can take them in once, see [Song views](#song-views)): `load` and
  `save` a `pocket-lanes/<hash>.json`
  beside the settings file (`remembered::folder`, from `settings::file`) in its second form, the
  lanes by letter, each part's lane and own switches matched by name and program, and the layout;
  a file of the old form loads as nothing kept. `Pocket::lanes_changed` saves it after each change
  and tells the player.
- **The sound** is `pm_pocket::player::Player`: `AudioOutput::open` (`open_with_midi` with MIDI),
  the bank, the song loaded with `Command::Load`, the time shown through the core's `Clock`, behind
  by the note timing, and the core's `Device` and `restore_commands` when the output is lost and
  opened again (`Player::tend`, each frame, which also polls MIDI). It keeps the `Practice` and
  sends its commands (speed, transpose, loop, metronome, count-in, the click), the count-in only
  while the Stage is heard; the mutes are the core's `audio::set_mutes`, moved out of the full
  app.
- **Keys and flags**: the full app's practice keys and its part number keys (`Pocket::part_action`,
  as the full app's `PartAction::of`), and Pocket's own (P and C the Lanes dialog, E);
  `parse_args` reads the practice options through the core's `Practice::option` and the lanes'
  through `pm_machine_core::args` (`lane_parts`, lettered A to C and refusing numbers as the full
  app's `lane_args` does, `part_numbers`, `held_keys`), both moved out of the full app's own
  parser. `Pocket::set_up_given` makes the lanes `--lane` names with `Lanes::restore`.
- **The song list fits a phone** through `pm-display`'s layout: under 600 points wide the title
  row's buttons are pictures alone (Open file a page), the margins narrow, and a list picked from
  takes nearly the whole width; the songs are one column in portrait and two in an iPhone's
  landscape, by `BrowserLayout`'s 340-point cell.
- `--screenshot` draws the song list with `--search`, `--song-language`, `--song-language-list`,
  `--song-folder-list`, `--language-list` and `--table`, at the size and touch sizes given; with a
  song (a loose file, or a package's first song) it draws All parts at `--at` seconds, `--menu` unfolded,
  `--lookahead` to compare with another lookahead, and the Stage with `--screen stage`, `--lane`,
  `--mute`, `--lyrics`, `--panel`, `--held` and the practice options. `task screenshot:pocket`
  draws it at an iPhone 15's size with its safe area (`SONG=`, `AT=`, `MENU=1`, `SAFE=`,
  `SCREEN=`, `LANE=`, `LANE2=`, `PANEL=`). A song given for a run opens in All parts, or the Stage
  as those options set them, and `--play` plays it. A screenshot starts from default settings and
  keeps no lanes.

### All, measured

`task all-range` (`pm-display`'s `all_range` example) reads a sample spread evenly over a folder
and works out, for the every lane alone with auto-fit (all pitched notes in the song's shown
range, `KeyRange::around`, `Sections` as the screen makes them): the white keys of each section,
weighted by its length, and of the widest; and how tall the notes are falling over 200 points with
each lookahead. Over 3,841 songs of 4,000 sampled from about 620,000 files (2026-12-06):

| | p10 | p50 | p90 | p99 |
|---|---|---|---|---|
| White keys, the whole song (auto-fit off) | 29 | 43 | 50 | 57 |
| White keys over the song, auto-fit, 3 s ahead | 26.7 | 35.1 | 41.5 | 47.6 |
| The same, 2 s ahead | 26.5 | 34.8 | 41.2 | 47.2 |
| A white key in portrait (393 points), auto-fit | 9.5 pt | 11.2 pt | 14.7 pt | 17.9 pt |
| A note's length | 81 ms | 246 ms | 1.14 s | 3.6 s |
| Its height over 200 points, 3 s ahead | 5.4 pt | 16.4 pt | 76 pt | 240 pt |
| The same, 2 s ahead | 8.1 pt | 24.6 pt | 114 pt | 359 pt |
| The same, 1.5 s ahead | 10.7 pt | 32.8 pt | 152 pt | 479 pt |
| Notes in view at the song's busiest, 3 s ahead | 29 | 71 | 140 | 257 |
| The same, 2 s ahead | 21 | 52 | 102 | 186 |

- In portrait a white key is under 12 points for 61% of the songs' time (59.5% at 1.5 s ahead),
  at some point in 83% of the songs, and over half the song in 65%.
- The widest section is the whole song's range at every percentile: sections of at least fifteen
  seconds reach the song's highest and lowest notes somewhere, so auto-fit narrows the keys
  between those places, not at the song's widest.
- Notes under 6 points tall falling over 200 points: 12% of them at 3 s ahead, 5% at 2 s, 3% at
  1.5 s.
- A phone in landscape (852×393, the iPhone 15's safe area) leaves a stage of 300 points and about
  200 of fall under the pads; the drawn pictures, a dense rock section at 3 and at 2.3 seconds
  ahead, both read, the short notes as slivers at 3 seconds.
