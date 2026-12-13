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
| `testing` | `TestMachine`, an in-memory app, and `serve` (`testing` feature) | the same |
| `page` | the admin page at `/admin/` and its files (below) | `km-admin-pages` |
| `words` | the page's own words, a catalog in `i18n/` | `km-admin-pages`' `words` |

## Routes

Every path is under `/api/v1`. A request from the network gives the code (below).

| Route | Does |
|---|---|
| `GET /state` | `StateDto`: the app's name, version and language (`app.locale`), the song open (with its `views`, the `view` put back, `view_changed`, and the favorites `folders` it is in), the transport, the setup (lanes and parts), the `library` (counts of songs and packages, the folders, Recent's keys), the panels described, and the `version` they are at |
| `GET /events` | Server-sent events of what changes (below) |
| `GET /songs` | `SongPageDto` `{total, offset, songs: [SongRowDto]}`: the song list as the app's search and filters show it. Query: `q` (the search), `filter` (`all`, `recent`, `favorites` with `folder`, `package` with `package`, `files`), `language` (a tag), `offset`, `limit` (100, at most 500). A row is `{key, title, artist, duration_ms, parts, package, language, folders, problem, play, sing}`; 400 for a filter it does not know or one missing its number |
| `GET /songs/languages` | `[LanguageDto]` `{tag, name, songs}`: the languages the song list's language filter offers |
| `POST /songs/open` | `{"key": "sha256:…"}`: opens that song of the list on the app's screen, as a click on its row; `NowPlayingDto`; 404 `unknown` for a key not in the list |
| `GET /packages` | `[PackageDto]`: each package the song list reads, with its song count |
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
| `GET /panels` | `[PanelDto]`: the panels described (Practice, View and Settings so far) |
| `GET /panels/{panel}` | One panel described |
| `POST /panels/{panel}/controls/{control}` | Sets a control (below); answers the panel as it is then |
| `POST /transport/play`, `/pause`, `/restart` | As the bottom bar's buttons; 204 |
| `POST /transport/seek` | `{"position_ms": n}`; 204 |
| `POST /admin/packages/upload` | Multipart, any number of `file` parts: `.pmpkg` packages, `.mid`/`.midi`/`.kar` songs. A package is added to the song list, a song opened, each as a file opened in the app is. `ReportDto`, a line a file in the app's words; 415 `not_taken` for anything else |
| `POST /admin/login` | `{"code": "482913"}`: sets the `pm_code` cookie (HttpOnly, SameSite=Strict, a year) for a page; open without the code; 204 |
| `POST /debug/play-upload` | The Package Builder's ▶. Multipart `file` (MIDI or KAR) and `entry` (a package's `SongEntry` as JSON). Plays it as the package would; `PlayedDto` |

Anything else is a JSON 404. Every failure is `{"error": code, "message": sentence}`, the codes in
`ApiError::CODES`: `bad_request` 400, `code_needed` and `wrong_code` 401, `forbidden` 403,
`not_found` and `unknown` (a panel or control) 404, `no_song` 409, `too_large` 413, `not_taken`
415, `rejected` 422 (the app's own sentence, in its language), `too_many_tries` 429, `unavailable`
503, `internal` 500. Files are limited: 16 MB a song, 256 MB a package, 4 MB a text file.

There is no `discover`: `km-api` has one so a remote finds a machine, and here the address is on
the app's card.

## The live channel

`GET /events` is `text/event-stream`. Each event's `event:` is its kind, `id:` its version, and
`data:` one JSON object carrying `version` and what changed:

| Kind | `data` | Sent when |
|---|---|---|
| `state` | the whole `StateDto` | first, on connecting; and again after a client fell behind |
| `song` | `{"version", "song"}` (`null` with none open) | a song is opened or closed, its views change |
| `transport` | `{"version", "transport"}` | play or pause, the speed, the loop, the length change; the position jumps more than 400 ms from where it was heading; once a second while playing |
| `setup` | `{"version", "setup"}`, a views-v3 view | a lane or a part changes |
| `panel` | `{"version", "panel"}`, one `PanelDto` | a control of that panel changes: a setting, a practice aid |
| `library` | `{"version", "library"}` | a package or a song is added, a folder made, renamed or deleted, a star given or taken, Recent changes |
| `app` | `{"version", "app"}` | the app's language changes (a page reloads in it) |

**Versions count every change**, one each, so a client that sees a gap knows it missed one and
asks `GET /state` again (or reconnects, which starts with `state`). A client that falls more than
256 events behind gets `state` again in place of what it missed. The position is not sent every
frame: a client moves its clock on from the last `transport` while `playing`.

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

**The names are the contract.** A panel is `lanes`, `parts`, `practice`, `view` or `settings`
(`PanelId::key`); a section `lyrics`, `notes`, `chords`, `keyboard`, `lanes`, `sound`, `midi-out`,
`midi-in`, `language`, `general` or `updates` (`PanelSection::name`, the names the settings keep folded sections by); a control is
`SideHit::control_id` (`speed`, `transpose`, `metronome`, `count-in`, `click-volume`, `loop`,
`colors`, `lyrics`, `note-names`, `hit-line`, `staff-line`, …) and an option or button
`SideHit::option_id` (`up`, `down`, `pitch`, `part`, `octave`, `start`, `end`, `clear`, an
enum's own `name()`). They are written out once, in `pm-display`'s `described.rs`, and a test pins
them; renaming one breaks clients, so it is a change of the contract.

**A command presses what a click would.** `POST /panels/{panel}/controls/{control}` reaches the
main loop as an order (below); `App::set_control` describes the panel as it is, finds the row,
and presses its hit through `App::side_click`, the panel's own click handler. A stepper set to a
number is pressed until it is there or moves no further. Only a control the panel shows now can be
set, so the API can do nothing the panel could not. The numbers behind Practice's steppers
(`number`) come from `pm_machine_core::practice`'s bounds, filled in by the app (`App::number`),
and so do the notes' two timings, song or none: Settings' `note-timing` (−300 to 300 ms) and
View's `notes-earlier` (0 to 300 ms, the picture's delay), both in steps of 10, so
`{"value": 120}` to `POST /panels/view/controls/notes-earlier` draws the notes 120 ms early.

Practice, View and Settings are described and set now; Lanes and Parts follow with the Stage on
the page. A row that opens a list on the app's screen (Settings' Language, the bank) opens it there.

## The admin page

`page` serves the page at `/admin/` (`/` and `/admin` redirect there): `static/admin.html` with
the app's language, its title and its words (`words::messages`, the `i18n/` catalog as JSON, `<`
escaped) filled in, beside `admin.css` and `admin.js` from `static/` and `songmachine-lib`'s
`sm-web-static` (`style.css`, `ui.js` and its toasts). The page and its files are open from the
network, as the login is; every route it calls asks for the code.

`admin.js` is a client of the routes above and nothing else: `GET /state` and `GET /events` keep it
live (a gap in the versions fetches the state again; an `app` event of another language reloads
it), the panels are drawn from `PanelDto` with one function per `kind`, and each control posts to
`/panels/{panel}/controls/{control}`. The song list pages `GET /songs` a hundred at a time; the
star's popover lists the folders with a box each, `POST /favorites/folders/{folder}/songs`; files
dropped or picked go one at a time to `/admin/packages/upload`. A 401 `code_needed` shows the code
form, `POST /admin/login`, and the cookie keeps it for a year in that browser. A refusal is said
with the page's word for its `error` code, or the app's own sentence for `rejected`.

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
  page; 401 `code_needed` without it and `wrong_code` with another. Only `/admin/login`, the page and its files are open.
  Wrong codes are counted (`auth::Tries`): five from one address, or twenty in all, in a minute,
  and every code is refused (429) until it passes, so six digits cannot be tried through. The
  comparison takes the same time whatever it matches.

The code is six digits, never starting with 0 (`auth::new_code`, from `getrandom`), made at the
first start and kept in `settings.json` (`api.code`, `ApiSettings::code_or`); a run that keeps no
settings makes one for the run. The peer's address comes from `ConnectInfo`.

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
card: `pm_machine_core::api_card::card(address, code)`, a `ChoiceList` with the address's QR code
(`sm-qr`), the address and the code spaced `482 913`, shown over either screen as the language list
is, closed by Esc, Enter or a click outside. The address is `connect::page_url`, the best of the
machine's addresses (`connect::rank`: a home Wi-Fi or Ethernet address before a virtual adapter's
or a tunnel's).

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
filled and never all deleted, views saved, put back, renamed and deleted, the page and its files
open from the network in the app's language), a described
control set by a command and described again, the live channel's first `state` and the versions
after it, the code (accepted in a header and a cookie, refused without it or wrong, counted, never
asked from this device), another site's page and a rebound name refused; and real servers on port
0 for each `Reach`, with a client following the channel while the server stops. `pm-display`'s
`described.rs` tests the descriptions and pins the names; the app's `machine.rs` tests the orders
and a panel's DTO; `pm-machine-core` tests the settings' listening, the code kept, and the card.
The Builder's `app.rs` and `tests/server.rs` drive its ▶ against `testing::serve`.
