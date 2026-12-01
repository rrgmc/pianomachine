# Plan: the PM Package Builder, ported from KaraokeMachine's

**What**: `pm-package-builder`, PianoMachine's curation tool, built the way KaraokeMachine's
`km-package-builder` is: a local web server over a **root folder** of MIDI and KAR files, with its
own SQLite database in that folder (`pm-package-builder.pmbuild`), a scan that reads every file
and scores its suitability, and pages to browse, file into favorites and build packages. The first,
spec-based builder is kept as `pm-spec-editor` for the per-song part editing, which comes after.

**Layout, mirrored from KaraokeMachine so code can later be shared**:

| PianoMachine | KaraokeMachine |
|---|---|
| `crates/song/pm-curation`: the database, the scan, the package writer | `crates/song/km-curation` |
| `tools/cmd/pm-package-builder`: the server, handlers, views, templates, window | `tools/cmd/km-package-builder` |
| `src/{lib,main,server,handlers,views,browse,desktop}.rs`, `templates/`, `static/` | the same |
| htmx and askama, the dark `style.css`, `ui.js` | the same |

Modules keep KM's names (`db`, `scan`, `build`, `recent`, `settings`, `workspace`, `dupes`) and the
routes keep KM's paths, so a piece moves between the two with the least translation.

## Milestones

1. **The core** (*done* 2026-12-01, with the pages translated into Brazilian Portuguese through
   `pm-locale`, a copy of `km-locale`; what it found is in
   [`architecture/package-builder.md`](../architecture/package-builder.md)): `pm-curation` with the `.pmbuild` schema (files, songs, favorites,
   tags, packages, package songs and sources, folders, duplicate groups, settings, the title and
   lyric indexes); the scan (changed files only, or re-analyse all), each song scored with its
   suggested parts; the tool with Open (recent folders, a folder browser, a typed path), Songs
   (KM's filter bar, A–Z strip, pager, row actions, bulk tabs), Scan, Favorites, Packages
   (sourced from favorites, built with suggested parts), Folders, Duplicates, Lyrics, Settings,
   and test play in-process.
2. **Play on the PianoMachine app**, as KaraokeMachine's builder plays a song on the karaoke
   machine (its row ▶ and `app::Client` over `km-api`): a song from the Builder opens and plays in
   a running PianoMachine, with its parts, so a curator tries it where it will be played. The app
   has no remote API yet, so this needs one: a loopback HTTP endpoint in `pianomachine`, mirroring
   `km-api`'s play route, taking the song's bytes and its package entry (parts, fixes, transpose);
   the address in the Builder's Settings and a machine tag in its header, as KM's; and the row's
   ▶ choosing between test play in the Builder (kept, for no app running) and the app.
3. **Per-song editing**: the song page edits parts, fixes and transpose as `pm-spec-editor` does,
   stored in the database; a package uses them in place of the suggestion.
4. **Remaining KM features as they prove useful**: saved filters, backup and restore, similar-song
   search, title tools.
