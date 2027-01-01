# Chord detection from a song's notes

> A research note: findings, not commitments. See [`README.md`](README.md).

Whether PianoMachine can name the chords of a song from its MIDI notes, how well, and what that
would be good for. A prototype detector,
[`crates/song/pm-song/examples/chords.rs`](../../crates/song/pm-song/examples/chords.rs)
(`task chords DIR=…`), was scored against the chord charts some files in a large karaoke corpus
carry. Each point says whether it was **measured** (2026-12-02, that corpus of about 600,000
MIDI and KAR files), **read**, or **inferred**.

## The question is easier than it sounds

- **Inferred**: from audio, chord recognition has to hear the pitches first; from MIDI they are
  given exactly, with their times, channels and instruments. What is left is naming the harmony:
  deciding which notes belong to the chord, where a chord starts and ends, and which name fits a
  set of pitch classes that several names fit (`Am7` and `C6` hold the same four).
- **Read** (in this repository): `pm-display` already groups notes starting within 30 ms into a
  chord as a set of keys, `pm-suitability` counts polyphony chord by chord, and `pm-song`'s lyrics
  reader recognizes `%`-marked chord symbols among the words and drops them. None of them names a
  chord.

## The ground truth: charts some files carry

- **Measured**: 661 files carry a chart, of 243,248 distinct files (the corpus's 620,834 hold
  377,586 exact copies): 222 in `%`-marked lyric events, 341 as text events, 68 as markers, 30 as
  a lyric stream of chord symbols and nothing else. That is about 40 hours of music where the
  chart and the notes can be compared.
- **Measured**: the spellings vary by the charts' origin; the prototype reads each of these:
  - English: `Bm7`, `F#m7`, `Bb7/Ab`, `Dm7(add11)`, `Asus2`, `no_chord`.
  - Solfège, in `%`-marked lyrics: `SOL`, `LA-` (minor), `FA7+` and `SOL7+` (major seventh),
    `SIb-7`, `LA/DO#`.
  - French text events, padded to a column: `E  min_7th`, `D  Maj_7th    /F#`, `B7/4` (a seventh
    over a suspended fourth), `B5+` (augmented).
- **Measured**: two lookalikes are not charts. Markers `A`, `B`, `C` name a song's sections; an
  unmarked chart of single letters is not believed. And in a lyric stream of chord symbols, a
  trailing `-` joins syllables (`C-`, `G7-`) rather than marking a minor chord; reading it as
  minor scored that file 3% where its roots scored 100%.
- **Measured**: the charts' chords, by time: major 48%, minor 23%, 7 13%, m7 8%, maj7 4%, sus4
  2%, and everything else (6, sus2, dim, aug, m7b5, m6, mMaj7, power chords) 3% together.
- **Measured**: what the prototype does not read yet: two chords in one event (`C-F`, `B7-E7`,
  `Am7/-5 -D7`, about 250 events), stacked extensions (`B7/9/+11/13`) and odd spellings; such an
  event leaves the chord before it in place.
- **Measured**: the charts are aligned with the music. Read a beat early or late, major-minor
  accuracy falls from 73% to about 60%; a bar, to 26%. Only 18 charts read better by 25 points or
  more when moved, 8 of them a bar ahead (a chart that shows the chord coming), and 2 when
  transposed (a chart for a capo or another key). The scores below take every chart as it is
  written; moving the 18 would add one point.
- **Inferred**: a chart is a guitarist's reduction, not the arrangement's harmony. Where a chart
  writes `F#` in B minor, the arrangement often holds the melody's D over the F# bass, which is
  `F#m` or `Bm/F#` by its notes. Part of every disagreement below is the chart's, not the
  detector's.

## The prototype

1. **Windows**: each beat of the tempo map (or each bar, as a variant).
2. **Pitch classes**: every note but the drums', weighted by how long it sounds in the window. The
   bass is the lowest note sounding through at least a quarter of the window.
3. **Scores**: for each root and each of 14 kinds (major, minor, diminished, augmented, sus2,
   sus4, 7, maj7, m7, m7b5, dim7, 6, m6, mMaj7), the cosine similarity of the window's pitch
   classes with the chord's tones, less a prior against rarer kinds, plus 0.1 when the bass is the
   root. A bass that is another chord tone makes it an inversion (`C/E`).
4. **Smoothing**: the best path through the windows (Viterbi), with a fixed cost for each change
   of chord, so one passing beat does not become a chord.

It is one pass over a loaded song, as the parts and the lyrics are, and fast: **measured**,
0.4 s of detection for 41 hours of music, all 661 charted songs together.

Since 2026-12-02 the detector is library code, `pm_song::chords` (`Detector::ARRANGEMENT` is the
main variant below), and the example scores the library's. **Measured** after the move, on the
`packs` folder: the same 78.8% maj-min as before it. The *slash bass* column moved a little,
because a run of beats with one root and kind is now one chord, its bass the one heard longest.

## Results

Accuracy is by time: the chart and the detection are compared every 50 ms where anything pitched
sounds. *Root*: the root alone. *Maj-min*: root, and major or minor, where the chart's chord is one
of the two (sevenths reduced to their triad). *Triad*: root and triad kind. *Sevenths*: the full
kind. *Slash bass*: the written bass, where the chart writes one.

**Measured**, the whole corpus:

| Variant | Root | Maj-min | Triad | Sevenths | Slash bass | Median file, maj-min |
|---|---|---|---|---|---|---|
| Beat windows | 68.8% | 66.3% | 64.8% | 53.6% | 59.5% | 70.0% |
| + bass | 72.3% | 67.4% | 66.1% | 54.1% | 60.9% | 71.1% |
| + smoothing (**the main variant**) | **76.0%** | **73.1%** | **71.5%** | **59.3%** | 60.1% | 79.8% |
| + smoothing, melody guessed and left out | 75.6% | 72.7% | 71.1% | 59.2% | 58.0% | 79.3% |
| + smoothing, major and minor only | 74.8% | 74.8% | 72.2% | 55.7% | 53.9% | 82.0% |
| Beat windows, major and minor only | 69.6% | 69.2% | 66.7% | 52.2% | 52.3% | 74.4% |
| Bar windows, + bass | 69.2% | 63.9% | 62.5% | 50.5% | 50.0% | 68.2% |

- **Measured**, by where the chart was found (the main variant, maj-min): text events 77%, lyric
  streams 73%, `%`-marked lyrics 71%, markers 54%. Some marker streams are likely not charts at
  all. Across files: 324 of 661 score 80% or more, 30 under 20%.

- **Measured**: smoothing is worth more than anything else tried (6 points of maj-min); bar
  windows are worse than beat windows (a bar often holds two chords); the bass bonus helps the
  root; leaving out a guessed melody channel changed nothing.
- **Measured**: the cost of a change, swept with the main variant, maj-min: 69.7% at 0.04, 70.9%
  at 0.08, 72.3% at 0.15, **73.1% at 0.25**, 72.4% at 0.4, 69.4% at 0.6. 0.25 was chosen on one
  folder (`packs`, 328 charts, 78.8% there). On the 359 charts outside it, which never saw it,
  0.25 is still the best of the sweep (68.4%; 64.6% at 0.04, 65.6% at 0.6). They score lower
  overall because more of them are markers and marked lyrics, the sources that agree least.
- **Measured**: of the main variant's maj-min mistakes, 14% have the right root and the wrong
  quality, 27% name the chart chord's relative or a mediant (two tones shared, `Am` for `C`), 29%
  a chord a fifth away (`G` or `F` for `C`), and 30% anything else.
- **Measured**: a vocabulary of major and minor alone scores best on the maj-min measure (74.8%,
  82% for the median file), and loses the sevenths.

## Against charts from a keyboard maker

**Measured** (2027-01-01), over 5,249 files of a collection of Yamaha style song files that carry a
chart as XF chord events (a maker's own meta event, `FF 7F`, with root, kind and bass), about 256
hours. The main variant:

| Root | Maj-min | Triad | Sevenths | Slash bass | Median file, maj-min |
|---|---|---|---|---|---|
| 86.1% | 86.0% | 85.4% | 80.3% | 60.5% | 90.3% |

- **Measured**: 0.25 is still the best cost of a change (0.4 does as well), bar windows are still
  worse (75.7%), and major and minor alone score 84.9%.
- **Measured**: of the maj-min mistakes, 6% have the wrong quality, 36% name the relative or a
  mediant, 29% a chord a fifth away, 29% anything else. 84 charts fit best transposed, so are
  likely wrong themselves.
- **Inferred**: these are better charts than the karaoke corpus's, which explains most of the
  gain; the detector is the same. Some hold kinds a keyboard's own chord recognizer writes (a root
  and its fifth or octave), so part of them may be made by a machine from the same notes, and the
  true figure for a person's chart may be lower.

## How sure the detector is

Whether a song's detected chords are right can be told, roughly, with no chart.

**Measured** (2027-01-01), over 5,235 of those files: how well each signal orders songs by how
right their chords are (Spearman's rank correlation with the maj-min score).

| Signal | Correlation |
|---|---|
| Mean probability of the chosen root and triad (sharpness 12) | **0.71** |
| Margin between the best chord and the next | 0.57 |
| How well the notes fit the chosen chord | 0.42 |
| Chord changes a minute | -0.34 |
| Share of chords in the song's key | 0.25 |
| Bass on the root | 0.25 |
| Distinct notes sounding | 0.18 |

- **Measured**: all of them together do no better than the first alone (0.69), so it is the score.
- **Measured**: a sharpness of 16 orders songs as well (0.72) and 8 worse (0.65). At 12 the mean
  score is 88%, near the 86% that are right, so the number can be read as a percentage.

**Measured**, by the song's score:

| Score | Songs | Median right | Under 70% right |
|---|---|---|---|
| under 75 | 445 | 67% | 58% |
| 75 to 79 | 350 | 78% | 22% |
| 80 to 84 | 582 | 84% | 9% |
| 85 to 89 | 985 | 88% | 3% |
| 90 to 94 | 1,675 | 92% | 1% |
| 95 and over | 1,198 | 95% | 4% |

The bands *poor* (under 75), *fair* and *good* (85 and over) come from this table.

- **Measured**, chord by chord: those given 50 to 59% are right 54% of the time, 60s 62%, 70s 73%,
  80s 83%, 90 and over 93%. Under 60% a chord is marked as a guess.
- **Measured** on four karaoke files outside the collection: 50% right at a score of 76, 72% at 81,
  83% at 75, 100% at 93. The score was made on one collection, and four files say little about
  others.

## Per part

The app shows detected chords over a part's roll (decided:
[the screen](../decisions/display.md#chords-can-be-shown-on-the-piano-rolls-from-the-chart-or-detected-per-part)),
so each part is detected from its own notes, the main variant otherwise. `CHORDS_PARTS=1 task
chords DIR=…` scores every part `Parts::automatic` makes against the chart, at the moments the
part sounds: how much of that time it names a chord (*named*), and how often that name agrees with
the chart. A part that plays one note at a time must not be named; five ways of telling the beats
that hold a chord were compared.

**Measured**, the `packs` folder (328 charts, 3,190 parts, 19 hours), maj-min on the named
moments:

| Gate | Every part: named / maj-min | Tune (guessed): named | Part naming longest: maj-min |
|---|---|---|---|
| **3 pitch classes at one moment** (the app's) | 39.7% / **73.6%** | **0.1%** | 77.7% |
| the same, major and minor only | 39.4% / 76.8% | 0.1% | 79.6% |
| 2 pitch classes at one moment | 61.3% / 58.0% | 13.3% | 72.2% |
| 3 distinct pitch classes in the beat | 51.5% / 62.7% | 17.6% | 75.3% |
| any note | 100% / 49.0% | 100% | 60.9% |

The app's gate, by the parts' General MIDI family:

| Family | Parts | Naming any | Named | Root | Maj-min | Sevenths |
|---|---|---|---|---|---|---|
| guitar | 627 | 76% | 66% | 80.1% | 77.0% | 63.7% |
| ensemble (strings, choir) | 484 | 74% | 51% | 68.8% | 67.2% | 54.6% |
| piano | 377 | 64% | 52% | 73.2% | 71.3% | 57.6% |
| synth pad | 108 | 79% | 72% | 80.4% | 80.4% | 67.4% |
| organ | 201 | 54% | 43% | 76.7% | 76.9% | 63.6% |
| brass | 306 | 32% | 15% | 68.9% | 68.0% | 59.3% |
| strings (solo) | 104 | 40% | 23% | 70.2% | 56.4% | 44.2% |
| bass | 346 | 5% | 1.4% | 75.0% | 64.3% | 62.8% |
| reed | 256 | 16% | 2.0% | 57.9% | 56.0% | 49.0% |
| pipe | 112 | 13% | 4.6% | 59.8% | 59.3% | 49.7% |

- **Measured**: requiring three pitch classes *at one moment* is what keeps a line unnamed. The
  guessed tune is named 0.1% of the time it sounds, basses 1.4%, reeds 2%. Three distinct in the
  beat, whenever they sound, names a sixth of the tune (a run of eighths or sixteenths) and is
  worse on every family; two at one moment names a bass or a tune wherever two notes overlap.
- **Measured**: the parts that play chords agree about as well as the whole arrangement does:
  guitars 77%, pads 80%, organs 77%, pianos 71%, ensembles 67%. The part that names chords longest
  in each file, what a roll holding every part would show, agrees 77.7%; the whole arrangement, on
  the same moments, 81.6%. A part sees less of the harmony than the arrangement (the bass is often
  another part), and loses about four points for it.
- **Measured**: half the moments a part sounds are named (39.7% over every part, 66% for guitars):
  the rest is a part playing single notes or two at a time, an arpeggio whose notes do not overlap,
  or a rest. A guitar strummed in a MIDI file overlaps its notes; a picked one often does not.
- **Measured**: major and minor alone add 3 points of maj-min per part, as over the arrangement,
  and lose 2 of sevenths.
- **Measured**: detecting every part with the app's gate took 0.86 s for the 19 hours: under 3 ms
  a song.
- **Inferred**: a solo strings part names little and agrees least (56%): a section written as
  several parts plays its chord across them, and each part alone holds two notes.

**Measured**, the whole corpus (661 charts, 6,251 parts; 47 minutes, almost all of it reading
files): the same order, a few points lower, as the main variant is outside `packs`. With the app's
gate, every part 36.2% named and 68.6% maj-min; guitars 59% named, 73.7%; organs 72.0%; pads
74.7%; pianos 65.9%; ensembles 63.0%; the guessed tune 0.2% named, basses 1.0%. The part naming
longest agrees 72.6%, the whole arrangement on the same moments 77.9%. The other gates keep their
places: three distinct in the beat 58.1% maj-min and the tune 15% named; two at one moment 53.2%
and 13%; any note 45.0%. Major and minor alone: 71.8% over every part. Detecting every part took
2 s for the 661 songs. The whole arrangement's main variant still scores 73.1% maj-min, as before
the detector moved.

### A whole-part gate, beside the beat-by-beat one

The beat gate asks of each beat alone whether it holds a chord, so a comped part loses its name
wherever it thins out: a nylon guitar comping "Baby Can I Hold You" through a package of 1,196
songs went nameless for stretches of one to nine seconds, several times a verse, wherever it
dropped to two-note double stops. The part is plainly playing chords either side of those bars,
and a player reading the column loses the name just where the music does not change.

**Tried**: a gate decided once per part, beside the beat's. Where at least a share of the beats a
part sounds in hold three pitch classes at one moment, every beat it sounds in is named; otherwise
the part is named exactly as the beat gate names it. The part gate only adds, so no part that
names a chord today loses one.

**Measured** on the 1,196 files of one package, against the whole arrangement's detection rather
than a chart (only two of those files carry one), at the moments each part sounds:

| Gate | Part naming longest: named | root | maj-min | Bass parts named | Reed parts named |
|---|---|---|---|---|---|
| 3 together a beat (was the app's) | 87.3% | 84.3% | 81.0% | 1.0% | 3.5% |
| and the part over 20% of its beats | 96.6% | 80.7% | 76.0% | 1.2% | 4.0% |
| **over 33%** | 95.2% | 81.5% | 77.1% | 1.1% | 3.9% |
| **over 50%** (the app's) | 93.6% | 82.3% | 78.2% | 1.1% | 3.7% |
| **over 66%** | 92.0% | 82.9% | 78.9% | 1.0% | 3.7% |

- **Measured**: the beats a part gate adds are thin ones, and they agree with the arrangement much
  less than the rest: 40% at a half or two thirds, 34% at a third, 29% at a fifth. Half is where
  the coverage stops being bought with name quality.
- **Measured**: lines stay lines. Basses go from 1.0% of their sounding time named to 1.1%, reeds
  3.5% to 3.7%, pipes 3.8% to 4.2%: a part that plays one note at a time never holds three pitch
  classes in half its beats.
- **Measured** on the song that prompted it, beat by beat against the arrangement: the four-beat
  gap in the first verse is named D, which is what the arrangement names there; of the thirteen
  beats of the long gap in the bridge, ten agree and three do not.
- **Note**: the arrangement's detection is a weaker truth than a chart, and a part is expected to
  disagree with it (the bass is usually another part); the research above puts that at about four
  points. The numbers here compare gates, not detectors.
- Since [decided](../decisions/display.md#chords-can-be-shown-on-the-piano-rolls-from-the-chart-or-detected-per-part)
  at half, and done.

## What it could be used for

- **Inferred**: about three beats in four agree with a human chart on root and major or minor,
  four in five for the median song. That is enough for anything that summarizes a song, not yet
  for anything that judges a player beat by beat:
  - **Showing chord symbols** over the roll or the words, marked as detected, with the
    major-minor vocabulary (it scores best and reads easiest). Chord players (guitar, ukulele,
    an accompanying pianist) would read along. Since
    [decided](../decisions/display.md#chords-can-be-shown-on-the-piano-rolls-from-the-chart-or-detected-per-part)
    for the rolls, per part and with the whole vocabulary, and done.
  - **A chord-complexity score** for suitability and the catalog: distinct chords, changes per
    minute, sevenths and rarer kinds. Aggregates forgive the mistakes of single beats.
  - **Key detection** and the spelling of chords in it (`F#` or `Gb`), which the prototype does
    not attempt.
- **Inferred**: a file's own chart is better than any detection, and it is aligned with the
  music. The app could keep the `%`-marked symbols the lyrics reader drops (since
  [decided](../decisions/display.md#a-files-own-chord-marks-are-kept-and-can-be-shown-over-the-lyrics) and done),
  and read text and marker charts as the prototype does.
- **Inferred**: judging a played chord does not need its name: the keys a part holds at a beat are
  in the song already. A detected name is for showing, not for scoring.

## Not tried

- A melody channel found the way `pm-suitability` finds it, rather than the prototype's guess.
- Reading XF chord events as the song's own chart, as the app reads text charts.
- Key-aware smoothing: transitions weighted by the key (a V to I more likely than a change to a
  chord outside the key), which should cut the mistakes a fifth away.
- Detecting over the parts on one roll together, rather than the part that names chords longest.
- Counting an arpeggio's notes as sounding together (a picked guitar, an Alberti bass), so a part
  that breaks its chords is named.
- Anything beyond 14 kinds: ninths, elevenths and thirteenths are read from charts as their
  seventh chords and never detected.
