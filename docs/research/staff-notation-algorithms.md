# Notation algorithms worth porting, and a crate for them

> A research note: findings, not commitments. See [`README.md`](README.md).

Which algorithms of `partitura` and `music21` (Python), or of the Rust libraries, are worth porting
to improve how the [scrolling staff](../decisions/display.md#a-lane-of-notes-can-be-drawn-on-a-staff-that-scrolls-sideways)
writes notes, and what a crate holding them would look like. Studied 2026-12-23. It follows
[`staff-libraries.md`](staff-libraries.md), which looked at whole libraries.

**Verified** means read in the source or measured here. **Inferred** is reasoning from that.

## The answer

**Port none of the Python code** (inferred from the measurements below). In what was measured,
small changes to our own rules do as well as the ported algorithms or better, for far less code:

| Change to our own rules | Measured gain, on music with a known score |
|---|---|
| 1. Cut a held note to the next start only when it passes it by at most a quarter of a beat, or a quarter of the gap | Note values right: 93.3% to 97.8% as written, 94.5% to 97.7% played lightly |
| 2. Spell notes outside the key in every key as C major does now | Right: 96.7% to 97.4% of all notes |
| 3. Beam short notes that start beside a longer, held one | Beam joins right in bars of several voices: 58.9% to 76.2% |
| 4. Beam eighths by the half bar in 4/4 and by the bar in 3/4 | Joins right: 88.4% to 91.0% (one voice), 86.8% to 91.0% (several) |
| 5. Split rests by the steps of the meter | Rests that need a choice, right: 37% to 83% |

Rows 2 to 5 were measured on the scores as written, and row 4 with the score's own voices.

The one algorithm that adds something ours cannot reach is **ps13**, for spelling notes outside the
key: 97.4% to 98.3% of all notes, after change 2. It is a small gain and can wait.

**A crate is worth making only to share our own rules**, not to hold ports. It would improve the
structure of the code, not the notation. See [the proposal](#a-crate-if-one-is-wanted).

## The candidates, algorithm by algorithm

Read at `partitura` 1.9.1 (commit 6d0654b), `music21` 11.0.0b24 (commit 4fd0cf3), `staveloom-core`
0.1.4, `dolce-model` 0.9.1 and `acorde-io` 3.4.0. All of this section is verified by reading. "Window"
says whether the algorithm can work on the notes near the screen, as ours does.

### Voices

| Library | Where | Method | Window |
|---|---|---|---|
| `partitura` | `musicanalysis/voice_separation.py`, `estimate_voices` (1,101 lines, uses `numpy`) | Contig mapping (Chew and Wu 2004): cuts the part where the number of sounding notes changes, then joins the pieces by nearest pitch, starting from where most notes sound | No: the number of voices is the most notes that sound at once anywhere in the part |
| `music21` | `stream/base.py`, `makeVoices` | First fit: each note goes to the first voice that is free. No pitch | Yes |
| `staveloom-core` | `midi_parser/builder.rs`, `separate_voices` | First fit in each bar, up to six voices | Yes |
| `acorde-io` | `midi/transcribe.rs`, `assign_voices` | First fit, higher notes first, up to four voices | Yes |
| `dolce-model` | `formats/midi/import.rs`, `voices_of_bar` | First fit in each bar, preferring the voice of the bar before | Yes |

`partitura` takes pitch, start and length, and returns a voice number for each note. It has two
modes: every voice one note at a time, or notes with the same start and length kept as a chord.

### Spelling, ties, rests, beams, triplets

| Task | `partitura` | `music21` | Rust libraries |
|---|---|---|---|
| Spelling | `musicanalysis/pitch_spelling.py`, `estimate_spelling` (335 lines): **ps13** (Meredith 2006). Looks at 10 notes before and 40 after; knows no key signature | `pitch.py`, `simplifyMultipleEnharmonics`: the least dissonant spelling, chord by chord | By the key signature, as ours |
| Ties | `score.py`, `tie_notes`: at bar lines, then up to three values | `makeTies` at bar lines, `splitAtDurations` by length alone | `staveloom-core` and `dolce-model` also cut at beats |
| Rests | `score.py`, `fill_rests`: ignores the place in the bar | `makeNotation.py`, `makeRests`: one for each gap, cut at bar lines, **not grouped by beat** | `staveloom-core` and `dolce-model` cut at beats |
| Beams | `score.py`, `infer_beaming`: by beat | `meter/base.py`, `getBeams` (about 270 lines, over a 2,412-line model of the meter): by the meter's own table | `staveloom-core`: by beat |
| Triplets | `score.py`, `find_tuplets`: equal notes in a row, exact lengths only | Each note to the nearest sixteenth or triplet eighth | `dolce-model` asks each beat, the idea ours now follows |

`music21`'s functions all work on its own model of a score (`Stream`), so a port would rewrite them
rather than translate them.

**PM2S** (Python, MIT) finds beats and voices with a neural network. It was not evaluated: it needs a
trained model at run time.

## Licenses

Verified from each repository's license file and file headers. What a port must do is my reading of
the licenses, not legal advice.

| Source | License | A port must |
|---|---|---|
| `partitura` | Apache-2.0, "Copyright 2022, Maarten Grachten, Carlos Cancino-Chacón, Silvan Peter, Emmanouil Karystinaios, Francesco Foscarin" | Include the license text, keep that copyright line, and say in each ported file that it was changed. **There is no NOTICE file**, so there is none to carry |
| `music21` | BSD-3-Clause, "Copyright (c) 2006-2026 Michael Scott Asato Cuthbert" | Keep the copyright line, the conditions and the disclaimer, also with the binary; not use the names to promote the app |
| `staveloom-core`, `acorde-io` | MIT or Apache-2.0, from `Cargo.toml` | Keep the copyright and license text. The published crates carry no license file, so take the text from the repository |
| `dolce-model` | **MIT and Apache-2.0**, from `Cargo.toml` | The same. The Apache part covers word lists that notation does not use |

- **Files with another origin**: in `partitura`, `utils/misc.py` (partly CC BY-SA 4.0, from Stack
  Overflow), `utils/fluidsynth.py` and `musicanalysis/meter.py` (adapted from another author). In
  `music21`, parts of `midi/` (public domain), a few helpers from Stack Overflow, its test suite for
  LilyPond (MIT), and its corpus of scores, which has terms for each piece. **None is in the
  functions above.**
- **An MIT crate may contain Apache-2.0 or BSD code**, but those files keep their own terms, and the
  crate's `license` field must name them, such as `MIT AND Apache-2.0` (inferred).
- **Writing an algorithm from its paper** instead of from the code brings none of these notices
  (inferred).
- **ps13 had patent filings**, in the UK and the US, from April 2003. Google Patents lists the US
  application, [US 2004/0216586](https://patents.google.com/patent/US20040216586A1/en), as
  abandoned. The result of the UK ones was not found, but a patent from 2003 or 2004 lasts 20 years
  at most, so they should be no obstacle now (inferred). For contig mapping, only a university's
  invention disclosure was found, no patent.
- **MuseScore's MIDI import is GPL-3.0**: neither read nor used here.

## How it was measured

- **Known music**: 156 staves with 42,649 notes, read from published scores: Bach chorales (two
  voices on each staff) and fugues, piano music by Haydn, Mozart, Beethoven, Schubert, Chopin and
  Schumann, a rag and songs; the first 64 bars of each. The
  scores are MusicXML files from the ASAP dataset and `music21`'s corpus, used for measuring only and not
  kept here. Also the 18 demo songs and ten generated
  phrases of [the earlier trial](staff-libraries.md#the-calculation-alone-staveloom-core-against-ours).
- **Timing**, at 100 beats a minute: as written; *light* (starts off by 8 ms in standard deviation,
  lengths 85 to 105%); *loose* (18 ms, 70 to 112%); and *legato* (starts as in light), each note held up to 60
  ms, up to 150 ms, or 100 to 250 ms past its written end.
- **The code run**: `partitura`'s and `music21`'s own functions where a result carries their name,
  except as noted. `staveloom-core`'s and `acorde-io`'s voice functions were copied into a trial
  program. Our note values came from the app's own functions. A Python copy of them, used for voices
  and beams, agreed with the app on 124,052 of 124,054 values and on every beat.
- **First fit** below is a copy of `music21`'s method. It gave the same next note as the real
  `makeVoices` for 97.6% of the notes; the rest was not explained.
- **For ties and rests**, the rules of all the libraries were rewritten from their source, not run.

## Results

### Note values, and how far a note may be held

A held note is the fault [the earlier trial](staff-libraries.md#the-calculation-alone-staveloom-core-against-ours)
found: ours cuts it to the next start when it lasts up to twice the gap. Percent of values right, all
the known music:

| Rule | As written | Light | Loose | Legato to 60 ms | Legato to 150 ms | Legato 100 to 250 ms |
|---|---|---|---|---|---|---|
| Ours: up to 2 times the gap | 93.3 | 94.5 | 88.5 | 97.4 | 89.2 | **64.2** |
| Up to 1.5 times | 98.7 | 98.3 | 91.0 | 97.3 | 77.1 | 34.8 |
| Up to 1.25 times | **99.8** | **99.1** | **92.0** | 96.4 | 60.3 | 12.6 |
| **Past the next start by ¼ beat, or ¼ of the gap if longer** | 97.8 | 97.7 | 89.8 | **99.1** | **91.9** | 32.3 |
| Ours, first fit's voices | 98.4 | 97.6 | 90.6 | 97.0 | 68.2 | 30.1 |
| Ours, `partitura`'s voices (chords kept) | 98.5 | 97.6 | 90.0 | 97.2 | 71.7 | 35.8 |
| Ours, the score's own voices | 99.6 | 99.5 | 92.8 | 99.0 | 90.9 | 68.4 |

- **The quarter-beat limit does better than today's in every column but the last.** Bach's chorales
  gain most: 84.4% to 99.4% as written.
- **Separating voices first gains no more than a better limit**: they are within a point of each other
  on written, light and loose timing. With legato to 150 ms it is 20 points or more worse, as an
  overlap that is only legato opens a second voice.
- **The cost is heavy legato**, where notes overlap by more than a quarter of a beat. On the demo songs
  held up to 150 ms, it wrote 98% right where today's rule writes 100%. In every other timing the two
  were equal there.

### Voices

*Next* is how often the note that follows in the written voice also follows in the voice found.
*Chords* is how often two notes that start together are rightly put in one voice or in two. Percent,
as written, then loose:

| Music | Method | Next | Chords | Voices a bar (as written; the score) |
|---|---|---|---|---|
| Chorales | One voice, as ours | 81, 81 | 2, 2 | 1.00; 1.99 |
| | First fit | 81, 77 | 35, 66 | 1.65 |
| | `partitura`, single notes | **96, 93** | **98, 98** | 1.99 |
| | `partitura`, chords | 81, 78 | 35, 66 | 1.66 |
| Classical piano | One voice, as ours | **96, 96** | 79, 79 | 1.00; 1.16 |
| | First fit | 91, 85 | 87, 59 | 1.21 |
| | `partitura`, single notes | 90, 86 | 21, 22 | 1.76 |
| | `partitura`, chords | 92, 86 | 87, 59 | 1.21 |
| Romantic piano | One voice, as ours | 91, 91 | 82, 82 | 1.00; 1.38 |
| | First fit | 90, 80 | 92, 61 | 1.37 |
| | `partitura`, single notes | 84, 80 | 17, 18 | 2.18 |
| | `partitura`, chords | 90, 80 | 92, 62 | 1.37 |

- **`partitura` is excellent for strict counterpoint and wrong for piano music.** With single notes it
  gives each note of a chord a voice. With chords kept, it is no better than first fit.
- **It is not stable while scrolling.** Given six bars instead of the whole part, it chose the same next
  note 93 to 96% of the time, so voices would change as the view moves. First fit gave 100%.
- **`staveloom-core` and `acorde-io`** were at or a little above first fit on piano music.
  `staveloom-core` held up best when played loosely (*next* 90% and 87%), still below one voice alone.
- **No method tried is good enough on played music to decide stems for a whole part** (inferred). Ours
  already writes notes of different values that start together as two stacks, without a voice model.

### Spelling

Percent spelled as the score does, with the score's key signature given to the methods that use one:

| Method | All notes | Notes outside the key |
|---|---|---|
| Ours: by the key; outside it sharps in sharp keys, flats in flat keys | 96.7 | 74.5 |
| **Ours, C major's rule moved to every key** | 97.4 | 80.5 |
| ps13 (`partitura`) alone | 90.2 | 81.7 |
| ps13, the whole piece moved to the key | 97.7 | 86.6 |
| ps13 on 120 notes at a time, moved to the key | 97.2 | 87.3 |
| **By the key; ps13 only outside it, 120 notes at a time** | **98.3** | **87.2** |
| `music21`, on the notes it could be run on | 95.5 | 65.9 |
| Ours, on those same notes | 96.8 | 69.8 |

- **Ours has a fault**: in a minor key with flats it writes the raised leading note as a flat, D♭ for C♯
  in D minor. In C major it already chooses C♯ E♭ F♯ G♯ B♭. The second row makes the same choice around
  every key.
- **ps13 alone can name a whole passage in sharps where the score has flats**, or the reverse, so it
  needs the key signature. Moving the whole piece to the score's key corrects most of its errors.
- **A wrong key costs more than either rule gains**: with the key estimated from the notes, ours
  falls to 95.0%, and the second row to 95.4%.

### Beams

Percent of neighboring short notes joined, or left apart, as in the score. As written:

| Rule | Bars of one voice | Bars of several voices |
|---|---|---|
| Ours, on the staff | 88.1 | 58.9 |
| **Ours, a held note beside a short one no longer ends the beam** | 88.1 | 76.2 |
| By beat, first fit's voices | 88.3 | 84.9 |
| By beat, `partitura`'s voices | 85.1 | 84.7 |
| By beat, the score's voices | 88.4 | 86.8 |
| `music21`'s `getBeams`, the score's voices | 90.1 | 86.5 |
| **By half bar for eighths alone, the score's voices** | **91.0** | **91.0** |

- **The rule for the meter matters as much as the voices.** The half-bar rule is a few lines and does
  better than `music21`'s.
- **First fit loses its lead in played music**: 77.9% (light) and 73.3% (loose) in bars of several voices,
  and in bars of one voice 84.8% and 82.6%, below our 88%.
- **Not measured**: the two rules in bold together, and the first of them on played music.

### Rests and ties

Percent written as the score does:

| | Ours | `music21` | `partitura` | `acorde-io` | `dolce-model` | `staveloom-core` | By the steps of the meter |
|---|---|---|---|---|---|---|---|
| Rests that need a choice (540) | 37 | 38 | 37 | 38 | 65 | 73 | **83** |
| Other rests (1,998) | 100 | 100 | 100 | 100 | 100 | 100 | 100 |
| Notes tied inside a bar (473) | 23 | 16 | 18 | 17 | 55 | **69** | 63 |
| Notes tied over one bar line (546) | 97 | **98** | **98** | 97 | 95 | 94 | 78 |

- A rest **needs a choice** when it could be split in several ways, such as two and a half beats.
- **The steps of the meter**: a rest may start only where a value of its length can stand: a half on beat 1
  or 3 of 4/4, a quarter on a beat. It is a rule of ours, not a port.
- **Ties are [decided against](../decisions/display.md#a-lane-of-notes-can-be-drawn-on-a-staff-that-scrolls-sideways)**
  on this staff, so nothing is proposed. A page of sheet music would need them: about 2.4% of the notes in
  the scores are tied.

### Real songs

83 songs without a score, 735 staves, 303,191 notes. This shows how much would change, not whether it
would be right:

- **15% of the notes sound past the next start.** About half of those (47%) do so by less than 60 ms,
  which is legato, and 29% by more than 250 ms, which is a held note.
- **The quarter-beat limit changes 2.0% of the values.**
- **Beam joins**, with the new limit: 49,814 on one voice, 52,737 with a second voice for each held note (6%
  more). 1,482 of the first would be lost.
- **Rests**: 21% of the silences inside a bar would be written otherwise by the steps of the meter.
- **Spelling**: 0.8% of the notes would change, one in ten of those outside the key.
- **Speed**: first fit took under a second for all the songs. `partitura`'s voices took 24 to 35 seconds
  in Python for the 59% of the notes it was given; parts over 900 notes were left out.

## What to do, in order

All of it is inferred, and each step is a change to `pm-display` and `pm-staff`. Sizes are rough and
leave out tests.

| Step | Size | Worth it |
|---|---|---|
| 1. The quarter-beat limit in `written_end` | 10 lines | Yes, first: the largest gain. Changes [the ¾ to 2 times rule](../decisions/display.md#a-lane-of-notes-can-be-drawn-on-a-staff-that-scrolls-sideways) |
| 2. C major's spelling in every key, in `KeySignature::spell` | 20 lines | Yes |
| 3. Beams past a held note, in `Written` | 60 lines | Yes. The stacks for each value exist already |
| 4. Beams by the half bar | 40 lines | Yes, but it changes a decision: beams now show the beat, which may be easier for a learner |
| 5. Rests by the steps of the meter | 60 lines | Yes. The decision notes that beats are not grouped "as a score would" |
| 6. ps13 for notes outside the key, from the paper | 200 lines | Later, if wrong accidentals still stand out |
| Voices from `partitura` | 700 lines | **No** |
| Anything from `music21` | | **No** |
| Ties | 100 lines | Not on this staff; only for a page of sheet music |

## A crate, if one is wanted

The rules now sit in `pm-display`, in `staff_roll.rs` and `staff_triplets.rs`. They ask the staff's
`Geometry`, which is made of pixels, which staff a key is on, and they cannot be used without SDL. A crate
would let them be tested and used without a screen, for example for a page of sheet music.

**Recommendation** (inferred): make the five changes first, where the code is. Make the crate when
something else needs the rules.

- **Name and place**: `pm-notation`, in `crates/song/`, as it needs neither sound nor screen. No crate had
  that name on crates.io on 2026-12-23, nor `midi-notation`, a clearer name for a published one.
- **License**: MIT, as the workspace, with `publish = false` at first. It stays MIT only if no code of
  `partitura` or `music21` goes in, which is one more reason to write ps13 from the paper.
- **Dependencies**: none. In particular not `pm-song`, `sm-ui` or `sdl3`; `pm-display` converts.
- **What goes in**: note values and the limit for held notes, triplets, rests, which notes a beam joins, spelling, and the
  pitch and key types.
- **What stays out**: MIDI reading, tempo and beat finding, the choice of clef and the split between
  hands, colors, positions, and all drawing.
- **From `pm-staff`** it takes `pitch.rs`, `key.rs` and `Duration`, which use no SDL. `pm-staff` depends
  on it and exports them again, so its users do not change.

```rust
/// A note as played. Times are in microseconds, and notes are sorted by start.
pub struct Note { pub start_us: u64, pub end_us: u64, pub key: u8 }

/// The song's time: what `pm-song`'s `TempoMap` holds, as plain slices.
pub struct Time<'a> {
    pub tempos: &'a [Tempo],  // from when, microseconds a quarter note
    pub meters: &'a [Meter],  // from when, numerator and denominator
    pub beats: &'a [Beat],    // when, in which bar, which beat of it
}

/// Writes one staff. `notes` may be a window of the part, with a few beats to spare on each side.
pub fn write(notes: &[Note], time: &Time, key: impl Fn(u64) -> KeySignature) -> Staff;

pub struct Staff {
    pub notes: Vec<Written>,
    pub rests: Vec<Rest>,        // start, value
    pub beams: Vec<Vec<usize>>,  // the notes each joins, as places in `notes`
    pub triplets: Vec<Triplet>,  // from, until
}

pub struct Written {
    pub source: usize,           // the note's place in the input
    pub start_us: u64,           // as played, never moved to a grid
    pub value: Value,            // a duration, and whether it is a triplet's
    pub pitch: SpelledPitch,
    pub stack: u8,               // notes that start together with different values
}
```

**Size** (inferred): about 900 lines moved with their tests, and 150 new ones for the types and the
conversion. The order would be the types from `pm-staff`, then values and triplets, then rests, then
beams, with the staff drawn the same after each.

## Not checked

- How any of this looks on the screen: no change was made to the app.
- Whether the real songs would be written better, as no score of them was at hand.
- Timing taken from recorded performances: the uneven timing was generated.
- `partitura`'s ties, rests, beams and triplets were read, not run.
- Meters of five or seven beats, which are rare in the music used.
- The UK patent register for ps13.
