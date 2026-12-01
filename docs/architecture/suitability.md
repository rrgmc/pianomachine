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
- `revision` is `REVISION` (2), raised whenever a component or threshold changes meaning, so a
  package scored by an older rubric can be found and rescored. Revision 2 scored instruments per
  part, freed track and time ranges, counted polyphony from chord starts and left tiny parts out of
  the range; the Package Builder's `ANALYSIS_REVISION` rose with it (5), so a scan reads every
  file again.

**`value` is the sum scaled to 10**: `round(total × 10 / max)`, where `max` is 10 with a rating and 8
without, so an unrated song still spans the whole scale. An unrated song gets the warning "not
rated by a curator".

## The components

- **`arrangement`**: one point for enough instrument channels (3 melodic, or 2 and drums), one for
  being at least 60 s long with at least 60 notes a minute.
- **`channels`** (named for what it checked before revision 2, as stored): a part is mixed when its
  melodic note-ons (`Parts::event_part`) are played under programs of more than one GM family
  (program / 8), warning `mixed_part`. 2 with none mixed, 1 with one, 0 with more. A song with no
  parts is checked per channel instead, warning `mixed_channel`. Suggested parts split a channel
  where its program changes, so they are never mixed.
- **`selectors`**: a part needs ranges when any of its selectors has a key range; track and time
  ranges are exact cuts and cost nothing. 2 when none does, 1 when at most half do, 0 otherwise
  (and 0 for no parts at all).
- **`range`**: each melodic part (a part with a program; drum-channel notes skipped) is checked
  against its family's row of `thresholds::FAMILIES`: lowest and highest key and polyphony. A part's
  polyphony is counted chord by chord: notes starting within `CHORD_SPREAD_US` (50 ms) of a chord's
  first note are one chord, and the most of them sounding at once is its size (a note ending as
  another starts does not overlap it). So a strum's tails ringing under the next strum, and a grace
  note ending before its note, do not count. A part fits, misses a little (at most 5% of its notes
  out of range and polyphony over by at most 1), or misses; the component is 2 minus the worst
  miss among the parts with at least `MIN_PART_SHARE` (5%) of the parts' melodic notes. Smaller
  parts are still warned about.
- **`curator`**: `round(rating / 5)`, absent without a rating.

Every tuning number is in the `thresholds` module. The family table is a first guess from the real
instruments each family names, with the solo winds and synth leads monophonic. A note ending up to
50 ms after the next starts does not count as sounding with it, since a sequenced legato line
overlaps by a few ticks.

## The lyrics suitability

`assess_lyrics(song) -> LyricsSuitability { value, breakdown, warnings, revision }` (the `lyrics`
module, a port of `km-suitability`'s `suitability.rs`) scores the words apart from the suitability,
as [the decision](../decisions/curation.md#the-words-are-scored-apart-and-never-move-the-suitability)
says: `LyricsBreakdown { lyrics, sync }`, 0–3 each, `value = round(total × 10 / 6)`, and
`LyricsWarning { code, message }` with KaraokeMachine's codes (`no_lyrics`, `negligible_lyrics`,
`partial_lyrics`, `chord_names_only`, `sparse_lyrics`, `brief_singing`, `no_word_boundaries`,
`line_level_lyrics`, `lyrics_all_at_zero`, `poor_lyric_sync`) and one of PianoMachine's own,
`no_melody`: the words land on the music (no `poor_lyric_sync`), yet the best single melodic
channel has a note within `SYNC_WINDOW_MS` of fewer than `POOR_SYNC_ALIGNMENT` of the syllables.
It moves no score. `LYRICS_REVISION` (2, for `no_melody`) moves on its own. Its thresholds are
KaraokeMachine's, in `thresholds`. Over 8,000 corpus files, `no_melody` flagged 48 of about 6,000
with words. The ones checked by hand were backing tracks, with no melodic channel under more than
about half the syllables. A tune split across channels by section would be flagged too.

What it reads that `pm-song` had to start carrying: `LyricLine::contact_redacted` (the line had an
address or telephone number masked, so it counts as a credit) and `Song::lyrics_divided` (the file
spaces every syllable or none). KaraokeMachine reads both from its parser the same way, since the
rewritten text can no longer say so. Where the two differ:

- **Sync is asked of every melodic channel**, never of a melody channel alone: it always takes
  KaraokeMachine's fallback, even where `detect_melody` finds the sung line. Busy arrangements may
  score sync a little higher than KaraokeMachine would.
- `pm-song` already drops lines that are only a notice or contact details, and banners at either
  end, so fewer lines reach the credit count.
- There is no encoding warning and no "lyrics without notes": `pm-song` says nothing of whether
  its encoding was guessed, and refuses a file without notes.

## The melody channel

`detect_melody` and `rank_melody` (the `melody` and `channel` modules) are KaraokeMachine's melody
detection, copied whole: `channel::measure` takes each channel's onsets, register, share of notes in
singing range, monophony and the names of the tracks that play it; `melody::detect` gates on one
line, singing range and sounding under the words, weighs lyric alignment (4), a melody track name
(3), a note for each syllable (2), monophony (1) and channel 4 (0.5), and claims the winner only at
`MELODY_MARGIN` over the runner-up, else returns an `Abstention`. It moves no score. Where it
differs: everything is in the song's milliseconds, since `pm-song` times notes and syllables in
microseconds rather than ticks, and the thresholds are the constants of `thresholds`. It reads two
things `pm-song` started carrying for it: `Song::track_names`, decoded as the words are, and
`Song::lyrics_marked`, whether the file marks its line breaks (KaraokeMachine's
`lines_are_marked`), which decides whether words typed a letter at a time are aligned by their line
starts.

Over the first 3,000 files of a large karaoke library (2026-12-01, `task score-survey`, which
counts it), 2,983 read: a sung line was claimed in 2,139, on channel 4 in 1,036 of them, and no
file panicked. The rest abstained: 274 ambiguous, 191 outside singing range, 164 silent under the
words, 115 with nothing tying a channel to the singing, 97 with nothing monophonic, 3 drums only.

## Checking it against a library

`task score-survey DIR=… LIMIT=…` (the `score_survey` example) suggests parts for every MIDI and
KAR file under a folder, applies the automatic fixes, scores the result unrated, and counts
suggestions that broke a promise (a note in two parts, a part with no notes), panics, and the spread
of scores, components and warnings.

Over the first 20,000 files of a large mixed library (2026-11-30): 19,934 read, no broken
suggestion and no panic, 7.7 suggested parts a song. Values spread 3–10, most at 8–10. `range` is
the harshest component (0 for 43% of songs), nearly all from polyphony: wind, brass and synth lead
channels voiced in chords, and same-program channels merged into one part. That is what the rubric
is meant to say (a trumpet does not play chords), but the brass family's section programs may need
their own row. The guitar and bass rows were widened to seven- and five-string range after the
first 3,000 files flagged one bass part in three for a few notes below the low E.
