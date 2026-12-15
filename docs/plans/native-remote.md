# Plan: the app as its own remote

**What**: the app on a phone, a tablet or a computer controls another PianoMachine on the home
network, with the app's own song screen and song list and no notes. Why, and what is settled, is
[the decision](../decisions/interface.md#the-app-is-its-own-remote-the-same-screen-with-no-notes);
this file is how it will be built, and is deleted when it is.

## How it works

**The remote is the app's screens fed from the API instead of from the app's own state.**
`pm-display` already lays every screen out from plain views (`FrameView`, `BarView`,
`PanelState`, the Lanes panel's lanes and parts) and answers a click as a typed hit (`FrameHit`,
`SideHit`, `LanesHit`). The remote fills the views from `StateDto`, `StageDto` and `PanelDto`, and
turns each hit into the route that does what the hit does on the app.

- **The client** (`pm-machine-core/src/client.rs`, after `km-remote-core`'s `client.rs`): `Api`,
  plain requests to the routes with the code, and a thread that holds `GET /events` open, reads
  the server-sent events, and reconnects with a backoff. An app away (switched off, asleep, off
  the network) is the normal case: a command sent then fails at once with words to show, it never
  hangs. Plain HTTP, no TLS, `reqwest` as the Package Builder uses it. Nothing on the frame thread
  waits on the network: requests go out on the client's thread, answers come back on a channel
  read once a frame.
- **The copy** (`remote.rs`): the last `StateDto` and its `version`, kept current by the events
  (a gap in the versions fetches the state again, as the admin page does). A press changes the
  copy at once and sends its route; the app's event that follows replaces the copy. Where they
  differ, the app's wins.
- **The time**: carried forward on the remote from the position, playing or not, and the speed,
  as the app's `Clock` does, and set again from each transport event, so the seek bar moves
  smoothly between events.
- **The panels: drawn from the description.** `SidePanelLayout::describe` runs each panel's row
  functions with a recorder; the remote needs the way back: a panel laid out and drawn from a
  `PanelDescription` with the same row widgets (`Rows::row`, the section headings, the folding),
  its hits the control's and the option's names (`SideHit::control_id`, `option_id`) rather than a
  `SideHit`. It lives in `pm-display`, beside `described.rs`, so a row the app adds reaches the
  remote with nothing else to change, and a test draws each panel both ways and compares the
  rectangles. `PanelDto` is read back into a `PanelDescription` in `pm-api`'s `dto`, beside the
  way out.
- **The Stage**: `Layout::parse` reads `StageDto.layout`, so the remote stands the lanes in the
  app's own `Layout`, draws each box with its header as the Stage draws it, and leaves the inside
  empty in the lane's colors. A drag uses `Layout::drop_at` and posts `/stage/lanes/{lane}/move`;
  a divider sends its percent as it moves, one request at a time, the last winning, as the page
  does.
- **The Lanes and Parts panels**: their views filled from `StageDto` (lanes, parts, colors, the
  lights from `sounding`); each `LanesHit` mapped to its `/lanes/…` or `/parts/…` route. Where a
  view needs something `StageDto` lacks, the route gains it, documented in the API notes, rather
  than the remote guessing.
- **The song list**: `SongList` paged from `GET /songs` instead of the catalog, its filters and
  favorites from the routes; a tap is `POST /songs/open`.
- **Connecting**: the address card gains a second QR code, a link of `share.rs`'s scheme
  (`pianomachine://r/…`, the address, the port and the code, with its check digits), which a
  phone's camera opens in the app as it opens a views or favorites link, and a computer's
  `scan.rs` reads. Typing the address and the code stays for a device without a camera. The app
  controlled is kept in `settings.json`.
- **The app in remote mode** opens no song of its own and plays nothing: no audio device, no
  MIDI, no song file read. Leaving the remote puts the app back as it was.

## Milestones

1. **Connected, and the bottom bar**: `client.rs` with the events thread and reconnecting,
   connecting by typing the address and the code, the copy of the state, the title row and the
   bottom bar (play, pause, restart, seek, loop, speed) over an empty Stage. Tested against
   `pm-api`'s `TestMachine`.
2. **The panels from their description**: Practice, View, Settings and Views, drawn by the new
   `pm-display` path; the test that draws each both ways.
3. **The Stage, Lanes and Parts**: the boxes from `Layout`, Arrange's drags and dividers, the
   Lanes and Parts panels with their switches, colors and lights, *All parts | Stage* and the parts
   band's button.
4. **The song list**: paged from the API, search, filters, favorites and their folders, opening a
   song, *‹ Songs* and *Back to the song*.
5. **The QR code**: the address card's second code, the link opened in the app (iOS, Android)
   and read by `scan.rs` (a computer), the app controlled remembered and found again.
6. **On the devices**: a phone controlling the Google TV Streamer, a tablet controlling a
   computer; the guide's chapter; the architecture notes; this plan deleted.

## Open questions

- **A WebSocket for the remote** (2026-12-14, the person's: after the television trial): if a
  divider's or the seek bar's drag steps rather than glides on the Streamer, `GET
  /api/v1/socket` carries the same routes as messages (`{id, method, path, body}`, dispatched to
  the same handlers) and pushes the events on the same connection, one ordered channel. The routes
  stay the contract. Until then a command's reply carries the version it produced (milestone 1),
  which is what the remote reconciles a press with.

- **How far a press is shown before the app answers**: every control, or only switches and
  steppers, with a choice or a lane's move waiting for the app's answer.
- **Discovery**: whether finding an app on the network without the QR code (KaraokeMachine's
  mDNS) is worth it once the QR code connects.
- **The parts band**: its dashes are the song's notes, which the remote does not have; left out
  unless sending the song's notes once turns out cheap.
