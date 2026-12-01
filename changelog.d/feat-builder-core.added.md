- Songs in a package play with their fixes applied: a channel muted, its bank select ignored, its
  program forced or a bend left off centre recentred, as in KaraokeMachine.
- A package song plays transposed by its default transposition.
- `pm-pack spec` suggests parts: one per instrument, merging the channels that play it and splitting
  a channel whose instrument changes mid-song by time.
- Songs get a suitability score from 0 to 10: how full the arrangement is, whether each channel
  keeps one instrument, how simply the parts are picked out, whether each part fits its instrument,
  and the curator's rating.
- `pm-pack score SPEC.json` prints each song's suitability with its breakdown and warnings, and
  `pm-pack build` stores it in the package, keeping the curator's rating.
