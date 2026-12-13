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
- **Not there**: `pm-song` reads no key signature (`MetaMessage::KeySignature` is not matched).

## Milestones

### 1. Keys and the grand staff in the libraries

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

### 2. The staff lane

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

### 3. A key when the file has none

- When a song has no key signature (most played-in files): a KAR lyric annotation's key where
  present, else the key estimated from the lane's notes over the song (Krumhansl–Schmuckler
  profiles), else C. Chosen once per song.
- Tested on the corpus: how many files have a key signature, and how often the estimate agrees
  with one where both exist.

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
