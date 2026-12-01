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
2. **Play on the PianoMachine app** (*done* 2026-12-01: `pm-api`, the app's loopback API in
   `km-api`'s shape, on 7370; the Builder's `app::Client`, Settings' "Where songs play" and the
   header's tag; see [`architecture/api.md`](../architecture/api.md) and
   [the decision](../decisions/curation.md#the-builder-plays-a-song-on-the-pianomachine-app-when-settings-says-so)):
   a song from the Builder opens and plays in a running PianoMachine, with its parts, fixes and
   transpose, so a curator tries it where it will be played.
3. **Per-song editing**: the song page edits parts, fixes and transpose as `pm-spec-editor` does,
   stored in the database; a package uses them in place of the suggestion.
   Proposed, and to be settled as decisions before it is built:
   - **edits sit beside the suggestion**: the scan's parts and fixes in `det_` columns, the
     curator's in the bare ones, empty meaning "use the suggestion", so a rescan never touches an
     edit and *back to the suggestion* clears it;
   - **edits belong to the song** (its hash), not to a package; a per-package override only if a
     need shows;
   - **every edit is written at once**, KaraokeMachine's way, the database being the document, with
     *back to the suggestion* in place of the Spec Editor's Save;
   - **server-rendered forms** (htmx and askama): the Spec Editor's part operations (`edit.rs`) move
     to a library both can call, and the problems and the suitability are worked out and stored
     after every edit;
   - **lists mark edited songs**, with a filter for them;
   - **copying parts from another version** of a song, checked against its file, first cut or later;
   - **whether the Spec Editor is retired** once the Builder does all it does.
4. **Remaining KM features as they prove useful**: saved filters, backup and restore, similar-song
   search, title tools.
