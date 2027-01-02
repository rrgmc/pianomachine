# A staff view: notes placed by time on a staff

> A research note: findings, not commitments. See [`README.md`](README.md).

Whether PianoMachine could show a part on a staff, and how much of "sheet music" that needs.
Written 2026-12-05 from a discussion with the person, prompted by
[Keywise](https://reightb.itch.io/keywise), another piano-learning app, which offers "falling
notes or sheet music" as its practice modes. Nothing was built or measured.

**Verified** means checked in this repository's code or decisions, or stated on an app's own page;
**inferred** is reasoning about what it would take here.

## Why full sheet music is hard

The hard part is not drawing but **transcription** (inferred). A MIDI file records when keys go
down and up, not how the music is written. Engraving a part from MIDI means:

- **quantizing** human timing to a grid, and deciding which grid (sixteenths, triplets, swing);
- choosing **durations, ties and rests**, and where a note is split across a bar line;
- splitting the notes into **hands and voices**, so a held note and a moving line read apart;
- **spelling** each pitch, sharp or flat, from the key;
- **beaming**, stem directions and the spacing that makes a bar readable.

Dedicated notation programs still get this wrong on played-in MIDI (inferred, from common
experience; not tested here). The files PianoMachine opens are mostly played in, of varying
quality, so a transcribed score would often be cluttered with ties, odd rests and tuplets.
Keywise sidesteps the problem with a small curated library;
PianoMachine opens whatever file it is given.

[`view-modes.md`](view-modes.md) already names sheet music as the most work of the views studied.

## Drawing is tractable

Staves, clefs, note heads, stems, ledger lines and accidentals can all be drawn as glyphs from an
[SMuFL](https://www.w3.org/2021/03/smufl14/) music font such as
[Bravura](https://github.com/steinbergmedia/bravura), under the SIL Open Font License (inferred:
nothing drawn yet). The lines themselves are rectangles. Text in `pm-ui` is drawn through
SDL3_ttf (verified, its `Cargo.toml`), so a music font could plausibly be loaded the same way and
its glyphs drawn by code point; whether SDL3_ttf renders SMuFL's private-use glyphs at the sizes
and positions needed is open.

## The middle ground: proportional notation

A **staff view**, a piano roll drawn on a staff (inferred design):

- A **grand staff** (treble and bass) scrolls sideways, or the notes move toward a fixed "now"
  line, as the falling notes move toward the keys today.
- Each **note head** is placed vertically by its staff position (pitch to line or space, with an
  accidental or a key signature) and horizontally by its **time**, exactly as the falling notes are
  placed by time.
- A note's **length** is a bar or tail after the head, as on a piano roll, instead of a written
  duration.
- **No beams, ties, rests or tuplets**, and **no quantization**: the timing shown is the file's.

It teaches reading pitch on the staff, the part of reading music that transfers to printed scores,
while staying honest to the MIDI timing. Rhythm is read as distance, as it is on the falling notes.

Proportional or "piano roll on a staff" notation exists in some learning apps and in the
score-like views of some MIDI editors (inferred, from general knowledge; no specific app was
checked for this note).

## Open questions

The proportional staff was built on a lane of notes on 2026-12-13 ([the
decision](../decisions/display.md#a-lane-of-notes-can-be-drawn-on-a-staff-that-scrolls-sideways)),
which settles the treble-or-bass, seconds, lanes, bar lines, keyboard and drums questions below;
the rest stay open.

- **Lyrics under the staff**, each syllable under the notes it is sung on, as printed songs do.
- **Transposing clefs** (a guitar's treble an octave down): settled on 2027-01-02, [guitars and basses
  are written an octave
  up](../decisions/display.md#guitars-and-basses-are-written-an-octave-up-on-the-staff).
- **Accidentals carried through the bar**, as printed music does, rather than written on every
  note that differs from the key: the bar lines are there, but without written rhythm each note
  reads by itself.
- **A staff of chords that scrolls sideways**, in place of the falling chord cards on a lane of
  chords.
- **Sharps or flats.** A file's key signature meta event where present (read since 2026-12-13),
  and a few KAR files write one in the lyric stream (`B=#####`): about 2 in 20,000 corpus files,
  so not read; `sm-lyrics` only finds where the annotation ends, to drop it from the first line.
  Otherwise the key estimated from
  the notes (the chord detection, [`chord-detection.md`](chord-detection.md), is a related
  problem), else a fixed rule (sharps going up, say).
- **Treble or bass.** A fixed split at middle C; the existing split of a part across lanes by key
  range (verified in [the decisions](../decisions/display.md#busy-parts-can-fall-on-lanes-of-their-own));
  or a staff per part. A fixed split makes a melody that crosses middle C jump between staves.
- **Chords and seconds.** Heads a second apart sit side by side, offset from the stem; several
  accidentals in one chord need staggering.
- **Notes far from the staff.** How many ledger lines before switching to an 8va line, and whether
  that switch is per note or per passage.
- **Lanes and parts.** One staff per lane, or a grand staff only for keyboard parts and a single
  staff for the rest; a clef per instrument's range.
- **Bar and beat lines.** From the tempo map and time signatures; the app already draws beat lines
  on the piano rolls (verified, [the decision](../decisions/display.md#beat-lines-can-be-drawn-on-the-piano-rolls)).
  Bar lines on a staff read naturally.
- **A keyboard under it.** Whether the keyboard stays under or beside the staff, so a note can be
  matched to a key while the reading is learned.
- **Drums.** Excluded: they have their own pads and tracks, and percussion staves are another
  convention.
- **Performance.** A glyph per note head, accidental and ledger line in the SDL renderer; probably
  fine at a falling-notes density, not measured.
- **The font route.** Whether a music font fits the text drawing in `crates/playback/pm-ui`, or
  glyphs are better pre-rendered to a texture atlas.

## What full notation would take beyond this

Everything in [why it is hard](#why-full-sheet-music-is-hard): quantizing to a chosen grid,
written durations with ties and rests, voices and hands, beaming and stems, and bar-by-bar spacing
instead of time-proportional spacing. Each is a heuristic that fails on some files, so it would
also need a way to correct or curate a part, and probably a cache of the result per song (a
`.pmpkg` could carry it). The staff view is a step that needs none of these, and stays useful if
full notation never comes. The libraries that could engrave it, and those that turn MIDI into a
score, are in [`staff-libraries.md`](staff-libraries.md).

## Sources

- Keywise: [itch.io page](https://reightb.itch.io/keywise)
- SMuFL: [the specification](https://www.w3.org/2021/03/smufl14/)
- Bravura: [GitHub](https://github.com/steinbergmedia/bravura)
