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
- `SongEntry { number, title, artist?, language?, file, duration_ms, content_hash?,
  default_transpose, fixes, tags, suitability?, parts }`;
- `PartRecord { name, program?, selectors }`; `SelectorRecord { channel, track?, keys: [lo, hi]?,
  time_ms: [from, to)? }`.

Optional fields are left out when empty, so new ones do not raise `format`. `fixes` is a list of
`pm_song::Fix`, written as KaraokeMachine writes them (`{"fix":"mute_channel","channel":3}`, by
`pm_pkg::fixes`): a kind this build does not know is kept whole as `Fix::Unknown`, and a known kind
with a channel past 15 or a program past 127 makes the manifest unreadable. `suitability` is kept as
raw JSON. `Manifest::problems` lists
everything wrong in words a curator can act on: an unsupported schema, duplicate or zero song
numbers, songs without parts, parts without selectors, channels, keys or times out of range.
`FORMAT_VERSIONS_READ` lists the schemas this build reads.

A record converts to a `pm_song::Part`; `time_ms` becomes microseconds.

## Reading and writing

- `Package::open(path)` reads the manifest only and refuses the package if it has problems.
- `Package::load(number)` reads that song's MIDI, parses it, applies its fixes, works out its parts
  on the file's keys, then transposes it by `default_transpose`. **A selector naming a channel or
  track on which the file plays no note is dropped, with a warning in the log** (`missing_sources`
  says which). **Overlapping parts are refused here**, with the notes named (`overlaps`).
- `PackageBuilder::new(meta)`, `.add(entry, midi)`, `.write(path)`. `add` parses the MIDI, applies
  the fixes, refuses selectors naming a channel or track without notes (`missing_sources`),
  overlapping parts and parts that select nothing (`empty_parts`), and fills in `file`
  (`midi/<number>.mid`), `duration_ms` and `content_hash` (`sha256:` and hex). `write` checks the
  manifest and writes every song, then the manifest.

## The catalog

`Catalog::scan(dirs)` opens every `.pmpkg` directly inside each folder, in name order, and keeps
their manifests. **A package that fails is a line in `problems`**, as is a folder that cannot be
read, and the rest load. A package whose id was already found is skipped and reported.

`songs` is every song, sorted by title then artist, each with its package's index and a folded
`title artist` string. `search(query)` folds the query and keeps the songs containing every word.
`fold` lower-cases and takes the accents off Latin letters ("Coração" folds to "coracao") with a
table, not a Unicode normalisation crate.

## `pm-pack`

`crates/machine/pm-pack`; `task pack -- …` runs it.

- `spec SPEC.json SONG...`: a spec for these files, titled by file name, with `Parts::automatic`'s
  parts and the MIDI paths relative to the spec when they are below it.
- `build SPEC.json OUT.pmpkg`: a package from a spec. A spec is the manifest with, in each song, a
  `midi` path instead of `file` (`SongEntry` flattened into `SpecSong`).
- `describe PACKAGE`: the manifest, pretty-printed.

Tests build packages from synthetic MIDI made with `midly`; no package file is committed.
