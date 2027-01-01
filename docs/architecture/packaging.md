# Packaging: `.pmpkg`, the catalog and `pm-pack`

> Part of the [architecture notes](../ARCHITECTURE.md). Product decisions live in
> [`docs/decisions/`](../decisions/); this file says how the thing is built.

## The container

`pm-pkg`'s `container` module is KaraokeMachine's `.kmpkg` container, copied and renamed, without
its linked entries (files kept outside the package).

```text
0                header: "PMPKG\x1a\0\0", container version (u16), flags (u32), 2 zero bytes
16               the entries, back to back
                 the directory: a count, then per entry name, method, offset, stored length,
                 real length, CRC-32
                 footer (24 bytes): directory offset, directory length, "PMPKGEND"
```

- Little-endian integers; offsets and lengths are `u64`.
- **The directory is the only table**: an entry has no header of its own, so there is no second
  copy of a length to disagree with.
- **Opening is two seeks**: the footer is a fixed size at a fixed end, and a file that lost its tail
  fails on the closing magic.
- Methods are stored (0) and deflate (1, at a fixed level 6, so builds are reproducible).
- Every entry is checked to lie between the header and the directory when the package is opened,
  so a half-copied package fails then, not mid-song. Reading an entry checks its length and CRC, and
  caps what it inflates (the directory's lengths are only claims): a manifest at 16 MB, a song at
  32 MB.

The container version (1) says how to find the entries; the manifest's `format` says what the songs
are. They change apart.

## The manifest

`manifest.json`, deflated, written last. `Manifest { format, package, songs }`:

- `PackageMeta { id, name, version, publisher?, created? }`;
- `SongEntry { number, title, artist?, language?, lyrics_encoding?, file, duration_ms,
  content_hash?, default_transpose, fixes, tags, suitability?, lyrics_suitability?, parts }`;
- `PartRecord { name, program?, selectors }`; `SelectorRecord { channel, track?, keys: [lo, hi]?,
  time_ms: [from, to)? }`.

Optional fields are left out when empty, so new ones do not raise `format`. `fixes` is a list of
`pm_song::Fix`, written as KaraokeMachine writes them (`{"fix":"mute_channel","channel":3}`, by
`pm_pkg::fixes`): a kind this build does not know is kept whole as `Fix::Unknown`, and a known kind
with a channel past 15 or a program past 127 makes the manifest unreadable. `suitability` is kept as
raw JSON, so a field from a newer rubric survives a rewrite; a spec build fills it with
`pm_suitability::Suitability` (see [`suitability.md`](suitability.md)); `lyrics_suitability` is
kept the same way and filled with `pm_suitability::LyricsSuitability`. `Manifest::problems` lists
everything wrong in words a curator can act on: an unsupported schema, duplicate or zero song
numbers, songs without parts, parts without selectors, channels, keys or times out of range, and a
`lyrics_encoding` that is not a WHATWG label (`pm_song::is_known_encoding`; `cp-1252` is not one).
`FORMAT_VERSIONS_READ` lists the schemas this build reads.

A record converts to a `pm_song::Part`; `time_ms` becomes microseconds.

## Reading and writing

- `Package::open(path)` reads the manifest only and refuses the package if it has problems.
- `Package::open_folder(path)` reads a folder of loose MIDI and KAR files as a package, with a
  manifest made up on the spot: `path` is the folder, `folder` is true, each song's `file` is its
  path under it and its title the file name without the extension, and no song has curated parts,
  so `Package::grouping` gives `ByChannel`. **Only the names are read**, never the files, so a
  folder of thousands opens at once; the folders under it are read too, `FOLDER_DEPTH_MOST` deep
  and `FOLDER_SONGS_MOST` files in all. `Package::read` then reads from the file system rather
  than a container.
- `Package::load(number)` reads that song's MIDI and hands it to `prepare(midi, entry)`, which
  parses it (its lyrics in `lyrics_encoding` when the entry declares one, else detected with its
  `language` as the hint, through `Song::from_bytes_with_lyrics` and `LyricsHints`), applies its fixes, works out its parts on the file's
  keys, then transposes it by
  `default_transpose`. The Builder test-plays through `prepare` too, so it plays what a package
  will. **A selector naming a channel or
  track on which the file plays no note is dropped, with a warning in the log** (`missing_sources`
  says which). **Overlapping parts are refused here**, with the notes named (`overlaps`).
- `Package::read(number)` gives the song's MIDI and entry unprepared, and `prepare_as(midi, entry,
  grouping)` prepares them either way: `Grouping::Curated` is `prepare`; `Grouping::ByChannel`
  skips the entry's parts for `Parts::automatic` (a loose file's), worked out after the fixes and
  before the transpose, so the app can switch a song between them.
- `PackageBuilder::new(meta)`, `.add(entry, midi)`, `.write(path)`. `add` parses the MIDI, applies
  the fixes, refuses selectors naming a channel or track without notes (`missing_sources`),
  overlapping parts and parts that select nothing (`empty_parts`), and fills in `file`
  (`midi/<number>.mid`), `duration_ms` and `content_hash` (`sha256:` and hex). `write` checks the
  manifest and writes every song, then the manifest.

## The catalog

`Catalog::scan(dirs)` opens every `.pmpkg` directly inside each folder, in name order, and keeps
their manifests. `Catalog::scan_with(dirs, folder)` also reads one folder of loose files
(`Package::open_folder`) as **the last package**, so the packages before it keep their indices;
`Catalog::folder` says which it is and `Catalog::curated_packages` counts the rest. A folder song
is keyed `file:<path>`, so it is the same favorite whichever run found it. **A package that fails is a line in `problems`**, as is a folder that cannot be
read, and the rest load. A package whose id was already found is skipped and reported.

`songs` is every song, sorted by title then artist, each with its package's index and a folded
`title artist` string. `search(query)` folds the query and keeps the songs containing every word.
`fold` lower-cases and takes the accents off Latin letters ("Coração" folds to "coracao") with a
table, not a Unicode normalization crate.

Each song also carries its two scores, `play` and `sing` (0 to 10): a package's from its manifest's
`suitability` and `lyrics_suitability`, a loose file's from the check below. A third, `chords`
(`pm_song::chord_score`), is always the check's: no package says it, so it follows the detector.

**Whether each song plays is checked after the scan.** `Catalog::checker` copies the packages and
each song's package, number and whether it still wants a score into a `Checker`, which can be sent
to a thread; `Checker::run` reads and prepares every song as `Package::load` would, in the
catalog's order, and reports a `Checked`: `Playable::Yes` or `Playable::No(reason)`, the reason
being the error opening it gives, and, for a song whose package did not say, its two scores
(`spec::score` and `spec::score_lyrics`, a loose file with the parts `spec::suggested_entry`
suggests, which is also its part count), its length and how many parts it has; and for every song that plays, its chord score. The catalog records
them with `set_checked`, which only fills in what was missing (a song not yet reported is
`Playable::Unchecked`); `unplayable()` counts the songs that do not play. Nothing is cached on
disk.

## Specs

`pm_pkg::spec` is what a curator edits: `Spec { package, songs }`, the manifest with, in each song,
a `midi` path (relative to the spec unless absolute) instead of `file` (`SongEntry` flattened into
`SpecSong`).

- `Spec::load(path)` and `spec.save(path)` read and write it as pretty JSON.
- `Spec::for_files(spec_path, files)`: songs numbered in order and titled by file name, with
  `automatic_fixes` and `suggested_parts` (`suggest_parts`'s parts as records, a time range "to the
  end" written as just past the song's end), MIDI paths relative to the spec when they are below it, and the package named after
  the spec.
- `spec.score(spec_path)`: each song's `Suitability`, by `spec::score(entry, midi)`: the song with
  its fixes, its parts, its `default_transpose` and the curator's rating read from its current
  `suitability.rating`.
- `spec::score_lyrics(entry, midi)`: the song's `LyricsSuitability`, its words read with its
  `lyrics_encoding` and `language` as `Package::load` reads them, and its fixes applied.
- `spec.build(spec_path, out)`: scores each song into its `suitability` and `lyrics_suitability`,
  adds it to a
  `PackageBuilder` and writes the package, returning the manifest.

`Part` and `PartRecord` convert both ways; times are rounded down to whole milliseconds, so ranges
that met still meet, and a `time_ms` too large for microseconds saturates.

## `pm-pack`

`crates/machine/pm-pack`, a thin command line over `pm_pkg::spec` for scripts; `task pack -- …`
runs it.

- `spec SPEC.json SONG...`: `Spec::for_files`, saved.
- `build SPEC.json OUT.pmpkg`: `Spec::build`.
- `score SPEC.json`: each song's value, breakdown and warnings, from `Spec::score`.
- `describe PACKAGE`: the manifest, pretty-printed.

Tests build packages from synthetic MIDI made with `midly`; no package file is committed.
