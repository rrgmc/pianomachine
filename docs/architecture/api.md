# The API

> Part of the [architecture notes](../ARCHITECTURE.md). Product decisions live in
> [`docs/decisions/`](../decisions/); this file says how the thing is built.

`crates/machine/pm-api` is the app's HTTP control API: KaraokeMachine's `km-api`, cut to what
PianoMachine needs so far, with its module names and route paths so a piece moves between the two
with the least translation.

| Module | What | `km-api` |
|---|---|---|
| `routes` | every path, and the router | the same |
| `machine` | `Controller`, the seam the app implements; `ControlError` | the same |
| `dto` | the wire format: `StateDto`, `NowPlayingDto`, `ErrorDto` | the same |
| `handlers` | one function per route; the multipart field names | the same |
| `error` | `ApiError`, and the one JSON error shape | the same |
| `server` | `ApiState`, the guard, `Server` (bind and serve on a thread) | the same |
| `connect` | `DEFAULT_PORT` (7370), `API_PATH` and `loopback_url` | the same, with `discover`'s path |
| `testing` | `TestMachine`, an in-memory app (`testing` feature) | the same |

## Routes

| Route | Does |
|---|---|
| `POST /api/v1/debug/play-upload` | Multipart: `file` (the MIDI or KAR bytes) and `entry` (a package's `SongEntry` as JSON). Plays it; answers `StateDto` |

Anything else under the address is a JSON 404. Every failure is `{"error": code, "message":
sentence}` with a status: 400 for a request that does not read, 403 for the guard, 413 past 16 MB,
422 when the app refuses (its own sentence), 503 when it cannot now.

There is no `discover`: `km-api` has one so a remote can find a machine on the network, and the
Builder reaches this app at the loopback address on a port it is given. `Discovery`, and the
`Controller` methods that fed it (`name`, `song_count`), went with it.

## Off unless asked for

The app does not listen until the person turns it on, since the Package Builder is the only client.
`Settings.api.on` in `settings.json` remembers the Settings switch; `--api` and `--api-port N` turn
it on for a run and `--no-api` off, over the setting. `App::start_api` and `App::stop_api` start and
drop the `Server` while the app runs, and `App::toggle_api` writes what actually happened: a port
already in use leaves the setting off, with a notice. On a tablet there is no switch (`API_CHOICE`).

## The guard

The listener is bound to `127.0.0.1`, so nothing on the network reaches it. `server::guard`, a
middleware around every route, refuses (403) a `Host` that is not the loopback and any request with
an `Origin`; `reqwest` and `curl` send none, and a browser always sends one with a cross-origin
POST, so a page cannot make the app play a song.

## Serving

`Server::start(port, controller)` binds synchronously (a port in use is its error, not a log line
later), then runs a two-worker `tokio` runtime on a thread named `api`. Dropping the `Server` stops
it gracefully and joins the thread. The app holds it in `App::api` while the switch is on.

## The app's side

`pianomachine::machine::Machine` implements `Controller`. `play_upload` runs on a blocking thread
(`spawn_blocking`): it calls `pm_pkg::prepare`, the same preparation a package's song gets (fixes,
parts, transpose), so a file that does not read is refused in the reply, then sends an `Order::Play`
down an `mpsc` channel, with the MIDI and the entry beside the song so the app can prepare it again
by channel. The main loop's `App::take_orders`, once a frame, shows the song through
`App::show`, sends `Play`, and raises the window. The API never waits on the main loop.

## The Builder's side

`pm_package_builder::app::Client` (KaraokeMachine's `km-package-builder::app`) is `reqwest` with no
TLS and a five-second timeout: `play_upload` alone, taking the field names and the DTOs
from `pm-api` so both ends agree. Settings keeps the app's port (`app_port` in the folder's
database), and the client is built for `loopback_url(port)`. `AppError` says each failure as a catalog sentence; the app's own
refusal is shown in its words.

## Testing

`tests/surface.rs` drives the router with `TestMachine` (a play with its entry, missing or
unreadable parts, the app's refusal, the guard, a 404) and starts a real `Server` on port 0. The
app's `machine.rs` tests a play reaching the main loop's channel, a refused file, and a closed loop;
the Builder's `app.rs` tests its client against a `Server`, and its `tests/server.rs` drives the ▶
against one from Settings.
