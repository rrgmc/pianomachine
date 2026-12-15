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
| `remote/stage.rs` | The Stage's boxes, and the Lanes and Parts panels (empty until the plan's milestone 3) |
| `remote/panels.rs` | Practice, View, Settings and Views, from their descriptions (empty until milestone 2) |
| `remote/songs.rs` | The song list (a card saying the other app shows it, until milestone 4) |
| `remote/connect.rs` | `ConnectForm`: the address and the code typed, as a list over the song list |

Each later milestone owns one file; `mod.rs` calls the functions each stub already has (`draw_stage`,
`press_panel`, `draw_songs`, …), so a milestone fills its file and touches little else.

## The client: nothing on the frame waits on the network

`Client::start` spawns two threads. **`pm-remote-commands`** takes `Request`s off a channel and
sends each with `reqwest`'s blocking client (3 s to connect, 3 s for the answer). While the live
channel is down it answers each at once with `Failure::Away`, so a press on an app switched off
says so at once instead of waiting for a timeout. **`pm-remote-events`** holds `GET /events` open
and reads its server-sent events line by line (`SseLines`), with a 45 s idle timeout (the API's
keep-alive comes every 15 s) and a backoff from 1 s to 30 s between attempts, starting over after
a connection that held, as KaraokeMachine's client does; *Try again* wakes it at once. Both send
what they hear (`Heard`: linked, lost, an event, a request's answer) back over a channel the frame
drains once (`Remote::poll`).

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

## In the app

`App::controlling` holds the `Remote`. While it is `Some`, the main loop hands it every key, text,
mouse and wheel event before its own screens see them (`App::remote_event`), draws it instead of
them (`App::draw_remote`), and pauses this app's song at every frame, whatever asks it to play
(`App::poll_remote`). Esc, or a device's BACK, closes the menu or the panel open, then leaves.

The song list's *Remote* (everywhere but on a television, which is the app controlled) opens
`ConnectForm`, a list like the favorites folders' with two lines typed into, filled in with the
app controlled last (`remote` in `settings.json`). `App::open_remote(RemoteTarget)` is the one way
in for the form and for a QR code's link; it remembers the target. `--remote ADDRESS
[--remote-code CODE]` starts the run controlling it without remembering, and with `--screenshot`
draws the remote's screen once the app has answered.

## What was found building it

- The app's transport commands answered before the audio thread had played or paused, so their
  reply could not carry a version that had the change. They now wait for it (`transport_settled`),
  and every order publishes the state before it replies; see [api.md](api.md#the-version-a-reply-carries).
- `SongFrame` draws the remote's title row and bar as is: it takes plain values, not the app's
  song, so nothing in `pm-display` changed for it but the song list's button and its picture,
  `Glyph::Remote`.
