# Plan: the song library

**What**: `pm-library`, one computer holding the home's packages, and the app taking songs from it
beside its own. Why, and what is settled, is [the decisions](../decisions/library.md); this file is
how it is built, and is deleted when it is. It is KaraokeMachine's `km-library` plan's milestone 8,
"PianoMachine's library on the same `sm-` crates".

## What goes where

| Piece | Home |
|---|---|
| The program: settings, code, read password, routes, page, advert | `crates/machine/pm-library`, KaraokeMachine's `km-library` layout |
| The routes both ends speak, their paths and bodies | `pm_api::library`, as `km_api::library` |
| The copy of a library on a device: choosing, syncing, the token | `pm_machine_core::library` |
| Serving and copying a folder of packages | `sm-mirror` (songmachine-lib) |
| The read password and its token | `sm-web-guard`'s `password` feature |
| Advertising `_pmlibrary._tcp` | `pm_api::discover::Advert`, its service a parameter |

## Milestones

### 0. The decisions

- [x] [`library.md`](../decisions/library.md), indexed; port 7372 claimed.
- [x] songmachine-lib pinned at 0.9.1, for `sm-mirror` and the password gate.

### 1. The server

- [x] `pm-library`: `--data-dir`, `--port` (the name is set on its page); its settings and code in its data folder;
      the code printed at every start.
- [x] `GET /api/v1/discover` (`app: "pm-library"`, `auth`), `GET /api/v1/packages`,
      `POST /api/v1/admin/packages/upload`, `DELETE /api/v1/admin/packages/{id}`, behind the code
      with the app's rules (`Host`, `Origin`, the counted tries).
- [x] `/library/v1/packages/manifest.json` and `…/files/{name}` (`sm-mirror`), behind the read
      password when one is set; `POST /library/v1/login`; `PUT /library/v1/admin/read-password`;
      `GET /library/v1/admin/summary`.
- [x] The `_pmlibrary._tcp` advert.
- [x] Tests over the router: open and closed reading, the code, upload and removal, a token.

### 2. A device on a library

- [x] `settings.library`: the id, the name and the address last found.
- [x] `pm_machine_core::library`: choosing (`/discover`, the id, the password spent for a token),
      a sync thread (at the start, when chosen, every five minutes), leaving (the copy deleted).
- [x] The catalog reads the copy after the device's own folders, a package already found skipped
      without a problem line.
- [x] `GET`, `PUT` and `DELETE /api/v1/song-library`, and `GET /api/v1/song-library/found`.
- [x] Tests: a device against a `pm-library` router on a free port.

### 3. The pages

- [x] The admin page's *Song library* card on Songs.
- [x] The library's own page, in the admin page's look: Library and Songs tabs (the decision changed).
- [x] The app's Settings row saying which library is in use.

### 4. The documents

- [x] The guide, `BUILDING.md`, `docs/architecture/library.md`, `api.md`, `from-karaokemachine.md`.

### 5. The app's own list (later)

- [x] Choosing a library on the app's own screen, from the remote's finder over `_pmlibrary._tcp`:
      Settings' *Song library* list; a library with a read password is the admin page's.
- [x] The Package Builder sending packages to a library, never to an app
      ([the decision](../decisions/curation.md#the-builder-sends-packages-to-a-song-library-never-to-an-app)):
      Settings chooses one (found over `_pmlibrary._tcp` or typed, `/discover` and the code asked
      first, kept with its id in the folder's database); *Send* beside *Build* builds and uploads.

### 6. The desktop and Linux (later)

- [ ] The icon in the bar and the window, behind a `desktop` feature (`sm-webshell`, as the
      Package Builder's).
- [ ] `--autostart on|off`: Windows' `Run` key, macOS's `SMAppService`; the Windows setup's task.
- [ ] `pianomachine-library` `.deb`, its systemd unit disabled; the tarball and portable copies;
      `release.yml`.
