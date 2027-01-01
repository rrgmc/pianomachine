# The app as another app's remote

How the app controls another PianoMachine on the home network: its song screen drawn with this
app's own widgets from what [the API](api.md) says, each press one of its routes, and an empty box
where the notes fall. Why it is so is [the
decision](../decisions/interface.md#the-app-is-its-own-remote-the-same-screen-with-no-notes).

The code is `pm_machine_core::remote`; the app's side is `pianomachine`'s `controlling.rs`. The
television's highlight, which a remote control's keys move, is `pianomachine`'s `remote.rs`, a
different thing.

## The pieces

| File | What it is |
|---|---|
| `remote/mod.rs` | `Remote`, `RemoteTarget`, `Look`, `Outcome`; the dispatch: which screen shows, and in what order a press is offered to what lies on it |
| `remote/client.rs` | `Api` (one request, plain HTTP, the code in `x-pm-code`), `Client` (two threads), `Channel` (the seam), `Event`, `Failure` |
| `remote/copy.rs` | `StateCopy`: the app's state, its versions, the presses shown before the app has them, the time |
| `remote/frame.rs` | The title row and the bottom bar (`pm-display`'s `SongFrame`), the compact menu, the card shown while connecting |
| `remote/stage.rs` | The Stage's boxes, empty, with Arrange; the Lanes and Parts panels, pm-display's own |
| `remote/panels.rs` | Practice, View, Settings and Views, from their descriptions; the lists they open |
| `remote/songs.rs` | The song list: the other app's, paged, searched and filtered, with its stars and folders |
| `remote/connect.rs` | `ConnectForm`: the apps found on the home network, and the address and the code typed, as a list over the song list |

Each later milestone owns one file; `mod.rs` calls the functions each stub already has (`draw_stage`,
`press_panel`, `draw_songs`, …), so a milestone fills its file and touches little else.

## The client: nothing on the frame waits on the network

`Client::start` spawns two threads. **`pm-remote-commands`** takes `Request`s off a channel and
sends each with `reqwest`'s blocking client (3 s to connect, 3 s for the answer). While the live
channel is down it answers each at once with `Failure::Away`, so a press on an app switched off
says so at once instead of waiting for a timeout. Only then does it wake the live channel to try
again, so the answer is heard before the new attempt's result. **`pm-remote-events`** holds
`GET /events` open and reads its server-sent events line by line (`SseLines`), with a 45 s idle
timeout (the API's keep-alive comes every 15 s) and a backoff from 1 s to 30 s between attempts,
starting over after a connection that held, as KaraokeMachine's client does; *Try again* wakes it
at once. Both send what they hear (`Heard`: linked, lost, an event, a request's answer) back over a
channel the frame drains once (`Remote::poll`).

`Channel` is the seam: requests out, answers and events in. `Remote` holds a `Box<dyn Channel>`,
so another transport (a WebSocket) could replace the two threads without touching the copy, and
the tests feed one by hand.

An app away is the normal case: the screen says it (*Connecting…*, *does not answer. Trying
again…*) and keeps trying. A wrong code, too many tries, a refused command each have their words
(`Failure::words`), shown over the screen for four seconds.

## The copy: shown at once, the app's word wins

`StateCopy` keeps the `StateDto` the app sent and its `version`. The live channel's first event is
the whole state; each later one is taken when it is the next version, skipped when already seen,
and a gap fetches `GET /state` again (once until it answers), as the admin page does.

A press is shown before the app has it: `StateCopy::press` lays its change over the app's state,
and the request goes out tagged with the press's number. The reply carries the version the change
is in by (the API's `pm-version` header, see [api.md](api.md#the-version-a-reply-carries)); the
press is dropped once the copy reaches that version, whichever of the reply and the event comes
first, so the once-a-second transport of a song playing never undoes a Pause pressed a moment
before. A refused or failed press is dropped at once, and the app's state shows again. A command's
JSON answer (a Stage, a panel) is not taken into the copy: only its version is, and the events
carry the change.

The time is carried forward on this device's clock at the song's speed from the last transport the
app sent (or the last transport press), up to the song's end or the loop's; the app sends the
transport at each change and once a second while playing. A seek is sent one at a time, the last
asked winning, so a drag along the bar does not queue a request a pixel.

## The panels: the app's description, laid out with the app's rows

Practice, View and Settings are the copy's `PanelDto`s, kept current by the `panel` events, read
back with `PanelDto::to_description` and laid out with `pm-display`'s
`SidePanelLayout::from_description` at the right of the stage, as the app docks its own (the frame
leaves the room for it, `SidePanelLayout::width`). Laid out compact, the remote shows them a sheet
at a time, as the app's menu does: `PanelDescription::sheet` picks the sheet's rows out of its
panel's description and `SidePanelLayout::sheet_from_description` lays them over the stage
([display.md](display.md)); the sheet the menu chose is kept as the app keeps it
(`Remote::shown_sheet`, the panel's first sheet otherwise). Nothing is described by the remote: a
row the app adds shows here with no code of its own.

A press is the `SideHit` the layout answers, sent as `pm_api::described::control_request` makes it
(`POST /panels/{panel}/controls/{control}`, by the control's and the option's names) through
`Remote::press`, its change laid over the copy until the reply's version is reached: a switch
turned, a choice's option lit, a stepper's number stepped (its words too, where they hold the
number: `80%` becomes `85%`). A button shows nothing before the app's event. Close, a heading's
fold and Collapse/Expand all are the panel's own and send nothing; the sections folded
(`Panels::folded`) and the scroll are the remote's, kept for its run and apart from the app's
`display.folded_sections`. The scroll is remembered with the panel and sheet it is for, so another
panel opens at its top. The wheel scrolls it; so does a drag that starts where no control is (a
press on a control acts at once, as every press on the remote does, so a drag starting on one
does not scroll).

**A right-click on a tab opens the panel on the app's screen too** (`Remote::mirror_panel`):
the panel is opened or closed here as a click does, and `PUT /song/panel` sends the result, the
panel's key or `null`, so the two screens show the same panel. A left click stays this screen's,
as above. The app's open panel is not in the state, so nothing comes back for it.

**A choice the app lists opens its list here** (the decision's *nothing opens on the app's
screen*). The API describes the language and MIDI out and in as choices of their lists' lines
(`offer_choice`); the remote draws each row as the app does, with *Change* (`panel-change`, in the
app's language like the rest of the panel), and that button opens a `ChoiceList` over the stage,
titled as the app's own list (`language-title`, `midi-list-out`, `midi-list-in`), whose line is
sent as the choice's option by its place or name. The title row's MIDI tag opens the list its tag
`opens`, as the app's click lists the ports.

**Views** is the app's Views list (`views_menu` in `pianomachine`), from `song.views`, `song.view`
and `view_changed`: the views numbered, the one put back marked, a `*` and *Save changes to …*
while it has changed, and *Save as new view*. Enter or a click puts one back (closing the list),
1–9 put one back, F2 types a new name in its line (`typing`'s Backspace; Enter keeps it, Esc drops
it), and Delete or a right-click deletes on a second ask within `DELETE_CONFIRM_FOR`, the hint
saying so; each is its `/song/views/…` route, shown at once (a name, a view gone, the one put
back) but for a new view, whose name the app chooses. Importing, exporting and the views' QR code
pick a path or show on the app's screen, and are left out. **V** opens it; the Lanes panel's Views
button opens it with `Remote::open_views`.

## The Stage, lanes and parts

`remote/stage.rs` turns `StageDto` back into the views `pm-display` draws (`Model::of`): each
`PartDto` a `PartLine` (its kind from `PartDto.kind`, its light from `StateDto.sounding`), each
`LaneDto` a `LaneLine` (each setting's chosen option id read back by the enums' `from_name`), the
wait mode from the Practice panel's `wait` switch and the color scheme from View's `colors`, as
their descriptions say. Nothing on the remote keeps a second idea of the lanes.

- **The Stage** stands `Layout::parse(&stage.layout)` over this screen's stage with
  `Layout::rects`, the lanes not hidden, turned on a compact screen taller than wide as the app's
  own compact layout is, and draws each box with `pm_display::draw_lane_box`: the app's label,
  then (`draw_lane_inside`) a light after it, lit while any of the lane's parts sounds as the
  Lanes panel's lane light is, and the lane's settings a line each, `pm_display::lane_summary`
  (the switches on and each setting with its value, from the rows the lane's menu lists), as many
  as the box holds. All parts is not drawn: it is the app's screen's alone, its button lit here,
  and the remote's Stage stays (and stays arrangeable). The "⋯" opens the lane's menu
  (`pm_display::lane_menu`) here, the hourglass makes the lane the one waited on, a picture picks
  its part out.
- **Arrange** is this screen's own, allowed where the app allows it (`StageDto.arrange`: not on a
  phone's screen), not on a compact screen, and with two lanes shown (else the app's
  `lanes-arrange-two`). Its bar, dimmed boxes and ghost are `pm-display`'s free functions; a box
  dropped posts `/stage/lanes/{lane}/move` (`onto`, `to`) and is shown moved at once by `dock` or
  `swap`; *Shapes* lists `StageDto.shapes`, a pick `PUT /stage/layout`. A compact screen has the
  Lanes sheet's *Shape* instead. A divider dragged moves the layout here as it goes
  (`Layout::drag`) and sends `PUT /stage/dividers/{divider}` with its percent. The pointer's
  resize arrow is `Remote::divider_split`, which the app's `StageCursor` asks in place of its own
  Stage's while it controls another app.
- **One on its way.** A divider's percent and a part's color dragged in the picker are `Steady`
  requests: one is sent, and while it is on its way the next asked replaces the one waiting, so the
  last asked goes when it is answered (`stage_answered`, from `Remote::answered`).
- **The panels** are `LanesLayout` (`::sheet` on a compact screen) and `PartsLayout` (not on a
  compact screen, as on the app), each hit mapped to its route as the app's `lanes_click` and
  `parts_click` do it: a lane's switches and settings `PUT /lanes/{lane}/settings/{setting}`, its
  name `PUT /lanes/{lane}/name`, its letter `PUT /lanes/{lane}/letter`, *New lane* `POST /lanes`,
  a part's lane, Mute, Solo and color `PUT /parts/{part}/settings/…`, the chord part `PUT
  /parts/chord-part`, a part's number `POST /parts/{part}/spotlight`, the palette's scheme View's
  `colors`. The lists, Slim and Edit are this screen's; the part picked out and the lanes
  unfolded are this screen's and sent to the app too (`POST /parts/{part}/pick`, `PUT
  /lanes/{lane}/open`, no press: the state carries neither), so its panels follow the remote's;
  the panel's Views button opens the Views list (`Remote::open_views`). Remove lane
  and Reset ask twice within 2.5 s, as the app's screen does, with its words. A name is typed
  here, kept by Enter or a press elsewhere, dropped by Esc, and sent once kept. A right-click is
  the app's long press: a part's number opens its color picker, its lane chip puts it alone on a
  new lane.
- Every change goes through `Remote::press`, so it shows at once and stays until the app's state
  has its version; a refused one goes back at once.

## The song list

`remote/songs.rs` draws the other app's song list with `pm-display`'s own `BrowserLayout` and
`draw_browser`, in the window's room as the app draws its own, so the two look alike to the pixel
but for the title row: no Install, Folder, Open a file, From a phone or Remote, and a **Leave**
(`BrowserFrame::leave`, `BrowserHit::Leave`, `Glyph::Close`) at its right end, beside *Back to the
song* while a song is open.

**It is not `SongList`.** `SongList` is the whole of this app's list over its catalog: the songs
are indices into `Catalog::songs`, the search and filters are run here (`browser::matching`),
Recent and the favorites are the shared file's, the settings remember the language and the table,
and half of it is the system's dialogs. The remote has none of that: the songs are the other
app's, a page at a time, already searched and filtered by it. Abstracting `SongList` over a data
source would have put a page cache and a network's answers under every one of its methods for one
caller. So `Songs` keeps what the screen needs (the search typed and sent, the filter, the
language, the pages, the first in view and the selection, the lists open) and borrows the pieces
that are only views: the layout and its hits, `favorites_menu::Menu` (a song's folders, a folder's
own list), `song_filter::FilterList` and `song_language::SongLanguageList`. The keys are the app's
list's, less what opens files.

- **Paged**: `GET /songs` a hundred at a time (`PAGE`), as the admin page does: the page the view
  is in, and the next once the view comes within a quarter of a page of it, never the whole list.
  Each page asked is kept in order (`Flying`: its path, its generation, the copy's version when
  asked) and matched to its answer by path, the command thread answering in order. A new search,
  filter or language raises the generation and starts from the top; a page answered for an older
  one is dropped.
- **The search** is shown as typed and sent as `q` once it rests 300 ms (`SEARCH_REST`), checked
  in `Remote::poll`; emptying it (its cross, Esc) goes at once. Typing is the app's
  (`typing::backspace`, Ctrl+Backspace taking it all; on a touch screen only once the search is
  tapped).
- **The filters**: All, Recent, a chip a package and one for the folder of loose files (`GET
  /packages`, its `folder`; a chip counts the packages without that folder, so `package=` is
  mapped back to the API's place), the favorites folders (`library.folders`), and the language
  chip and list (`GET /songs/languages`), the chip worded in the language the remote speaks, the app's. The packages
  and languages are asked again when the library's song or package count changes.
- **A tap** opens the song on release, unless the finger moved more than 10 points: then it
  scrolls the songs a line per row's height, as the app's own list follows a finger (the remote
  receives the touch mouse's events raw, before the app's touch handling). The scroll bar drags.
  Opening is `POST /songs/open`, a press through the copy that shows the song at once, so the
  remote is on the song screen before the app answers; refused, the list shows again with why.
- **A star** opens the song's folders list (`Menu::song`), as on the app. Putting the song in a
  folder or taking it out is `POST /favorites/folders/{folder}/songs`, a press through the copy
  (which also sets the open song's `folders` when it is that song); its row shows the change at
  once from a `Star` kept beside the pages, until a page asked after the copy reached the reply's
  version comes, so it never flickers back between the reply and the page; a refused one goes at
  once. A new folder made from the list is `POST /favorites/folders` and then the star into it,
  last, in that order on the command thread. A folder's own list (`Menu::remote_folder`) is Rename
  (`PUT …/name`, shown at once in the chips) and Delete (asked twice, `DELETE`); the app's reply,
  its own sentence, is shown over the list for four seconds.
- **The `library` event** (a star, a folder, Recent, a package) marks the pages stale: the next
  poll raises the generation, forgets the pages out of view and asks again for those in view,
  which stay shown until they come, so the place is kept. While the remote shows the song screen
  nothing is asked; the list catches up when it shows.
- **Left out**: opening a file, the folders of loose files, Install, importing and exporting
  favorites, a folder's QR code and scanning one, the update offer: each reads or writes this
  device's files, or is the other app's own screen's.

`Remote::settled` (the state, no press pending, and on the list its pages, packages and languages
answered) is what `--screenshot` waits for; `--search` applies to the remote's list too
(`Remote::search_songs`).

## Finding the app

Why: [the decision](../decisions/interface.md#the-remote-finds-the-apps-on-the-home-network-and-asks-a-code-once).
The code is `pm_api::discover`, after KaraokeMachine's `km_api::discover` and its remote's
`find::Sweep`, cut to what the list needs.

- **Being found.** While the API listens on the home network, `App::start_api` holds a
  `discover::Advert` (dropped by `stop_api`, which sends the goodbye): `_pianomachine._tcp.local.`,
  instance `<name> (<id's first six>)`, host `pm-<id>.local.`, TXT `v`, `id`, `name`, `version`,
  never the code. Its addresses are `mdns-sd`'s `enable_addr_auto`, followed as leases change,
  each sent on its own interface, IPv6 off since the API binds IPv4. The name is
  `pm_machine_core::device_name`: the host's name less its domain (`gethostname`), or on Android
  `ro.product.marketname` / `ro.product.model` read with bionic's `__system_property_get`, no JNI.
  The id is `ApiSettings::id_or_new`, sixteen hex digits made once, beside the code; the state's
  `app.id` and `app.device` carry both, and `GET /api/v1/discover` (`DiscoveryDto`, open without
  the code, `server::DISCOVER_PATH`) answers them to a sweep.
- **Finding.** `ConnectForm::looking` holds a `discover::Finder` while the form is open:
  `ServiceDaemon::browse`, drained without waiting by `Finder::poll` each frame
  (`App::poll_remote`), and `discover::sweep`, 32 threads asking `GET /api/v1/discover` of each
  address of this machine's networks at the app's own API port, this machine's own addresses
  first (another app on this computer), then outward from it, nearest first. A network is walked
  when it is up, not a tunnel, a loopback, a link-local or a virtual adapter
  (`connect::looks_virtual`), and a /22 at most; two at most, ranked as the address card ranks
  them. 300 ms to connect, 800 ms to answer, ten seconds in all; an answer counts when its `app`
  is `pianomachine` and its `id` an id. The apps found are kept by id, this app's own left out:
  an mDNS answer replaces what was seen (its address may have moved), a sweep's only adds.
  A goodbye drops an app; silence does not.
- **The address of an mDNS answer** is `discover::best_address`: one on a network this machine
  is on (the first three numbers of one of its own addresses), then a home router's numbers, as
  `connect::rank_of_address` ranks them. A sweep's is the address that answered.
- **The form** puts the apps found above the address and the code, under a heading (*Looking on
  the home network…* until one is found), the selection on the first found until a key or a press
  moves it. Picking one connects at once with the code kept for its id
  (`Settings::remote_codes`) or, failing that, the last app's at the same address; else it fills
  in the address and selects the code, saying whose code to type. `App::know_remote` keeps the
  code by id once the controlled app's state says its id (`Remote::app_id`), once a connection,
  so a code typed, scanned or found ends up kept the same way. A code the app refuses (a 401:
  `Remote::code_refused`) is forgotten by `App::forget_refused_code`, by id and as the last app's,
  so the next pick asks for it: the other app made a new code or its page chose a password. The
  code line takes what a password may hold (`pm_api::auth::is_password`), not only digits.
- **Android** holds a `WifiManager.MulticastLock` from `onStart` to `onStop`
  (`MainActivity.kt`), with `CHANGE_WIFI_MULTICAST_STATE` and Wi-Fi declared not required. **iOS**
  opens no mDNS socket (`discover/ios.rs`: `MULTICAST` false) and sweeps; its plist has
  `NSLocalNetworkUsageDescription`, for the prompt iOS shows before the first address on the
  network is reached.
- **`PM_NO_MDNS`** (any value but `0`) opens no mDNS daemon, `discover::daemon` being the one
  place that opens one; `.cargo/config.toml` sets it for a checkout's runs and tests. The sweep is
  plain TCP and runs either way. `task test-mdns` announces and finds over the real network;
  `--remote-form` draws the form in a screenshot once an app is found.

Measured on this computer (2026-12-15): an app announced was found by mDNS in under a second, at
its Hyper-V address first and its Wi-Fi address a moment later (the ranking settles on the
Wi-Fi); with mDNS declined on both, the sweep found it on the first probe.

## In the app

`App::controlling` holds the `Remote`. While it is `Some`, the main loop hands it every key, text,
mouse and wheel event before its own screens see them (`App::remote_event`), draws it instead of
them (`App::draw_remote`), and pauses this app's song at every frame, whatever asks it to play
(`App::poll_remote`); a right-click is `Remote::press_right`. Esc, or a device's BACK, closes a
list, the menu or the panel open, then leaves.

The song list's *Remote* (everywhere but on a television, which is the app controlled) opens
`ConnectForm`, a list like the favorites folders' with the apps found ([above](#finding-the-app))
over two lines typed into, filled in with the
app controlled last (`remote` in `settings.json`). `App::open_remote(RemoteTarget)` is the one way
in for the form and for a QR code's link; it remembers the target. `--remote ADDRESS
[--remote-code CODE]` starts the run controlling it without remembering, and with `--screenshot`
draws the remote's screen once the app has answered, `--panel` open (`Remote::show_panel`; a
sheet's name for a compact screen's).

**The remote speaks the app's language** (`Remote::follow_language`, at the end of each
`Remote::poll`): once the copy's `app.locale` (from the state, then the `app` event) is a tag it
has not followed yet, it calls `words::set_locale(words::chosen_or_system(tag))`, the switch
Ctrl+L uses, so every word on the next frame (pm-machine-core's catalog, pm-display's through each
frame's locale, the app's) is in it. An empty tag, from an app older than the field, leaves the
language alone. The language spoken before is kept in `Remote::own` and put back when the
`Remote` is dropped (leaving, by any way), so the settings and `--locale` are never touched. In
tests the language is held per thread (`words`' `NOW` is thread-local under `cfg(test)`), so a
test that switches it cannot change another's words.

## What was found building it

- The app's transport commands answered before the audio thread had played or paused, so their
  reply could not carry a version that had the change. They now wait for it (`transport_settled`),
  and every order publishes the state before it replies; see [api.md](api.md#the-version-a-reply-carries).
- The API describes whole panels, and a compact screen shows sheets: rather than describe the
  sheets too, the sheet is picked out of its panel's description in `pm-display`, held by a test
  to the sheet the app lays out from the same state.
- A choice of a list's lines, which the API offers in place of the app's *Change* (so a page sets
  it with no list on the app's screen), is turned back into *Change* here, so the remote's panel
  looks as the app's does and a long list of ports does not crowd the row.
- `SongFrame` draws the remote's title row and bar as is: it takes plain values, not the app's
  song, so nothing in `pm-display` changed for it but the song list's button and its picture,
  `Glyph::Remote`.
- The app's lane label was drawn from the keyboard's edges; `draw_lane_number` now takes the box's
  edges, and `draw_lane_box` labels a box with no notes the same way, so the remote's Stage has
  the app's own labels. Arrange's bar and boxes moved out of `Screen` into free functions for the
  same reason.
- `StageDto` lacked what the panels draw that the admin page does not: a part's kind (its
  picture), whether it sings, whether it plays on no lane, a lane's default name, the letter a new
  lane takes, and whether the song has a chart and words. They were added to the API, defaulting
  when absent ([api.md](api.md#the-stage-the-lanes-and-the-parts)).
- `--panel lanes|parts` applies to the remote's screenshot too.

## Measured on a television

On a Google TV Streamer (32-bit ARM, the slowest device the app runs on), controlled from a
computer over the home network (2026-12-15):

- **A divider's step answers in 6 to 23 ms**, a lane made in about 10 ms, opening a song in
  about 30 ms; play and pause in 25 to 40 ms, since they wait for the player
  ([api.md](api.md#the-version-a-reply-carries)). With one request on its way and the last asked
  winning, a drag sends 40 or more steps a second, so it glides: plain HTTP with server-sent
  events is enough, and the WebSocket the plan held in reserve was not built.
- The song list of 1383 songs pages and searches with no wait to notice; the address card shows
  both codes at 1920×1080.
- The remote's own words and the panels' (the app's description) were in two languages when the
  two apps spoke different ones; the remote now speaks the app's while it controls it.

## Not done

- **Discovery on a television, a phone and an iPad**: announcing, mDNS and the sweep were tried
  between two apps on one computer; the multicast lock on Android, the sweep and the local
  network prompt on iOS, and a television found from a phone are not tried yet.
- **Following an app to a new address while controlling it**: a remembered app found at another
  address is connected to from the list; one whose address changes while it is controlled is
  said to be away until the remote is opened again.
- **The parts band's dashes**, which are the song's notes: the remote has no notes, so its band
  button switches the app's band and shows none.
- **A phone or a tablet as the remote, by touch**: tried from a computer against a television;
  a finger on a phone's or a tablet's screen, its on-screen keyboard and BACK are not tried yet.
