# Plan: a lane of notes on a staff that scrolls sideways

**What**: a lane of notes can be drawn as a staff, every note of its parts on it, moving right to
left past a play line, without written durations, rests or ties: a piano roll on a staff. Why, and
what is settled, is [the
decision](../decisions/display.md#a-lane-of-notes-can-be-drawn-on-a-staff-that-scrolls-sideways);
the design it takes up is [the staff view research](../research/staff-view.md#the-middle-ground-proportional-notation).

## What is there to build on

- **`pm-staff`** (`crates/playback/pm-staff`) has the pitch model (`Clef`, `SpelledPitch`,
  `Letter`, `Accidental`), the layout (`StaffMetrics`, `ClusterLayout` with seconds side by side,
  ledger lines) and the drawing (`draw_staff_lines`, `draw_clef`, `draw_notehead`,
  `draw_accidental`, `draw_cluster`, `draw_cluster_labels`). It has two clefs and no key
  signature.
- **A lane that is not keys** already exists: `LaneKind::Lyrics` takes its lane's edges from
  `Stage::boards` and draws itself into that rect (`lyrics::draw_lyrics_lane`). A staff lane is
  drawn the same way.
- **Boxes of fixed size** ([the layout](../decisions/display.md#the-lanes-stand-in-a-layout-of-boxes-split-in-two)):
  a staff lane gets its width from its box, so a player who wants room to read ahead gives it a
  wide box, such as the full width across the top.
- **A view already keeps `drawn` and `clef` for every lane** (`views/v3.rs`'s `ViewLane`), so a
  lane of notes on a staff needs no new field there; only `clef` gains a value.
- **The tempo map** gives beats and bars (`pm_song::TempoMap`), as the beat lines use.
- **Keys and the grand staff** (milestone 1): `pm_song::KeySignature` and `Song::key_at`,
  `pm_staff::KeySignature`, `draw_key_signature`, `GrandStaffMetrics` and `draw_brace`.

## Milestones

### 1. Keys and the grand staff in the libraries: *done* 2026-12-13

What was built, for milestone 2:

- **`pm-song`**: `TempoMap::key_signatures: Vec<KeySignature>` (`time_us`, `fifths` held to
  −7..=7, `minor`), one per time, **empty when the file sets none** (milestone 3 tells a written
  key from a guessed one by it). `TempoMap::key_at` / `Song::key_at(time_us) -> Option<KeySignature>`:
  the last at or before the time, else the first, so a signature written after a pickup stands from
  the start. `Song::transpose` moves the signatures too (`KeySignature::transposed`, written with
  five flats to six sharps), so a transposed song's staff shows its sounding key.
- **`pm-staff`**: `KeySignature::new(fifths)` (held to −7..=7; no major or minor, which spelling
  does not need; `KeySignature::C`), `fifths()`, `count()`, `letter_accidental(Letter)`,
  `spell(midi) -> SpelledPitch` and `accidental_for(SpelledPitch) -> Option<Accidental>`
  (`None` when the key gives it). `glyphs(clef)` gives each sharp or flat with its staff step;
  `draw_key_signature(pen, metrics, clef, key, x0, color)` draws them from `x0` (the clef's right
  edge) across `StaffMetrics::key_signature_width(key)` (`0` for C; `key_glyph_width` each).
- **The grand staff**: `GrandStaffMetrics { treble, bass }`, `from_rect(rect, treble_steps,
  bass_steps)` (each a `RangeInclusive<i32>` of steps from its own bottom line; one line gap for
  both; the gap is four line gaps, more when ledger notes between need it), `staff(clef)`,
  `staff_for_key(key) -> (Clef, &StaffMetrics)`, `clef_for_key(key)` (60 and up treble),
  `top_y`/`bottom_y`/`brace_width`, and `draw_brace(pen, grand, x1, color)` left of `x1`.
- The names collide: `pm_song::KeySignature` (a timed event) and `pm_staff::KeySignature` (the
  key); `staff_roll.rs` bridges them with `pm_staff::KeySignature::new(k.fifths)`.


- `pm-song`: read `KeySignature` meta events into the tempo map's style of list (time, sharps or
  flats, major or minor); `Song::key_at(time)`. A test fixture with a key change.
- `pm-staff`: a `KeySignature` type (−7..=7) that spells a MIDI key for the key (its scale's
  letters, chromatic notes as sharps in sharp keys and flats in flat keys; in C, C♯ F♯ G♯ and
  E♭ B♭) and says which accidental, if any, a spelled note needs against it, naturals included.
  `draw_key_signature` after the clef, in the standard order and octave per clef.
- `pm-staff`: a grand staff, treble over bass with a gap of one staff, as two `StaffMetrics`
  laid out together and a brace; a note at or above middle C goes on the treble, below on the
  bass.
- Unit tests for spelling in every key, accidentals against the key, and the grand staff's
  placement. No change a user sees.

### 2. The staff lane: *done* 2026-12-13

What was built, for milestones 3 and 4 (the detail is in
[`architecture/display.md`](../architecture/display.md#chords-on-the-lanes)):

- **The key hook**: `staff_roll::unwritten_key(notes)` gives the key where the song sets none, `C`
  for now. It is called once per set of parts, from `Reach::of` (kept by `Screen::staff_reach`),
  with the lane's notes over the whole song as `(start_us, end_us, key)`, transposed: where the
  Krumhansl–Schmuckler estimate goes, unchanged elsewhere. `staff_roll::key_at(song, transpose,
  unwritten, time)` takes it wherever `Song::key_at` is `None`. A KAR annotation's key needs the
  song too: give `unwritten_key` the `&Song`, or read it in `Screen::staff_reach`.
- **Held keys**: `Shown::held` (a `u128` of keys) reaches `Screen::draw_staff_lanes`. Each held key
  can be a `pm_staff::NoteHead { hollow: true, .. }` in the held-key color, spelled with the key at
  `now_us`, laid out with `ClusterLayout::layout_in_key` at `Roll::play_x` on the staff
  `Geometry::staff_for_key` gives, and drawn with `draw_cluster` after `staff_roll::draw` and before
  the play line. A cluster's heads are placed by step alone, so a held note and the note to play
  on one step overlap: offset the held cluster a head's width left.
- **Loop marks**: `Roll::x_of(time_us)` gives a time's x; `RollLayout` could take
  `loop_marks: Vec<f32>` from `Shown::loop_marks` in `lay_out` (as `key_changes` is) and `draw`
  a vertical line in the loop color across `Geometry::span_y`. The falling lanes' marks
  (`draw_loop_marks`) are horizontal across the whole stage; the staff lane covers them, so they
  stay off it until then.
- **Found building it**: the tests that every catalog key is asked for read only quoted keys of
  lowercase letters and dashes, so the play line's values are `panel-staff-line-quarter` and so
  on, not `-25`. The ledger lines are drawn under the heads (`draw_cluster`'s order), not over
  them as the list below says. Bar lines are always drawn; beat lines only with *Beat lines on the
  lanes*, so the staff is not crowded by default.

- **The setting**: the Lanes panel's *Drawn* row shows on a lane of notes too, offering *Keys*
  and *Staff* only (`settings_of` in `pm-display/src/lanes.rs`). On a staff, the *Clef* row:
  *Auto*, *Treble*, *Bass*, *Grand* (grand only on a lane of notes). `--lane-instrument C:staff`
  and `--lane-clef C:grand` accept them (`lane_args.rs`). `LaneClef::Grand` saved as `grand`.
- **The kind**: `LaneKind::Staff` in `Screen::lane_kinds`, for a lane of notes drawn as a staff
  with a melodic part on it; a lane of only drums stays drums. Not `keyed()`: no keyboard, no
  auto-fit, left out of the played-chord plates, as the lyrics lane is.
- **Auto clef**: over the lane's melodic notes (transposed), *Treble* when nine in ten are at or
  above F3 (three ledger lines under the treble), *Bass* when nine in ten are at or below G4
  (three over the bass), the one the median is nearer when both hold, *Grand* when neither does.
  Fixed for the song, so the staff never changes under the player.
- **Its height**: `StaffMetrics::from_rect` over the lowest and highest step the lane's notes
  reach in the whole song, the line gap capped so a narrow range does not draw a huge staff and
  floored so a wide one keeps readable heads (notes beyond it draw their ledger lines past the
  lane's edge, clipped).
- **The play line**, the moment to play, is drawn as [the hit line](../decisions/display.md#the-moment-to-play-can-be-a-line-above-the-keys)
  is, always shown, at the View panel's *Staff play line* share of the lane's width from its
  left: ¼ (the default), ⅓ or ½; `--staff-line 25|33|50`. A note sounds as its head crosses it.
- **Time to pixels**: notes move as many pixels a second sideways as they fall on the other lanes
  (the stage's falling height over the lookahead), so every lane moves at one speed; what lies
  right of the line is the look ahead, what lies left of it the recent past.
- **Drawn, back to front**: bar lines and beat lines (bars stronger), the staff lines, each note's
  tail (a bar along its line or space as long as it lasts, the hold band's look), the noteheads
  with accidentals against the key, ledger lines, then the play line. Notes sounding within 40 ms
  of each other on one staff stack as one cluster (`ClusterLayout`), so a played-in chord does
  not smear. A head darkens once sounded, as [a note can go dark once it
  sounds](../decisions/display.md#a-note-can-go-dark-once-it-sounds-so-the-next-one-stands-out).
- **Fixed at the left**, over the notes that have passed: the clef (or brace and both clefs) and
  the key signature, on the lane's back color, so the notes slide under them. A key change
  redraws the signature as it reaches the play line, and a thin double bar marks it on the staff.
- **Colors and names**: heads blue, or the notes' colors with *Staff notes in note colors*;
  letters beside them with *Note names on the staff*, as the chord staff does.
- **Code**: `pm-display/src/staff_roll.rs`: a pure layout (notes, now, rect, scale, key, clef in;
  heads, tails, accidentals, lines out), tested without a window, and its drawing on
  `pm-ui::Shapes`. The visible notes are found by time, as `draw_notes` finds them.
- **Pocket**: its lanes dialog follows the full app's, so the setting reaches it; check a staff
  lane on the phone's narrow boxes.
- **Docs in the same change**: the guide, `architecture/display.md`, a changelog fragment, and
  the decision's "built" date.

### 3. A key when the file has none: *done* 2026-12-13

What was built and found (the detail is in
[`architecture/song.md`](../architecture/song.md) and
[`architecture/display.md`](../architecture/display.md#chords-on-the-lanes)):

- **`pm_song::estimate_key(notes)`** (`key_estimate.rs`): Krumhansl–Schmuckler, `(key,
  duration_us)` in, a `KeySignature` at time 0 out (a minor key with its relative major's
  fifths, `minor` set), `None` with no notes or a flat histogram. Unit tests: every major scale,
  minor scales, a melody in two keys, octaves, no notes.
- **`staff_roll::unwritten_key`** calls it over the lane's notes (transposed, so it follows the
  transposition), C when it names none; it is still called once per set of parts from
  `Reach::of`, kept by `Screen::staff_reach`.
- **The KAR lyric annotation is not read**: `sm-lyrics`' `key_annotation_end` only says where a
  `B=#####` annotation ends so the first line can drop it; it does not give the key, and the form
  is about 2 in 20,000 corpus files (one of them writing two keys). Not worth reading.
- **`task keys DIR=… LIMIT=…`** scores the estimate against written signatures. Over 5,000 files
  sampled across the corpus: 64% write a key signature, 6% of those change key, and two in three
  written are C major, mostly a default (the estimate agrees with a quarter of them). Where a key
  other than C major is written, the estimate has the same signature 74% of the time, key and mode
  59%, a fifth away 13%.

### 4. Reading against the player

- **The keys held on a MIDI instrument** drawn as hollow heads on the play line, in the held-key
  color, so the player sees their note beside the one to play.
- **The loop's marks** as vertical lines on the staff.

## Later, not decided

- **Lyrics under the staff**, each syllable under the notes it is sung on, as printed songs do.
- **An 8va line** for a passage beyond a set number of ledger lines.
- **Transposing clefs** (a guitar's treble an octave down), so a guitar part sits on the staff as
  guitar music is written.
- **Accidentals carried through the bar**, as printed music does, rather than written on every
  note that differs from the key.
- **A staff lane of chords that scrolls sideways**, in place of the falling chord cards.
