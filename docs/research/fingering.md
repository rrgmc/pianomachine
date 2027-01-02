# Choosing a string and a fret for each note

> A research note: findings, not commitments. See [`README.md`](README.md).

[The fretboard planned for after v1](../decisions/display.md#after-v1-a-fretboard-a-pitch-track-and-chord-boxes)
needs a string and a fret for each note of a guitar or bass part, and one pitch has up to five places
on a guitar. This note compares four ways of choosing them. The prototype is
[`crates/song/pm-pkg/examples/fingering.rs`](../../crates/song/pm-pkg/examples/fingering.rs)
(`task fingering SONGS=…`).

Each point says whether it was **measured** (2027-01-02, on two curated song packages of 1,383 songs)
or **inferred**. No guitarist has judged the results.

## The answer

**Choose over the whole part at once, rather than note by note** (measured): it finds more of the right
strings than any other way tried, asks less of the hand, and takes 14 ms for the slowest part. The
numbers rest on a stand-in for real fingerings, so [the large corpus](#to-run-on-the-large-corpus) should
be measured before the method is settled.

## No file held the real answer

- **Measured**: the decision hoped for files that give each string a channel of its own, as tab software
  writes them. None of the 1,383 songs has such a guitar.
- **The stand-in**: 11,067 chords of five or six notes can be held in one way only. The tool gives each
  method part of such a chord and counts the notes put on the right string. 155 parts of 139 songs have
  eight such chords or more, and each part counts once.
- **Inferred**: this favors what strummed chords need. It says little about melodies and solos, and
  nothing about basses.

## The methods

| Method | How it chooses |
|---|---|
| Lowest frets | The lowest frets for each group of notes, whatever came before |
| Running hand | [The costs Muskey uses](muskey.md#a-string-and-a-fret-for-each-note), against a running average of the hand's place |
| Our costs, by step | The costs below, each group settled before the next is seen |
| Our costs, ahead | The same costs, the cheapest path over the whole part (Viterbi) |

Notes that start within 35 ms are one group. Our costs count a hand that covers four frets, and weigh:

- each fret it moves, more when there is little time
- its height on the neck, a stretch to a fifth fret, and the number of fingers
- an open string while the hand is past the fourth fret
- a string taken from a note that still sounds
- a silent string between two that sound

What no hand can hold is never chosen: past five frets, or more than four fingers with one allowed to
lie across the lowest fret. Notes are left out instead, as few as can be.

## What was measured

Notes of the hidden chords on the right string:

| Method | Three of its notes | Picked, cut short | Picked, ringing |
|---|---|---|---|
| Lowest frets | 63.7% | 59.5% | 59.5% |
| Running hand | 70.5% | 67.8% | 67.8% |
| Our costs, by step | 72.5% | 68.7% | 68.4% |
| **Our costs, ahead** | **76.1%** | **72.1%** | **78.8%** |

Looking ahead leads every other method in every column, and each lead's 95% interval, drawn over the
songs, is above zero. The narrowest is over the same costs by step, picked and cut short: 3.5 points,
from 0.5 to 6.4.

What the hand has to do, over 2,409 guitar parts:

| Method | Frets traveled a minute | Rushed jumps a minute | Groups no hand can hold | Notes cut off, for 100 groups | Notes left out |
|---|---|---|---|---|---|
| Lowest frets | 70.8 | 3.18 | 2.75% | 4.97 | 1.17% |
| Running hand | 27.0 | 0.64 | 1.36% | 3.15 | 1.17% |
| Our costs, by step | 19.6 | 0.37 | 0 | 1.80 | 1.72% |
| **Our costs, ahead** | 21.0 | **0.31** | 0 | **0.90** | 1.72% |

- A rushed jump is three frets or more in under a fifth of a second. A note is cut off when its string is
  taken while it sounds.
- Looking ahead travels slightly more than going by step: it pays that to let notes ring and to stay off
  the high frets (6.5% of notes past the twelfth, against 10.0%).
- This table is weaker evidence than the first, as our costs weigh much the same things as it counts.
- On 1,481 bass parts, looking ahead travels 6.5 frets a minute, against 9.2 for the running hand and 20.7
  for the lowest frets.

## What else was found

- **Measured**: tuning the costs did not help. Tuned on the even-numbered songs, they gained 2.3 points
  there and lost 1.4 on the others, so the first guesses were kept. The tool does not tune.
- **Measured**: a power chord on G came out as `3-x-0-0`, where a guitarist plays `3-5-5`. The cost of a
  skipped string was added for it, and moved no score by more than 0.3 points.
- **Measured**: 194 guitar parts (8%) and 440 bass parts (30%) go below the lowest string. 89 of the
  guitar parts go no lower than D or E flat, which is a dropped low string or a guitar tuned down. 413 of
  the bass parts fit a fifth string, tuned to B. The tool gives those basses five strings and leaves the
  guitars' low notes out. A fretboard needs a tuning for each part, set or worked out.
- **Measured**: 14% of guitar chords of four notes or more cannot be held whole.
- **Inferred**: many of those were played on a keyboard, so a fretboard has to say when it leaves a note
  out.

## To run on the large corpus

[The chord detection](chord-detection.md) was measured on a corpus of about 600,000 files, which was not at
hand here.

```text
task fingering SONGS=<the corpus folder>
```

It searches every file for guitars with a channel for each string and lists them, and measures the rest
on 3,000 files spread over the folder (`FINGERING_SAMPLE` changes that). It has only been tried on a
small made-up folder, so how long the corpus takes is not known.

Questions for that run:

- Are there files with a channel for each string, and are they real guitars? The search goes by each
  channel's range and by its playing one note at a time, so look at the files it lists.
- With such files, how often does each method find the string really played, in melodies and on basses
  too? The tool does not score this yet.
- Do the costs still hold, or does a larger set allow tuning them?
- How often is a guitar tuned down, and can the tuning be told from the notes?
