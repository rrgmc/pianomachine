# The song library

> Part of the [architecture notes](../ARCHITECTURE.md). Product decisions live in
> [`docs/decisions/library.md`](../decisions/library.md); this file says how it is built.

One computer in the house keeps packages for every PianoMachine on the home network. Two halves:
**`pm-library`**, the program that serves them, and **`pm_machine_core::library`**, a device's side,
which copies them whole and has the song list read the copy beside the device's own packages. It
is KaraokeMachine's `km-library` in shape ([the copies](from-karaokemachine.md#the-song-library-pm-library-pm-machine-core)),
with packages copied whole rather than songs fetched one at a time.

## The program: `pm-library`

`crates/machine/pm-library`, a library crate with a thin `main.rs` (and, with the `desktop` feature,
`src/bin/pm-library-console.rs`):

| Module | Holds |
|---|---|
| `settings.rs` | `Dirs`, the data folder (`--data-dir`, else the system's data folder's `PianoMachine Library`, `pianomachine-library` on Linux): `settings.json`, `packages/`, `uploads/`, `pm-library.log`, `webview/` (the window's WebView2 profile). `Settings`: the id, the name, the six-digit code or the password the owner chose in its place (`chosen`, `choose_password`, `new_code`), the read password's hash and its epoch, and whether the macOS first start has asked about starting at sign-in. A file that does not read is kept beside as `settings.json.bad` and a new one made; saved through a temporary file |
| `host.rs` | `LibraryHost`, the `pm_api::Controller` the app's routes call: the packages listed, added (`add_file`) and taken away (`remove_package`), and everything with a screen or a sound refused `unavailable`. The manifest devices copy from, cached and made again only when the folder's names, sizes or times change. The mDNS advert, announced again when the name or the read password changes |
| `lib.rs` | `Library`: opening the folder, and the routes added to `pm-api`'s router through `pm_api::routes::Extra` |
| `page.rs`, `static/`, `i18n/` | The library's own page, in the admin page's settings window (`pm_api::page::PAGE_CSS`, served as `/static/admin.css`, with `library.css` for its own cards and `sm-web-static`'s `ui.js` for the toasts), its words in a catalog with a test that every key said is in it |
| `run.rs` | The command line (`--data-dir`, `--port`, `--log`, `--autostart on\|off`, `--background`, `--reset-password`), logging to the console and the log file, the page's address and the code printed at start (a chosen password never is); `Shell`, which of the two executables runs, and whether it has the icon and the window |
| `autostart.rs`, `autostart/{windows,macos,other}.rs` | Starting at sign-in: `registration()` asks the system every time, `set()` writes or removes it; `Launch`, what a start at sign-in runs; the two routes' handlers |
| `desktop.rs`, `desktop/{macos,other}.rs` | The `desktop` feature, on Windows and macOS: the `tao` event loop, the window and its `wry` webview, the icon in the bar (`pm-tray`), and on macOS the login item's launch told apart and the first start's question |
| `build.rs`, `build/windows.rs` | `icon/pm-library.ico` and the version information in the Windows executable, which the window and the icon in the notification area read back |

**One server, the app's routes.** `pm_api::Server::start_with` serves `pm-api`'s router with the
library as the `Controller`, so `/api/v1/discover`, `/packages`, `/admin/packages/upload`,
`/admin/login` and the code's guard are the app's, unchanged; `DELETE /api/v1/admin/packages/{id}`
was added for it. `Extra` puts three more sets of routes beside them:

| Route, under `/library/v1` | Guard | Does |
|---|---|---|
| `GET /packages/manifest.json`, `GET /packages/files/{name}` | the read token, when a read password is set (`sm_web_guard::require_token`) | `sm-mirror`'s manifest of `packages/`, and each file, with ranges (`sm_mirror::serve_entry`) |
| `POST /login` | none, but refused from another site's page | `{"password"}` → `{"token"}`; 401 wrong, 429 too many tries, 422 when there is no read password |
| `GET /admin/summary`, `PUT /admin/read-password`, `PUT /admin/name` | the code | `SummaryDto` (the code it made only to a page on the same computer, a chosen password to none), the read password set or taken away (`{"password": null}`), the name |
| `GET /admin/autostart`, `PUT /admin/autostart` | the code | `AutostartDto`: whether its computer has a sign-in to start at, whether it does, whether macOS waits for approval, and else what to do instead; `{"on": bool}` sets it, `rejected` with the system's words when refused |

**The code, or a password of the owner's**
([the decision](../decisions/library.md#the-librarys-code-may-be-a-password-of-its-owners)): the
app's `GET` and `POST /api/v1/admin/password` ([`api.md`](api.md)), with `LibraryHost::set_password`
keeping it in the settings as `code`, marked `chosen`. `Library::serve` tells the server whether it
was chosen (`Server::set_code`). `--reset-password` writes a new code and exits, and refuses a folder
with no `settings.json`, so a wrong `--data-dir` is said rather than a new library made there. It
does not reach a library that is running, which holds its settings in memory: that one asks for the
old password, and may write it back with its next change, until it starts again.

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

## On a desktop: the icon, the window, and starting at sign-in

**The `desktop` feature** (KaraokeMachine's `km-library` shell; [the copies](from-karaokemachine.md#the-song-library-pm-library-pm-machine-core))
is off in cargo and on in the Windows and macOS carriers, and the code is compiled only on those two
(`cfg(all(feature = "desktop", any(windows, target_os = "macos")))`), its dependencies named per
target as the Package Builder's are, so `--all-features` builds on Linux. With it:

- **Two executables.** `pm-library` is `#![windows_subsystem = "windows"]` on Windows, so a start at
  sign-in flashes no console; `pm-library-console` is the same `run::run` with `Shell::Console`, no
  icon and no window. On macOS the carriers wrap `pm-library` in `PM Library.app`
  (`tools/platform/macos/Info.library.plist`).
- **`desktop::run` takes the main thread.** The server already runs on its own (`pm_api::Server`);
  the window is built hidden, shown at `StartCause::Init` unless this is a start at sign-in
  (`--background`, or a login item's launch event on macOS), and the icon is made then too, as
  `tray-icon` asks. **The window is the page on the loopback**, `http://127.0.0.1:<port>/admin/`,
  where the code is never asked, so it needs no signing in (KaraokeMachine's mints an admin token).
  A link off the loopback opens in the browser.
- **Closing hides the window; `Quit` drops the `Server`**, which stops it gracefully, and ends the
  loop. With no icon (the bar refused one) closing quits, the window being the only sign of it.
- **`pm-tray`** (`crates/platform/pm-tray`) is `km-tray` with one menu: the address on the home
  network, *Show window*, *Open in browser*, *Quit*; and on macOS the application menu with ⌘Q.
  Its icon is the executable's own resource on Windows and `icon/pm-library-256.png`, decoded, on
  macOS. `tray-icon` is named for Windows and macOS only, so Linux compiles a stub.

**Starting at sign-in** is the program's: `--autostart on|off`, the page's switch and the Windows
setup's task all go through `autostart::set`, and nothing copies the registration into the settings.

| Platform | `set` writes | `registration` reads |
|---|---|---|
| Windows | `HKCU\…\Run`'s `PianoMachine Library`: the windowed `pm-library.exe` quoted, `--background`, and the `--data-dir` and `--port` of the run that registered | the value, and Task Manager's mark under `Explorer\StartupApproved\Run` (odd first byte: switched off); `on` clears the mark |
| macOS | `SMAppService.mainAppService` registered or unregistered (macOS 13 and later; on 11 and 12 the class is absent and the answer is *unavailable*) | its status; `RequiresApproval` is *on, waiting* and opens Login Items when switched on again |
| Linux | nothing: an error naming `systemctl enable`, exit status 1 | *unavailable*, with that sentence |

The Windows value is removed through the key opened to write: `windows_registry`'s `open` is read
only, so a removal through it fails with access denied (KaraokeMachine's `--autostart off` has that
fault). The Windows setup runs `pm-library.exe --autostart on` when its task is ticked and, at uninstall,
`--autostart off` when the value names its own copy; the macOS uninstaller runs `--autostart off` as
the user who ran `sudo`.

## On Linux: a package of its own, its service disabled

A Linux library is headless (`tools/dist/bin.sh` builds it without `desktop` there) and rides in
the tarball and the portable copy beside the other programs. On Debian it is **a package of its
own, `pianomachine-library`** (KaraokeMachine's `karaokemachine-library`; [the
copies](from-karaokemachine.md#the-song-library-pm-library-pm-machine-core)), built by
`tools/platform/linux/deb.sh --library` from the same staged `pm-library` and holding nothing of the
app's, so a computer with no screen takes no SDL libraries:

| Path | What |
|---|---|
| `/usr/bin/pm-library` | the program, stripped; Depends are what `dpkg-shlibdeps` reads (glibc, libgcc) and `passwd` |
| `/usr/lib/systemd/system/pm-library.service` | `crates/machine/pm-library/linux/pm-library.service`: `User=`/`Group=pm-library`, `StateDirectory=pm-library` (mode 0750), `ExecStart=/usr/bin/pm-library --data-dir /var/lib/pm-library` on the default port, `Restart=on-failure`, `ProtectSystem=full`, `ProtectHome=read-only`, `WantedBy=multi-user.target` |
| `DEBIAN/{postinst,prerm,postrm}` | `crates/machine/pm-library/debian/`: postinst makes the `pm-library` system user (`useradd`, no login shell, home `/var/lib/pm-library`) and `daemon-reload`s, restarting the unit only if it was already enabled (an upgrade); prerm stops and disables it on `remove`, while the unit file still exists; postrm `daemon-reload`s. **Nothing enables the unit**, and neither removal nor purge deletes the user or `/var/lib/pm-library`, which holds the home's packages |

`/usr/lib` rather than KaraokeMachine's `/lib`: Debian 13 has merged `/usr`. `pm-library --autostart`
on Linux names the same unit (`sudo systemctl enable --now pm-library`). `verify-deb.sh --library`
installs the package alone in a clean `debian:13-slim`, checks the account, that no `.wants` link
names the unit (the image has no systemd, and an enabled unit *is* that link), that `--autostart on`
fails naming the unit, that the library serves as `pm-library` from its data folder, and that
removing it keeps the user. Starting the unit through systemd is left to a real machine.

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
listens on mDNS. The autostart routes are tested for their guard and for reading the system, never
for changing it: a test must not register anything on the computer it runs on. `run.rs`,
`autostart.rs` and `pm-tray` test what can be told without a desktop: the command line, the `Run`
value's command line and its quoting, which start shows the window, and the icon's menu. A trial
run keeps
off port 7372, as `task library -- --port N --data-dir DIR` does ([BUILDING.md](../../BUILDING.md#the-song-library)).
