# The song library

> Part of the [architecture notes](../ARCHITECTURE.md). Product decisions live in
> [`docs/decisions/library.md`](../decisions/library.md); this file says how it is built.

One computer in the house keeps packages for every PianoMachine on the home network. Two halves:
**`pm-library`**, the program that serves them, and **`pm_machine_core::library`**, a device's side,
which copies them whole and has the song list read the copy beside the device's own packages. It
is KaraokeMachine's `km-library` in shape ([the copies](from-karaokemachine.md#the-song-library-pm-library-pm-machine-core)),
with packages copied whole rather than songs fetched one at a time.

## The program: `pm-library`

`crates/machine/pm-library`, a library crate with a thin `main.rs`:

| Module | Holds |
|---|---|
| `settings.rs` | `Dirs`, the data folder (`--data-dir`, else the system's data folder's `PianoMachine Library`, `pianomachine-library` on Linux): `settings.json`, `packages/`, `uploads/`, `pm-library.log`. `Settings`: the id, the name, the six-digit code, the read password's hash and its epoch. A file that does not read is kept beside as `settings.json.bad` and a new one made; saved through a temporary file |
| `host.rs` | `LibraryHost`, the `pm_api::Controller` the app's routes call: the packages listed, added (`add_file`) and taken away (`remove_package`), and everything with a screen or a sound refused `unavailable`. The manifest devices copy from, cached and made again only when the folder's names, sizes or times change. The mDNS advert, announced again when the name or the read password changes |
| `lib.rs` | `Library`: opening the folder, and the routes added to `pm-api`'s router through `pm_api::routes::Extra` |
| `page.rs`, `static/`, `i18n/` | The library's own page, in the admin page's look (`sm-web-static`), its words in a catalog with a test that every key said is in it |
| `run.rs` | The command line (`--data-dir`, `--port`, `--log`), logging to the console and the log file, the page's address and the code printed at start |

**One server, the app's routes.** `pm_api::Server::start_with` serves `pm-api`'s router with the
library as the `Controller`, so `/api/v1/discover`, `/packages`, `/admin/packages/upload`,
`/admin/login` and the code's guard are the app's, unchanged; `DELETE /api/v1/admin/packages/{id}`
was added for it. `Extra` puts three more sets of routes beside them:

| Route, under `/library/v1` | Guard | Does |
|---|---|---|
| `GET /packages/manifest.json`, `GET /packages/files/{name}` | the read token, when a read password is set (`sm_web_guard::require_token`) | `sm-mirror`'s manifest of `packages/`, and each file, with ranges (`sm_mirror::serve_entry`) |
| `POST /login` | none, but refused from another site's page | `{"password"}` → `{"token"}`; 401 wrong, 429 too many tries, 422 when there is no read password |
| `GET /admin/summary`, `PUT /admin/read-password`, `PUT /admin/name` | the code | `SummaryDto` (the code itself only to a page on the same computer), the read password set or taken away (`{"password": null}`), the name |

**The read password** is `sm-web-guard`'s `PasswordGate`: a hash kept in the settings and a token
signed with it, so a token outlives a restart and dies when the password changes (the epoch moves
on). The device keeps the token, never the password.

**Packages placed** are written as `packages/.sm-mirror-<random>` and renamed to the package's
own file name, so a device copying at that moment never sees half of one (`sm-mirror` never lists a
name with that prefix); another version of the same id is then deleted.

**Found on the network** as `_pmlibrary._tcp` with `app: "pm-library"` in its TXT and in
`/api/v1/discover`, never as `_pianomachine._tcp`: `pm_api::discover::Service` names the two, and
`Advert::start_as`, `Finder::start_for` and the sweep take one. A remote never lists a library,
and a device choosing a library never lists an app. A `Sighting` carries the library's `auth`,
from its TXT records (`1`) or its `/discover` (`true`), so a list can mark one with a read password
before asking it.

**What sends packages to it**: the library's own page and a device's admin page, and the Package
Builder's *Send*, which takes the same `POST /api/v1/admin/packages/upload` with the code in
`x-pm-code` and finds libraries with `Finder::start_for(&LIBRARY_SERVICE, …)`
([`package-builder.md`](package-builder.md)).

## A device's side: `pm_machine_core::library`

| Piece | Does |
|---|---|
| `choose(root, address, id, password)` | Asks `/api/v1/discover` there (refused when it is not a library, or not the one `id` named), logs in when a password is given and keeps the token in `library/<id>/token`, and with none checks a kept token still opens it. Blocking `reqwest`, called on the API's thread, never the main loop's |
| `Link` | A thread (`pm-library`) that copies with `sm_mirror::Mirror` into `library/<id>/packages`, with the token as a bearer header, at once and every five minutes (`SYNC_EVERY`). Unreachable, it looks for the id over mDNS and follows the library to its new address. Says how it stands (`Following`) and what changed (`News`), never touching the song list itself |
| `find(look)` | The libraries heard over mDNS in `look`, for the admin page's Find libraries |
| `library_list::LibraryList` | The app's own screen's list: a `Finder` for `_pmlibrary._tcp` while it is open, polled once a frame; a press runs `choose` (no password) on a thread of its own and the list takes the answer at a later poll. A library whose `auth` is set, or that answers `PasswordNeeded`, is sent to the admin page; nothing is asked of it |
| `forget(root, id)` | Deletes `library/<id>/`: the copy and the token |

`library/` is in the app's data folder (`PM_DATA` moves it, as it moves everything else there).
The choice is kept in the settings (`settings.library`: id, name, address).

**The song list** (`SongList`) holds the `Link` and the copy's folder: `follow_library` at the
app's start (never for a screenshot), `use_library` and `leave_library` from the API, and
`collect_library` once a frame, which reads the list again when a package arrived or went and keeps
a moved address. `pm_pkg::Catalog::scan_beside` reads the device's own package folders first and
the copy after, leaving out a package whose id the device has, without a problem line, so the
device's own copy wins. `is_library_package` tells a package of the copy, for `PackageDto.library`.

**The app** (`pianomachine/src/machine.rs`) answers `/api/v1/song-library` ([the routes](api.md#routes)):
`choose_song_library` runs `choose` on the API's thread and only then hands the choice to the main
loop; `find_song_libraries` listens for three seconds there too. Refusals are said in the app's
words (`Refusal::said`), and those a password answers come back as 403 `password_needed`, which
the admin page takes as its cue to show the password box. The Settings panel's General section
shows the library chosen, by name, under the API's rows; its Change (`SideHit::SongLibrary`, one
the API's clients are never offered) opens `LibraryList` over either screen
(`pianomachine/src/library_list.rs`), whose answers go to the same `use_library` and
`leave_library`.

## Testing

`pm-library/tests/library.rs` runs the program over a real socket, seen from the home network
(`serve_seen_from`): discovery, the code, sending, replacing and taking away packages, the copy
with `sm-mirror`, the read password closing it and a token opening it, a cross-site login refused.
`pm-machine-core/tests/library.rs` has a device choose a running `pm-library` and copy it:
`NotTheOne`, the device's own package winning, the password asked for and the token kept, an
address that is not one and a port nothing answers on. `library_list`'s own tests give the
screen's list a running `pm-library` as if found: chosen with one press, one with a read password
sent to the admin page whether its advert said so or not, and one that does not answer. None
listens on mDNS. A trial run keeps
off port 7372, as `task library -- --port N --data-dir DIR` does ([BUILDING.md](../../BUILDING.md#the-song-library)).
