# Muskey: how a music player shows chords, tab and sheet music

> A research note: findings, not commitments. See [`README.md`](README.md).

What PianoMachine could learn from [Muskey](https://github.com/FuzzyIdeas/Muskey), a music player
for macOS and iOS that turns recorded songs into chords over the lyrics, tab, sheet music and a
piano roll. Studied 2027-01-02, at commit `bade9f4`.

**Verified** means read in its source or its `DEVELOPMENT.md`; the app was not run. **Inferred** is
reasoning about what it would take here. Nothing was built or measured for this note.

**License**: Muskey is AGPL-3.0 and PianoMachine is MIT. Its ideas can be used; its code must not be
copied or ported.

## The answer

| Idea | Worth it here (inferred) |
|---|---|
| [A capo](#a-capo) for the chords | Yes, the first to take: small, and it serves views that exist. [Done](../decisions/display.md#a-lane-can-have-a-capo) 2027-01-02, a setting of a lane |
| [A string and a fret for each note](#a-string-and-a-fret-for-each-note) | Yes, as a start for the planned fretboard, with a look ahead added |
| [A still page that turns by halves](#a-still-page-that-turns-by-halves) | Yes, if a page of tab or notation is ever made |
| [Smaller ideas](#smaller-ideas) | Some |
| Its rules for sheet music, its chord detection, its correction of chords by key | [No](#not-worth-taking) |

## What it does

All **verified**:

- It separates a recording into instruments, and a neural network,
  [Dettato](https://kobi.music/research/dettato) (Apache-2.0), turns one of them into notes. An audio
  library, [Essentia](https://github.com/MTG/essentia) (AGPL-3.0), finds the beats, the chords and the
  key.
- Notes are rounded to a sixteenth on those beats. Every bar has four beats, and the first beat found
  starts the first bar.
- One set of notes is drawn as tab, as a staff or as a piano roll. Guitar and bass open as tab,
  piano, voice and winds as a staff.
- The notes are saved as MusicXML, MIDI or text tab, and printed to PDF.

PianoMachine starts from MIDI, so it has the notes, the beats and the meter already. What carries over
is what comes after them.

## A capo

A capo is a clamp on a guitar's neck that raises every string by as many semitones as its fret.

- **Verified**: Muskey keeps a capo per song, from none to fret 11. It moves the chord names over the
  lyrics down by that many semitones, and counts tab frets from the capo. A note too low for a string
  with the capo on goes to another string. The same capo serves the lyrics and the tab.
- **Verified**: PianoMachine had none when this was written. Its guitar lanes, its chord sheet and the chords over the lyrics
  always name the chords as they sound, or as the file's chart writes them.
- **Inferred**: it suits the three places a guitarist reads chords here. With a capo on fret 1, a song
  in F reads in E.
- **Inferred**: the app could also suggest a capo. The search in
  [`fretted.rs`](../../crates/playback/pm-display/src/fretted.rs) already scores how hard each chord is
  to hold, so the best capo is the one whose chords score easiest over the song. Muskey does not do
  this. Tried since, the easiest score alone gives poor advice.

[The decision](../decisions/display.md#a-lane-can-have-a-capo) settles what was left open here: the capo
is a lane's, a ukulele lane has one too, and a file's own chart is read where a capo is on.

## A string and a fret for each note

[The fretboard planned for after v1](../decisions/display.md#after-v1-a-fretboard-a-pitch-track-and-chord-boxes)
needs a string and a fret for each note, and leaves open how they are chosen.

**Verified**, Muskey's way, in
[`Notation.swift`](https://github.com/FuzzyIdeas/Muskey/blob/HEAD/Sources/Notation.swift). Notes that
start at the same sixteenth are placed together. Every way of giving each its own string is tried, and
the lowest cost wins:

| Cost | Weight |
|---|---|
| Distance from the hand's recent place to the average fret | 1 a fret |
| A stretch wider than three frets | 4 for each fret past it |
| Height on the neck | 0.08 a fret |
| A note left with no string | 12 |

Open strings count for none of the first three. The hand's place is a running average: after each
group it moves four tenths of the way to the new frets.

- **Verified**: it never looks ahead. Each group is settled before the next is seen, so a low, near
  choice can force a jump one note later.
- **Inferred**: choosing the cheapest path over a whole phrase would avoid that. It is the method the
  [chord detection](chord-detection.md) already uses for smoothing (Viterbi), with a group's possible
  fingerings in place of a beat's possible chords.
- **Inferred**: free open strings suit a strummed chord, but can break up a melody played high on the
  neck. The weights need measuring on real parts.
- **Inferred**: files that give each string its own channel hold the answer, so they can score any
  method. The decision asks for a measurement on the corpus before the method is settled.
- **Measured since**, in [its own note](fingering.md): looking ahead does better than these costs, and no
  file of the songs at hand gives each string a channel.

## A still page that turns by halves

- **Verified**: the page holds still and a line moves through it. The page is split into a top half and
  a bottom half. When the line enters the bottom half, the top half turns to the next page; when the
  line returns to the top, the bottom half turns. The next lines are always in sight, and the half
  being read never moves.
- **Verified**: every bar on the page is as wide as the next. The width comes from the busy bars: four
  in five get at least 15 points between their closest notes. A line holds at most four bars on a tall
  page and eight on a wide one.
- **Inferred**: this is for a page, not for the
  [scrolling staff](../decisions/display.md#a-lane-of-notes-can-be-drawn-on-a-staff-that-scrolls-sideways),
  where distance is time. It would suit tab first, which needs no spelling, clefs or accidentals. The
  chord sheet already rolls at a steady pace, as the person asked, and should stay so.

## Smaller ideas

- **Guitar and bass written an octave above where they sound** (verified), as their music is printed.
  Built on 2027-01-02: [the
  decision](../decisions/display.md#guitars-and-basses-are-written-an-octave-up-on-the-staff).
- **A run of empty bars as one rest with a count** (verified), on a page. On the scrolling staff it
  would break distance as time (inferred).
- **A struck note that fades** (verified): it flashes as the line touches it, then fades over about a
  second. The light is worked out from the song's time alone, so it is right after a pause or a jump.
  Built on 2027-01-02: [the
  decision](../decisions/display.md#a-struck-note-lights-up-and-fades-back-to-its-color).
- **One painter for the screen and for PDF** (verified): the printed page is the same drawing code on
  white A4. A chord sheet on paper would be the first use here (inferred).

## Not worth taking

- **Its rules for sheet music.** **Verified**: 4/4 only, no triplets, no beams on the staff, a chord
  written with its shortest note's value, and no rests but runs of empty bars. Ours handle each of
  these, and were
  [measured against printed scores](staff-notation-algorithms.md).
- **Its chord detection.** **Verified**: it works on audio, every second beat, and names major and minor
  only. Ours reads the notes and has [15 kinds](../architecture/song.md#chords).
- **Its correction of chords by key.** **Verified**: a chord outside the song's key switches between
  major and minor when the switched one is in the key. **Inferred**, from
  [our measurements](chord-detection.md#results): a wrong quality is 14% of the mistakes on the karaoke
  charts and 6% on the keyboard maker's, so correcting every one would gain at most 3.8 and 0.8 points.
  Smoothing that knows the key could also help with roots a fifth away, 29% of the mistakes in both.
- **Notes from audio.** It matters only if PianoMachine should open recordings, which nothing decides.

## Sources

- Muskey: [repository](https://github.com/FuzzyIdeas/Muskey),
  [`DEVELOPMENT.md`](https://github.com/FuzzyIdeas/Muskey/blob/HEAD/DEVELOPMENT.md); in `Sources/`,
  `Notation.swift` (beats, frets, spelling, files), `NotesPainter.swift` (layout and drawing),
  `NotesWindow.swift` (turning pages), `ChordMarks.swift` (chords) and `NotesPDF.swift`
