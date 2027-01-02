# The API

> Part of the [architecture notes](../ARCHITECTURE.md). Product decisions live in
> [`docs/decisions/`](../decisions/); this file says how the thing is built.

`crates/machine/pm-api` is the app's HTTP API: KaraokeMachine's `km-api` in shape, with its module
names and route paths so a piece moves between the two with the least translation. **It is the
contract every client keeps**: the Package Builder's ▶, the admin page, a script. The admin page
is one client of it and uses no route of its own
([the decision](../decisions/interface.md#an-admin-page-on-the-home-network-sets-up-everything-but-the-notes)),
so everything below is documented here, stable, and JSON in and out.

| Module | What | `km-api` |
|---|---|---|
| `routes` | every path (`ROUTES`), and the router | the same |
| `machine` | `Controller`, the seam the app implements; `ControlError`, `FileOut` | the same |
| `dto` | the wire format | the same |
| `handlers` | one function per route; the multipart field names | the same |
| `live` | `Live`: what the app shows, its versions, and the event channel | none |
| `error` | `ApiError`, the one JSON error shape, and its `CODES` | the same |
| `auth` | the code: made, compared, counted, kept in a cookie | `auth` (the PIN) |
| `server` | `ApiState`, the guard, `Server` (bind and serve on a thread) | the same |
| `connect` | `DEFAULT_PORT` (7370), `Reach`, the home network's address | the same |
| `testing` | `TestMachine`, an in-memory app, `serve`, `Peer`/`SeenFrom`, a simulated home network, and `ClosedPort`, a port held that refuses every connection, for a test of an app that is not there (`testing` feature) | the same; `Peer` and `SeenFrom` are new |
| `page` | the admin page at `/admin/` and its files (below) | `km-admin-pages` |
| `words` | the page's own words, a catalog in `i18n/` | `km-admin-pages`' `words` |

## Routes

Every path is under `/api/v1`. A request from the network gives the code (below).

| Route | Does |
|---|---|
| `GET /discover` | `DiscoveryDto` `{v, app: "pianomachine", id, name, version}` (the song library's says `app: "pm-library"` and `auth`, whether it has a read password): what the app is, **open to the network without the code**, for a remote's sweep; what the mDNS announcement says ([the remote's notes](remote.md#finding-the-app)) |
| `GET /state` | `StateDto`: the app's name, version, language (`app.locale`), id (`app.id`) and device's name (`app.device`), the song open (with its `views`, the `view` put back, `view_changed`, the favorites `folders` it is in, and `browsing`, true while the app's screen shows the song list over it), the transport, the setup (lanes and parts), the `stage` (below), the `library` (counts of songs and packages, the folders, Recent's keys), the panels described, `midi` (the title row's MIDI tags, below; `null` without MIDI), `sounding` (the parts with a note sounding now, by number, as the app's lights show them), and the `version` they are at |
| `GET /events` | Server-sent events of what changes (below) |
| `GET /songs` | `SongPageDto` `{total, offset, songs: [SongRowDto]}`: the song list as the app's search and filters show it. Query: `q` (the search), `filter` (`all`, `recent`, `favorites` with `folder`, `package` with `package`, `files`), `language` (a tag), `offset`, `limit` (100, at most 500). A row is `{key, title, artist, duration_ms, parts, package, language, folders, problem, play, sing}`; 400 for a filter it does not know or one missing its number |
| `GET /songs/languages` | `[LanguageDto]` `{tag, name, songs}`: the languages the song list's language filter offers |
| `POST /songs/open` | `{"key": "sha256:…"}`: opens that song of the list on the app's screen, as a click on its row; `NowPlayingDto`; 404 `unknown` for a key not in the list |
| `GET /packages` | `[PackageDto]`: each package the song list reads, with its song count, its `id` (empty for the folder of files) and `library: true` for a [song library](library.md)'s copy |
| `GET /favorites/folders` | `[FolderDto]`: the favorites folders, by `index` |
| `POST /favorites/folders` | `{"name"}`: makes a folder. `ReportDto` |
| `PUT /favorites/folders/{folder}/name` | `{"name"}`: renames it. `ReportDto` |
| `DELETE /favorites/folders/{folder}` | Deletes it and its stars; 422 `rejected` for the last one, which the app always keeps. `ReportDto` |
| `POST /favorites/folders/{folder}/songs` | `{"key", "put"}`: stars a song into the folder (`put: true`) or takes it out, as the ☆ list does. `ReportDto` |
| `GET /favorites` | The favorites as the file the favorites list exports (`attachment`) |
| `POST /favorites` | Multipart `file` (that file), optional `folder` (an `index`): adds its songs, into that folder or as the file's folders; takes nothing away. `ReportDto` |
| `GET /song/views` | The open song's views file (`attachment`); 409 `no_song` with none open |
| `POST /song/views` | Multipart `file` (a views file): adds its views to the open song, a view of the same name replaced, as a QR code's are. `ReportDto` |
| `POST /song/views/save` | Optional `{"name"}`: saves the open song as it is as a new view (the app's next free name without one). `ReportDto` |
| `POST /song/views/{view}/update` | Saves the open song as it is into that view |
| `POST /song/views/{view}/apply` | Puts that view back, as a click on it in Views |
| `PUT /song/views/{view}/name` | `{"name"}`: renames it |
| `DELETE /song/views/{view}` | Deletes it. Each of these answers `ReportDto`, 409 `no_song` with no song open, 404 `unknown` for a view the song has not; `{view}` is its index in `song.views` |
| `PUT /song/browsing` | `{"value": true}`: the song list on the app's screen, as the title row's ‹ Songs (the song paused and kept open); `false`: back to the song open, as the list's *Back to the song*, 409 `no_song` with none open; 204 |
| `PUT /song/panel` | `{"value": "lanes"}` (`parts`, `practice`, `view`, `settings`): that side panel open on the app's screen, as its tab opens it (a compact screen's Lanes sheet for `parts`); `null` or no body closes the one open; 404 `unknown` for another name; 204. A remote's right-click on a tab sends it |
| `GET /panels` | `[PanelDto]`: the panels described (Practice, View and Settings so far) |
| `GET /panels/{panel}` | One panel described |
| `POST /panels/{panel}/controls/{control}` | Sets a control (below); answers the panel as it is then. A control only the app's own screen may press (`views-folder`, `choose-bank`, `listening`, `api-card`, `color-guide`, `bluetooth`, `check-updates`) is refused, 403 `local_only` |
| `GET /stage` | `StageDto`: the Stage, the lanes and the parts (below); 409 `no_song` with none open |
| `PUT /stage/every` | `{"value": true}`: All parts on, or `false` off, the Stage shown, as the title row's All parts |
| `PUT /stage/band` | `{"value": true}`: the parts band over the Stage shown, or `false` hidden, as the title row's Parts band (`stage.band`); with lanes the app remembers it, with none it lasts for the song open |
| `PUT /stage/dividers/{divider}` | `{"value": 40}`: the divider's first side to that percent of its split, as a drag puts it (snapped, never under 10%) |
| `POST /stage/lanes/{lane}/move` | `{"onto": "B", "to": "left"}`: drops the lane on another's box, as Arrange does: `left`, `right`, `top`, `bottom` docks it there, `middle` swaps the two; All parts gives way to the Stage |
| `PUT /stage/layout` | `{"value": "A:40\|(B/C)"}`: stands the lanes as the layout's text says, as a shape of Arrange's *Shapes* (`stage.shapes` lists them) |
| `POST /lanes` | `{"part": 2}` or `{"shows": "chords"\|"lyrics"}`: a new lane, as *New lane* makes it (`stage.new_lane` lists what it offers); 422 `rejected` with no room, in the app's words |
| `POST /lanes/clear` | Every part off its lane, as the app's `0`: the lanes of notes go with them, those of chords and lyrics stay. The admin's *Clear all lanes*, after its second press |
| `DELETE /lanes/{lane}` | Removes the lane, its parts on no lane: the second click Remove lane asks for, given at once |
| `PUT /lanes/{lane}/name` | `{"name"}`: names it; empty takes its name away |
| `PUT /lanes/{lane}/letter` | `{"value": "B"}`: the two lanes swap letters, each keeping its settings and parts |
| `PUT /lanes/{lane}/settings/{setting}` | `i-play`, `solo` (a lane that sounds) and `hide`: `{"value": true}`, or no body to turn it over; `wait` (a lane of notes, `can_wait`): `{"value": true}` or no body makes it the lane wait mode waits on (`wait`), and `false` on that lane is 422 `rejected`, since one lane of notes always is; a setting of the lane's `settings` (`shows`, `from`, `drawn`, `bass`, `clef`, `drums`, `simplify`): `{"value": "staff"}`, an option's `id` |
| `PUT /lanes/{lane}/open` | `{"value": true}`: the lane's parts shown in the app's Lanes panel, or `false` folded away, as a click on its header there |
| `POST /lanes/{lane}/spotlight` | Finds the lane's parts' notes on the screen for two seconds, every other part fading back, as a part's spotlight does for one part: the admin's press on a lane's letter |
| `PUT /parts/{part}/settings/{setting}` | `lane`: `{"value": "none"\|"A"\|"new"}`, an `id` of the part's `lanes`; `mute`, `solo`: as a switch; `color`: `{"value": "#ff8000"}`, or no body for the part's own |
| `PUT /parts/chord-part` | `{"value": 2}` (a part) or `"auto"` |
| `POST /parts/{part}/spotlight` | Finds the part's notes on the screen for two seconds and picks it, as pressing its number in the app's Parts panel |
| `POST /parts/{part}/pick` | Picks the part out in the app's Lanes and Parts panels, as a click on its name there, and nothing more |
| `POST /parts/reset` | Every part back as the song opened: Reset's second press, given at once. These answer `StageDto` as it is then; `{lane}` is a letter, either case, 404 `unknown` for one the song has not, as for a part, a divider or a setting; 422 `rejected` for a value it does not take |
| `POST /transport/play`, `/pause`, `/restart` | As the bottom bar's buttons; 204 |
| `POST /transport/seek` | `{"position_ms": n}`; 204 |
| `POST /admin/packages/upload` | Multipart, any number of `file` parts: `.pmpkg` packages, `.mid`/`.midi`/`.kar` songs. A package is added to the song list, a song opened, each as a file opened in the app is. `ReportDto`, a line a file in the app's words; 415 `not_taken` for anything else |
| `DELETE /admin/packages/{id}` | Takes the package of that id away. `ReportDto`. Only the song library answers it ([`library.md`](library.md)); the app answers 404 `unknown` |
| `GET /song-library` | `SongLibraryDto` `{library: {id, name, address} \| null, state, packages, songs}`: the [song library](library.md) the song list shows beside the device's own, and how its copy stands (`none`, `copying`, `ready`, `unreachable`, `password`, `failed`) |
| `PUT /song-library` | `{"address", "id"?, "password"?}`: uses that library from now on, in place of any other, after asking it there and then; `SongLibraryDto`. 403 `password_needed` when it wants its read password or the one given is wrong, 503 `unavailable` when nothing answers, 422 `rejected` for anything else, each with the app's sentence |
| `DELETE /song-library` | Stops using it, its copy deleted; `SongLibraryDto` |
| `GET /song-library/found` | `[{id, name, address}]`: the song libraries heard on the home network in three seconds |
| `POST /admin/login` | `{"code": "482913"}` (or the person's password): sets the `pm_code` cookie (HttpOnly, SameSite=Strict, a year, percent-encoded) for a page; open without the code; 204 |
| `GET /admin/password` | `PasswordDto` `{chosen}`: whether the network is asked for a password the person chose rather than the code the app made; never the secret |
| `POST /admin/password` | `{"password": "…"}`, KaraokeMachine's route: 4 to 64 signs of plain ASCII, no space (`auth::is_password`), else 400. `Controller::set_password` keeps it, on the app and on the song library (the trait's default refuses, 404); the server asks for it at once; 204 with the new cookie, so the browser that set it stays in |
| `POST /debug/play-upload` | The Package Builder's ▶. Multipart `file` (MIDI or KAR) and `entry` (a package's `SongEntry` as JSON). Plays it as the package would; `PlayedDto` |

Anything else is a JSON 404. Every failure is `{"error": code, "message": sentence}`, the codes in
`ApiError::CODES`: `bad_request` 400, `code_needed` and `wrong_code` 401, `forbidden` and
`local_only` (a control only the app's own screen may press, [below](#nothing-picks-a-path)) and
`password_needed` (a song library's read password, [`library.md`](library.md)) 403,
`not_found` and `unknown` (a panel or control) 404, `no_song` 409, `too_large` 413, `not_taken`
415, `rejected` 422 (the app's own sentence, in its language), `too_many_tries` 429, `unavailable`
503, `internal` 500. Files are limited: 16 MB a song, 256 MB a package, 4 MB a text file.

`/discover` is `km-api`'s, for the same reason: a remote finding the app. Since 2026-12-15 the app
also announces itself over mDNS while it listens on the home network (`discover::Advert`, held by
`App::start_api`); see [the remote's notes](remote.md#finding-the-app).

## The live channel

`GET /events` is `text/event-stream`. Each event's `event:` is its kind, `id:` its version, and
`data:` one JSON object carrying `version` and what changed:

| Kind | `data` | Sent when |
|---|---|---|
| `state` | the whole `StateDto` | first, on connecting; and again after a client fell behind |
| `song` | `{"version", "song"}` (`null` with none open) | a song is opened or closed, its views change, the screen goes to the song list over it or back (`browsing`) |
| `transport` | `{"version", "transport"}` | play or pause, the speed, the loop, the length change; the position jumps more than 400 ms from where it was heading; once a second while playing |
| `setup` | `{"version", "setup"}`, a views-v3 view | a lane or a part changes |
| `stage` | `{"version", "stage"}`, a `StageDto` (`null` with no song) | a lane, a part, a box or a divider changes, the window's shape, or their words |
| `panel` | `{"version", "panel"}`, one `PanelDto` | a control of that panel changes: a setting, a practice aid |
| `library` | `{"version", "library"}` | a package or a song is added, a folder made, renamed or deleted, a star given or taken, Recent changes |
| `midi` | `{"version", "midi"}`, a `MidiDto` (`null` without MIDI) | a MIDI port opens, closes or changes, its level, Thru, or their words |
| `sounding` | `{"version", "sounding"}`, the parts sounding now by number | a part starts or stops sounding, as the app's lights show it; the app publishes ten times a second at most, so neither is sent more often |
| `app` | `{"version", "app"}` | the app's language changes (a page reloads in it) |

**Versions count every change**, one each, so a client that sees a gap knows it missed one and
asks `GET /state` again (or reconnects, which starts with `state`). A client that falls more than
256 events behind gets `state` again in place of what it missed. The position is not sent every
frame: a client moves its clock on from the last `transport` while `playing`.

### The version a reply carries

**Every reply of the API but the live channel's carries a `pm-version` header**
(`pm_api::VERSION_HEADER`, 2026-12-14): the version of the last change the app had published
when it answered, 204s and refusals included. A command's reply is sent only once the app has
applied the command and published what changed, so the change is in the state by that version:
a client that showed a press at once (the app's own remote) keeps showing it until its copy
reaches the reply's version, then takes the app's state, whichever of the reply and the event
arrives first. A command that changed nothing answers the version it found. Bodies are as they
were, so a client that reads no header loses nothing; the admin page reads none.

How the reply waits: `server::versioned`, a layer over the API's routes, reads `Live::version`
after the handler answered. The app's `Machine::run` publishes (`App::publish_live(true)`) after
an order's work and before its reply, and `/debug/play-upload` waits for its `Order::Play` to be
shown and published likewise. The transport is taken by the player on its own thread a buffer
later, so `Machine::transport` asks the main loop again, each time publishing, until what the app
shows has it (`App::transport_settled`: playing or paused as asked, or within 400 ms of where a
seek or Restart put it), at most two seconds (`SETTLE`), else it answers 503 `unavailable`
rather than a version the change is not in. With no player or no song there is nothing to wait
for. `TestMachine` publishes within each command, and `tests/surface.rs` pins that a reply's
version is its event's.

How it is made: `pm_api::Live` holds the last `StateDto`. The app calls `App::publish_live` from
its main loop (at once after an event or an order, else every 100 ms, and only while the API
listens) with a `Snapshot` of what it shows; `Live::publish` compares it with the last, raises the
version once for each part that changed, keeps it and sends it on a `tokio::broadcast` channel.
`Live::subscribe` hands a new client the state and the receiver under one lock, so no event falls
between them. The stream ends when the server stops.

## The panels described

A panel's description is made by **the code that lays it out**: `SidePanelLayout::describe`
(`pm-display`) runs the panel's own row functions with `Rows.described` set, so `row`, `section`,
`begin` and `end` record each row's words and its `Control` instead of drawing, with every
section open. A row added to a panel is in the API with nothing else to change, and the two cannot
drift. `pm_display::PanelDescription` holds the result: groups (a section, or Practice's unnamed
groups), rows with the label and hint in the app's language, and each control with the `SideHit`
each of its parts answers to.

The API gives it as `PanelDto`: `{id, title, groups: [{section: {id, title, hint}, rows: [{id,
label, hint, control}]}]}`, the control tagged by `kind`:

| `kind` | Fields | Set with `value` |
|---|---|---|
| `switch` | `on` | `true`/`false`, or no body to turn it over |
| `stepper` | `value` (as shown), `number` (`value`, `min`, `max`, `step`) where it is a number | `"up"`/`"down"`, or a number to step to |
| `choice` | `options` (`id`, `label`), `chosen` | an option's `id`, or its index |
| `button` | `label` | no body |
| `buttons` | `buttons` (`id`, `label`) | a button's `id`; no body when there is one |
| `value`, `info` | `value` | nothing |
| `unavailable` | none: a switch greyed out, off, its hint saying what it needs | nothing |

**The names are the contract.** A panel is `lanes`, `parts`, `practice`, `view` or `settings`
(`PanelId::key`); a section `lyrics`, `notes`, `chords`, `keyboard`, `lanes`, `sound`, `midi-out`,
`midi-in`, `language`, `general` or `updates` (`PanelSection::name`, the names the settings keep folded sections by); a control is
`SideHit::control_id` (`speed`, `transpose`, `metronome`, `count-in`, `wait`, `click-volume`, `loop`,
`colors`, `lyrics`, `note-names`, `hit-line`, `staff-line`, …) and an option or button
`SideHit::option_id` (`up`, `down`, `pitch`, `part`, `octave`, `start`, `end`, `clear`, an
enum's own `name()`). They are written out once, in `pm-display`'s `described.rs`, and a test pins
them; renaming one breaks clients, so it is a change of the contract.

**A command presses what a click would.** `POST /panels/{panel}/controls/{control}` reaches the
main loop as an order (below); `App::set_control` describes the panel as it is, finds the row,
and presses its hit through `App::side_click`, the panel's own click handler. A stepper set to a
number is pressed until it is there or moves no further. Only a control the panel shows now can be
set, so the API can do nothing the panel could not. So Practice's `wait` (wait mode, kept per song) is a switch only while a MIDI input is
connected; with none it is an `unavailable` row (a switch greyed out) saying one is needed, and
with no MIDI in the build no row at all. The numbers behind Practice's steppers
(`number`) come from `pm_machine_core::practice`'s bounds, filled in by the app (`App::number`),
and so does the note timing, song or none: Settings' `note-timing`, −300 to 300 ms in steps of
10, so `{"value": -120}` to `POST /panels/settings/controls/note-timing` draws the notes 120 ms
early, for a television's picture delay.

**Both ways, in `pm-api`'s `described`** (the `display` feature, which brings `pm-display`; the
Package Builder, which draws no panel, builds without it). `PanelDto::from_description(described,
number)` is the way out the app gives its panels with. `PanelDto::to_description` reads one back
into the `PanelDescription` a device controlling the app lays out with
`SidePanelLayout::from_description`, each hit from its names (`SideHit::from_names`, a port
list's line by its place with `SideHit::line`), leniently: a newer app's section is a group with
no heading, its control the row's words with nothing to press (a choice or a stepper its value),
and only an unknown panel is `None`. `control_request(panel, hit)` is the request a click on such
a panel sends: `POST` to `/panels/{panel}/controls/{control}` with the body `handlers::set_control`
takes (a switch the state it is to take, not a turn-over, so a press sent twice leaves it as seen;
a stepper's `down`/`up`; a choice's option by name, by place where it has none; one of several
buttons by name; nothing for one button), and `None` for the panel's own Close and folds and for
what only the app's screen may press. Tests send every panel the app describes over JSON and back
unchanged, and give every hit a client is shown a request.

Practice, View and Settings are described this way. Lanes and Parts are not rows: a card a lane with
its parts, a row of switches a part, and the Stage's boxes. They are the Stage, below.

### Nothing picks a path

**No control that picks a file or a folder on the app's machine, or changes who can reach the API,
is described to a client or pressed for one** (see [the
decision](../decisions/interface.md#an-admin-page-on-the-home-network-sets-up-everything-but-the-notes)).
`SideHit::local_only` names them: `ViewsFolder` (the views folder's Change, a folder dialog),
`ChooseBank` (the bank's Choose…, a file dialog) and `Listening` (*Playing from outside*: off would
cut the client's own connection, and the home network would open the API to every device on it).
Choosing among the app's own options stays: Default bank, the download of the recommended bank, a
language, a MIDI port, the address card's Show.

It is held in two places. The app describes every panel for the API through
`PanelDescription::for_clients`: a button of them goes, with its row when it was the only control
(the views folder's row), a choice of them becomes a `value` of the option chosen (*Playing from
outside: Home network*), and a group left empty goes; `App::set_control` reads that description,
so it finds no such row to press. And `pm-api` holds it by name, whatever an app describes:
`dto::LOCAL_ONLY_CONTROLS` (`views-folder`, `choose-bank`, `listening`) are taken out of every
panel `Live::publish` keeps (so `/state`, `/panels` and every `panel` event), and
`POST /panels/{panel}/controls/{control}` answers one with 403 `local_only` before the app is
asked, from this device as from the network.

### Nothing opens on the app's screen

**A command from the API never opens a menu, a list, a sheet or a dialog on the app's screen; a
choice is described with its options and set directly** (see the same decision). The client does
not see that screen, so a list opened there waits for a remote, and the client never learns what
was picked. `SideHit::screen_only` names what only acts there: `Language`, `MidiOut` and `MidiIn`
(each opens its list), `ApiCard` (the address card), `ColorGuide` (the guide's sheet),
`Bluetooth` (the system's pairing dialog) and `CheckUpdates` (answered only by a notice and the
song list's offer). `for_clients` turns a button of them into `info`, keeping the row's words (the
address, the version), and `pm-api`'s `dto::SCREEN_ONLY_CONTROLS` (`api-card`, `color-guide`,
`bluetooth`, `check-updates`,
`licenses`, `privacy-policy`, `remove-samples`) are refused with `local_only` and shown as `info` likewise.

The three lists a client may choose from are offered as choices instead, by
`App::offer_lists` before `for_clients`, through `PanelDescription::offer_choice`:

- `language`: the language list's lines (*System language: …*, then each language by its own
  name), the option ids `system` and each locale's tag (`en`, `pt-BR`), set with
  `SideHit::SetLanguage`, as a pick in the list does (`App::pick_language`).
- `midi-out` and `midi-in`, while MIDI runs (it starts with the audio): the port lists' lines
  (`PortList::labels`: the built-in synthesizer or no input, each port, and a device's line that
  takes its input as well, named for the device), set by index with `SideHit::MidiOutLine` and
  `MidiInLine`, as `MidiState::pick` does. The ports are read at most every two seconds
  (`machine::PORTS_EVERY`, kept in `App::api_ports`), since the panel is described ten times a
  second, and a pick reads the same list the choice was described with.

The controls drawn by hand on the page act directly too: the Stage's and the lanes' and parts'
routes press an option's hit (a lane's setting, a part's lane, *New lane*'s kind, a letter to
swap), each of which closes any list rather than opening one, and the song list, favorites and
views have routes of their own.

## The Stage, the lanes and the parts

`StageDto` (`App::stage_dto`, in the app's `machine/stage.rs`) is what the Stage's boxes, the
Lanes panel and the Parts panel show: `every` (All parts on the app's screen), `arrange` (false
on a phone's screen, whose lanes stand in shapes only), `aspect` (the stage's width over its
height), `layout` (its text), `lanes`, `dividers`, `shapes`, `parts`, `new_lane`, `chord_part`
(`options` `auto` and each part that names chords, `chosen`), `free` (the letter a new lane takes,
absent with all six used), `has_chart` and `has_lyrics` (whether the song has a chord chart and
words, which *New lane* offers), and `key` (the key it starts in, as it sounds: `Bb`, `F#m`; absent
where it is not known), which names the key each fret of a lane's `capo` setting is played in. Parts by channel is not here: it is
View's `by-channel` switch, set as any described control (`POST
/panels/view/controls/by-channel`).

- **A lane**: `letter`, `name`, `called` (its name, else its one part's name or its parts' families, else what it shows),
  `default_name` (what it is called with no name given, its one part's or its parts' families),
  `badge` (what it shows, worded), `shows`, `color` (its letter's), `i_play`, `solo`, `hidden`,
  `sounds` (it has I play and Solo), `parts`, `settings` (`id`, `label`, `value` worded, `options`
  by `id`, `chosen`), and `rect`, its box in shares of the stage from 0 to 1 (none while hidden).
- **A divider**: `id`, `split` (`across`: side by side; `down`), `percent` (its first side's
  share), `gap` (where it is grabbed) and `span` (the split's box, what a drag measures across),
  in shares of the stage.
- **A part**: `name`, `lane`, `muted`, `solo`, `color` (`#rrggbb`), `own_color`, `chord_part`,
  `kind` (its picture: `PartKind::name`, as `keys`, `bass`, `drums`, `voice`), `sings` (the song's
  words are its), `off_lane` (played on no lane: heard, not drawn), and `lanes`, its lane chip's
  list by `id` (`none`, a letter, `new`) with `chosen`.
- The fields `free`, `has_chart`, `has_lyrics`, `key`, `default_name`, `kind`, `sings` and `off_lane`
  are what the app's remote needs to draw the Lanes and Parts panels as the app does; a client
  older than them reads them as absent (`#[serde(default)]`).

**Described from the panel's own lists.** A lane's settings and their values, *New lane*'s list and
each part's lane chip's come from `LanesView::describe` (`pm-display`'s `lanes.rs`), the lists
the Lanes panel hangs from its buttons (`LanesDescription`, `DescribedLane`, `DescribedOption`
in `described.rs`); an option's `id` is `LanesHit::option_id`, a setting's `LaneSetting::name`,
the names a view keeps. A command finds the option and presses its hit with `App::lanes_click`,
so the API offers what a click offers and does what it does. A lane's switches press its card's
`IPlay`, `Solo` and `Hide`; a part's Mute, Solo and color run the Parts panel's
`toggle_muted`, `toggle_solo` and `set_part_color`.

**The boxes are Arrange's.** The rects and dividers are `Layout::rects` and `Layout::dividers` on
the stage as the screen last laid it out (`Screen::layout_area`), divided by its size. A divider
set to a percent is dragged by `Loaded::drag_divider` with the pointer where that share puts it,
so it snaps and stops as a drag does; a lane moved is dropped by `Loaded::drop_lane` (`dock` or
`swap`); a layout is `Layout::parse` stood by `Loaded::set_shape`. Remove lane and Reset, which ask
twice on the app's screen, are done at once: a client asks its person itself. The page asks as the
screen does, all in its script: the first press lights the button with the screen's *Sure?* words
and a toast says what a second press does; a second within 2.5 s (`ASK_AGAIN_MS`, the app's
`RESET_CONFIRM_FOR`) sends the route, and the button goes back after that. Like the screen, an empty
lane of notes (`shows` `notes`, no `parts`) goes at the first press.

## The admin page

`page` serves the page at `/admin/` (`/` and `/admin` redirect there): `static/admin.html` with
the app's language, its title and its words (`words::messages`, the `i18n/` catalog as JSON, `<`
escaped) filled in, beside `admin.css` and `admin.js` from `static/` and `songmachine-lib`'s
`sm-web-static` `ui.js` (its toast tray). The page and its files are open from the network, as the
login is; every route it calls asks for the code.

**It is drawn as a settings window**, KaraokeMachine's owner's page's
([the decision](../decisions/interface.md#the-admin-page-is-drawn-as-a-settings-window-as-karaokemachines-owners-page)):
`admin.css` is that page's `km-admin-pages/static/admin.css` adapted, and the whole of the look
(sm-web-static's `style.css` is no longer linked). `PAGE_CSS` is public: the song library's page
serves the same file at the same path ([`library.md`](library.md)). The parts, and where they live:

| Part | Where |
|---|---|
| Sidebar (`aside.side`, `.who`, `nav.tabs` with an SVG icon each), a bar across the top under 50rem | `admin.html`, `admin.css` |
| A section (`.card`, a small uppercase `h2` over rows), a row (`.row`: `.what` left, `.how` right) | `admin.css`; `drawRow` in `admin.js` |
| A switch (`button.switch`, `role="switch"`, `aria-checked`), three choices or fewer as `.segmented`, a stepper | `drawControl` |
| The Song tab's strip of panels (`.tabstrip`, KaraokeMachine's Machine-tab strip) | `drawTabs` |
| Toasts at the foot, over the bottom bar: ui.js's `#toasts` tray, restyled as KaraokeMachine's notice, one animation each (ui.js drops a toast when its animation ends) | `admin.css` |
| The code asked in a card, without the window (`body.centered`, `.sign-in`) | `showLogin` |

`admin.js` is a client of the routes above and nothing else. **The tab shown is `page`** (`song`,
`songs`, `view`, `settings`), kept in the address's fragment and first chosen by whether a song is
open; **the Song tab's panel is `sub`** (`lanes`, `parts`, `practice`, `views`), kept in
`localStorage`; `shown()` is the panel drawn now, into `#song-panel` or `#page-panel`. The page
follows the app between the song and its list (`followScreen`, on a `song` event or a whole state):
a song opened or returned to shows the Song tab, the list shown over it the Songs tab, and on View
or Settings the page stays. ‹ Songs and *Back to the song* send `PUT /song/browsing`; a row of the
list sends `POST /songs/open` and shows the Song tab. With the app's screen on the list while a song
is open, the Song tab says so, with *Back to the song*. The Song tab's head shows the MIDI ports as
the app's title row does, from `midi` (`MidiDto`: `connected`, the dot lit, and `tags`, each
`{text, opens}` in the app's words, from `App::midi_dto` over `Midi::tags`): a tag with `opens` is
a button that opens the Settings tab at that control's row (`midi-out` or `midi-in`, a `choice` of
the ports, [set directly](#nothing-opens-on-the-apps-screen)) and puts the focus on its list;
nothing opens on the app's screen; with no MIDI (a build without the `midi` feature) it is hidden,
as on the app. `GET /state` and `GET /events` keep it live (a gap in the versions fetches the state
again; an `app` event of another language reloads it), the panels are drawn from `PanelDto` with
one function per `kind`, and each control posts to `/panels/{panel}/controls/{control}`. The Stage
is drawn by hand from `StageDto` as a map in the proportions of `aspect`, a thumbnail (at most
26rem wide and half the window tall, the whole width on a phone) with *All parts*, *Parts band* and
*Shapes* as rows beside it (`PUT /stage/every`, `PUT /stage/band`, `PUT /stage/layout`); the same in
both of the app's views, since `rect` and `dividers` are the Stage's whatever the screen shows: each
lane a box placed by its `rect`, each divider a handle on its `gap`, a divider dragged sending its
percent as it moves, one request at a time, the last asked for winning, so the app's boxes follow
the drag. The Lanes and Parts panels are drawn from the same `StageDto`. The bottom bar shows while
a song is open, on every tab (`--footer-height`, measured, keeps the content and the toasts above
it). The song list pages `GET /songs` a hundred at a time; the star's popover lists the folders with
a box each, `POST /favorites/folders/{folder}/songs`; files dropped or picked go one at a time to
`/admin/packages/upload`. A 401 `code_needed` or `wrong_code` (a password chosen since, a new code
made) shows the code form, `POST /admin/login`, and the cookie keeps it for a year in that browser.
The Settings tab ends with a Password section (`#password-card`, `drawPassword`, `setPassword`):
`GET /admin/password` says which is in use, and a new password typed twice goes to `POST
/admin/password`; on a host without the route (404) the section is not shown. A refusal is said with the page's word for its `error`
code, or the app's own sentence for `rejected`.

**It opens no browser dialog**: `prompt()`, `confirm()` and `alert()` answer nothing in a webview
with no dialogs (the desktop app's own browser, an app's embedded page), and a button using one did
nothing there. A name is typed in place, as the app's lists rename a row: `startNaming` puts a
field (`nameField`, a `form.naming`) where the name shows, its text selected; submitting it (Enter,
a phone keyboard's Done, OK) sends the route, Esc or Cancel drops it, and an empty name is refused
where it would mean nothing (a view's or a folder's), let through where the route gives it a
meaning (a lane's, a new view's). The name typed lives in `naming`, not in the field, so a panel
drawn again by the live channel draws the field again with the text and the caret where they were.
A view's or a folder's Delete asks twice, as Remove lane does.

**Its words are a catalog**, `pm-api/i18n/*.ftl` with `sm-locale`, every locale in step with
`en.ftl`; the tests read `t("…")` in `admin.js` and `data-t` in `admin.html` and fail on a key not
in it, a key no one says, or an error code with no word.

## Who may: the code and the guard

`server::guard`, around every route:

- **Another site's page, never** (403): its `Origin` names a host other than the request's `Host`,
  or `Sec-Fetch-Site` says cross-site (`sm_web_guard`). A program sends neither; a page the app
  serves sends its own.
- **This device, with no code**: a request from the loopback address passes, as the Package
  Builder's ▶ needs, unless its `Host` is not the loopback (403): a DNS name rebound to
  `127.0.0.1`, which a page elsewhere can make a browser send.
- **The network, with the code**: in `x-pm-code` from a program, or the `pm_code` cookie from a
  page; 401 `code_needed` without it and `wrong_code` with another. Only `/admin/login`, `/discover`, the page and its files are open.
  Wrong codes are counted (`auth::Tries`): five from one address, or twenty in all, in a minute,
  and every code is refused (429) until it passes, so six digits cannot be tried through. The
  comparison takes the same time whatever it matches.

The code is six digits, never starting with 0 (`auth::new_code`, from `getrandom`), made at the
first start and kept in `settings.json` (`api.code`, `ApiSettings::code_or`); a run that keeps no
settings makes one for the run. **The person may replace it with a password of their own**
([the decision](../decisions/interface.md#a-password-of-ones-own-set-on-the-admin-page)):
`POST /admin/password` from the page; `api.chosen` marks it, and `code_or` then keeps anything
`auth::is_password` takes. The running server's code is a `server::Secret` (a lock over the code and
whether it was chosen), which the route and `Server::set_code` change, so nothing restarts. The
app's `App::choose_api_password` and `App::new_api_code` keep it in the settings and call
`api_code_changed`, which tells the server, drops the remote's link while a password is chosen and
redraws an open card. The cookie percent-encodes `;`, `,`, `"`, `\` and `%`, which a password may
hold. The app's id, which it announces itself by, is made and kept the
same way (`api.id`, `ApiSettings::id_or_new`, sixteen hex digits). The peer's address comes from
`ConnectInfo`.

## Listening

*Playing from outside* is `Listening`: `off`, `this-device` or `home-network` (`pm-display`'s
`panels.rs`, shown as a choice in Settings' General section). `Reach::bind_address` binds
`127.0.0.1` for this device and `0.0.0.0` for the home network. `ApiSettings::listening(television)`
reads it: an explicit `reach` wins; else the old `on` switch means this device, as before; else a
television starts on the home network and anything else off. `App::choose_listening` restarts the
server for the choice and writes what actually happened: a port in use leaves it off, with a
notice. `--api` and `--api-port N` listen on this device for a run, `--api-network` on the home
network, `--no-api` nowhere; none is written.

`run()` asks it with `pm_machine_core::tv::is_tv()`, after the window has opened and settled the
answer, so a television (or a run with `--tv`) starts on the home network.

While the home network is listened to, Settings has an *Address and code* row whose Show opens the
card: `pm_machine_core::api_card::card(address, code, chosen, remote)`, a `ChoiceList` with the
address's QR code (`sm-qr`), the address, the code spaced `482 913` (or, for a password chosen, a
line saying one is in use) and `api_card::NEW_CODE`, *New code*, shown over either screen as the
language list is. Nothing is selected at first, so Enter or Esc closes it as before; Down selects New
code, and Enter on it, or a click on it, calls `App::new_api_code`. A click outside closes it. The address is `connect::page_url`, the best of the
machine's addresses (`connect::rank`: a home Wi-Fi or Ethernet address before a virtual adapter's
or a tunnel's).

**Beside the page's code stands a second, for the app on a phone or a tablet to become a remote**
(2026-12-14, [the decision](../decisions/interface.md#the-app-is-its-own-remote-the-same-screen-with-no-notes)):
`pianomachine://r/<digits>`, `share::remote_link` of a `share::RemoteLink { host, port, code }`, in
the digits and check digits the folder and views links use. Its payload is `format(1) ipv4(4)
port(2) code(3)`, 27 digits; a link to `0.0.0.0`, to port 0 or with a code over 999999 is read as
damaged. IPv4 only: the server binds `0.0.0.0` and `connect::lan_address` gives one IPv4 address.
`App::start_api` keeps it as `api_remote`, from `lan_address` and `Server::port` rather than parsed
back from the page's address, and none when the machine has no home network address (the page's
address is the loopback's then, which no other device reaches): the card then shows the page's code
alone. The two codes are a `ChoiceList`'s `qr` and `beside` (`pm_display::QrBeside`, the second
code and both captions): side by side, or one over the other where that leaves them larger (a phone
held upright, a tablet), in white squares of one size so their captions line up. A link opened
(the system's camera on iOS and Android, `scan.rs` on a computer) comes back from
`SongList::take_link` as `Opened::Remote`, which `App::take_opened` hands to
`App::open_remote_link`, which starts [the remote](remote.md) as the song list's Remote does. `--api-card` draws the card in a screenshot, with no server listening.

## Serving

`Server::start(port, reach, code, controller, live)` binds synchronously (a port in use is its
error, not a log line later), then runs a two-worker `tokio` runtime on a thread named `api`,
serving with `ConnectInfo`. Dropping the `Server` tells the event streams to end, stops it
gracefully and joins the thread. The app holds it in `App::api` while it listens.

## The app's side

`pianomachine::machine::Machine` implements `Controller`. The server calls it on a blocking thread
(`spawn_blocking`). `play_upload` prepares the song there (`pm_pkg::prepare`, so a file that does
not read is refused in the reply) and sends an `Order::Play`. Everything else is an `Order::Run`:
a closure the main loop's `App::take_orders` runs with the app once a frame, answering through a
channel the request waits on for at most 20 seconds. So a command runs on the app's own frame, by
the code a key or a click runs: `App::open`'s path for a file sent (`SongList::add_package` for a
package, `App::load` for a song), `SongList::import_favorites_text` for favorites,
`App::take_views` (what a views QR code runs) for views, `App::control` for the transport,
`App::open_listed` for a song of the list, `SongList`'s folder edits (`make_folder`,
`rename_folder_to`, `remove_folder`, `file_song`) for the folders, and `App::song_view` (Views'
own save, put back, rename and delete) for the views. The song list's rows come from
`pm_machine_core::browser::matching`, the filter the app's list runs. A file
sent is written to a folder of the app's in the system's temporary folder while it arrives, under
its own name, and removed once the app has answered.

## The Builder's side

`pm_package_builder::app::Client` (KaraokeMachine's `km-package-builder::app`) is `reqwest` with no
TLS and a five-second timeout: `play_upload` alone, taking the field names and the DTOs
from `pm-api` so both ends agree. Settings keeps the app's port (`app_port` in the folder's
database), and the client is built for `loopback_url(port)`. `AppError` says each failure as a
catalog sentence; the app's own refusal is shown in its words.

## Testing

`tests/surface.rs` drives the router with `TestMachine`: every route served, each route's work
(files in and refused, favorites into a folder, views needing a song, the transport, the song
list searched and filtered a page at a time, a song opened by its key, folders made, renamed,
filled and never all deleted, views saved, put back, renamed and deleted, the Stage needing a song
and in the state, its dividers set, lanes moved and stood in a layout, lanes made, named,
switched, set, swapped and removed, parts put on lanes, muted, soloed, colored, regrouped, the
chord part and Reset, a `stage` event for a change, the page and its files
open from the network in the app's language), a described
control set by a command and described again, the controls that pick a path or who listens
neither described nor pressed (403 `local_only`, from here and from the network), nor anything
that opens on the app's screen, the live channel's first `state` and the versions
after it, the code (accepted in a header and a cookie, refused without it or wrong, counted, never
asked from this device), another site's page and a rebound name refused; and real servers on port
0 for each `Reach`, with a client following the channel while the server stops.

**No test listens beyond the loopback address**, since that makes Windows' and macOS' firewalls
ask about every new test binary. The home network is simulated instead:
`Server::start_seen_from(&Peer, …)` (`testing` feature) binds `127.0.0.1` and serves through a
listener (`testing::SeenFrom`) that hands axum, as each connection's `ConnectInfo`, the address
the test's `Peer` holds when it is accepted; `Peer::set` makes later connections another device.
The router, the guard and the handlers are the production ones, so over a real socket the tests
check no code (401 `code_needed`), a wrong one, the right one, the login route's cookie, the page
and the login route open, another site's `Origin` refused, and the sixth wrong code locking that
device out (429, the right code too) but not another. Production cannot reach it: it is a Rust
function absent without the `testing` feature, which only tests enable, and the peer is the
test's value, never a header or variable a client sets. The one test that does listen on every
address (`the_home_network_is_listened_to_with_the_code`) is `#[ignore]`d and run by Linux CI with
`--ignored`. `pm-display`'s
`described.rs` tests the descriptions and pins the names, and `lanes.rs` the Lanes panel's; the app's `machine.rs` tests the orders
and a panel's DTO; `pm-machine-core` tests the settings' listening, the code kept, and the card.
The Builder's `app.rs` and `tests/server.rs` drive its ▶ against `testing::serve`.
