# Suitability: scoring a song

> Part of the [architecture notes](../ARCHITECTURE.md). Product decisions live in
> [`docs/decisions/`](../decisions/); this file says how the thing is built.

## `pm-suitability`

`assess(song, parts, transpose, rating) -> Suitability` scores a song from 0 to 10 with its curated
parts. `song` is the song with its fixes applied and its file's own keys, which the selectors name;
`transpose` is its `default_transpose`, which the range component applies to the keys it checks.
`rating` is the curator's, 0–10.

`Suitability { value, breakdown, rating?, warnings, revision }`, serde both ways, is what a manifest
stores in `suitability`:

- `Breakdown { arrangement, channels, selectors, range, curator? }`, each 0–2, the components in
  [the decision](../decisions/curation.md#suitability-also-rates-how-well-the-parts-separate).
- `Warning { code, message }`: the code is a snake-case `WarningCode`, stable across rewordings;
  a code from a newer rubric reads as `other`.
- `revision` is `REVISION` (1), raised whenever a component or threshold changes meaning, so a
  package scored by an older rubric can be found and rescored.

**`value` is the sum scaled to 10**: `round(total × 10 / max)`, where `max` is 10 with a rating and 8
without, so an unrated song still spans the whole scale. An unrated song gets the warning "not
rated by a curator".

## The components

- **`arrangement`**: one point for enough instrument channels (3 melodic, or 2 and drums), one for
  being at least 60 s long with at least 60 notes a minute.
- **`channels`**: a melodic channel is mixed when its notes are played under programs of more than
  one GM family (program / 8). 2 with none mixed, 1 with one, 0 with more.
- **`selectors`**: a part needs ranges when any of its selectors has a track, time or key range. 2
  when none does, 1 when at most half do, 0 otherwise (and 0 for no parts at all).
- **`range`**: each melodic part (a part with a program; drum-channel notes skipped) is checked
  against its family's row of `thresholds::FAMILIES`: lowest and highest key and polyphony, the most
  of its notes sounding at once (a note ending as another starts does not overlap it). A part fits,
  misses a little (at most 5% of its notes out of range and polyphony over by at most 1), or misses;
  the component is 2 minus the worst part's miss.
- **`curator`**: `round(rating / 5)`, absent without a rating.

Every tuning number is in the `thresholds` module. The family table is a first guess from the real
instruments each family names, with the solo winds and synth leads monophonic.
