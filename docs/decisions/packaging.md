# Packages

> Product decisions, each with the reasoning that produced it: what the product must do, and why
> it is that way. Part of [`docs/decisions/`](README.md); how the thing is built is in
> [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md).

## PianoMachine has its own package format

**Songs come in `.pmpkg` packages: KaraokeMachine's container with its own extension and its own
manifest schema** (2026-11-30). The container is copied, not shared, so the two products can change
apart. Like `.kmpkg` it is not a zip, so a file manager does not open a package as a folder and
invite renaming a song or deleting the manifest.

Each song carries its title, artist, language, suitability with its breakdown, and its parts with
their selectors. The schema version is recorded in every package, starting at 1. The app reads
every schema it supports and refuses a newer one ("needs a newer PianoMachine (schema N)"); new
optional fields do not raise it.

## A package holds many songs

**One package is a collection, such as a songbook; a single song is a package of one**
(2026-11-30), as in KaraokeMachine.

## A song's MIDI file ships unchanged

**The MIDI file in a package is the source file, byte for byte; corrections (a program, a volume, a
transposition) are metadata applied at play time**, as KaraokeMachine's fixes (2026-11-30). A song
can always be traced to its source by its content hash.

Schema 1 has `fixes` and `default_transpose`. **Fixes are applied when a song is loaded**
(milestone 4, 2026-11-30): KaraokeMachine's four kinds, in its JSON, with a kind this build does not
know kept in the manifest and skipped. **`default_transpose` moves every melodic note when the
song loads**, after its parts are worked out, so selectors keep naming the file's own keys.

## The catalog is held in memory

**At startup the app reads every package's manifest into memory and searches there; there is no
database** (2026-11-30). Curated collections are hundreds of songs, not KaraokeMachine's hundreds of
thousands. Packages are read in place, and a song's MIDI file is read from its package when it is
played. SQLite can come later if catalogs grow.

## Where packages are found

**Packages are read from the `packages` folder of the app's data folder, from folders given with
`--packages`, and from the `PM_PACKAGES` path list** (2026-11-30). The data folder is
`%APPDATA%\PianoMachine` on Windows, `~/Library/Application Support/PianoMachine` on macOS and
`~/.local/share/pianomachine` on Linux; its `packages` folder is created on first start. The default
works out of the box; the overrides make test packages easy to point at.

## pm-pack is the command line over specs

**A `pm-pack` command builds packages from a JSON spec: each song's MIDI file, its metadata and its
parts** (2026-11-30). `pm-pack spec` writes one with the Builder's suggested parts, a person edits
the parts, and `pm-pack build` builds it, scoring each song's suitability. Real packages can be made
from the corpus before the Package Builder existed, and the Builder reuses the same writer.
**`pm-pack` stays once the Builder exists** (2026-11-30), as the command line for scripts and
batch builds over the same specs.

**The spec lives in `pm-pkg`, with `pm-pack` a thin command line over it** (2026-11-30), so the
Builder app reads, writes, scores and builds the same specs. A curator's rating is given in the
spec as the song's `suitability.rating` and kept when the song is scored; `pm-pack score` prints
each song's score with its breakdown and warnings before a build.
