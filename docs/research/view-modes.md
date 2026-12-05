# View modes: how other apps draw a part

> A research note: findings, not commitments. See [`README.md`](README.md).

What learning apps and rhythm games draw besides falling notes over a keyboard, and which of those
could be another view in a column (see
[the decision](../decisions/display.md#the-places-parts-fall-on-are-columns-a-piano-roll-is-what-one-shows)).
Studied 2026-12-02 from the apps' help pages, App Store screenshots and Wikipedia; nothing was
installed or played. **Decided since**: a fretboard, a pitch track and chord boxes come after v1
([the decision](../decisions/display.md#after-v1-a-fretboard-a-pitch-track-and-chord-boxes)).

**Verified** means seen in a screenshot or stated in the app's own help; **inferred** is my reading
of what it would take in PianoMachine.

## What the apps draw

| View | Who draws it | For |
|---|---|---|
| Falling notes and sheet music together | Synthesia (paid Learning Pack), flowkey, Simply Piano | keys |
| Finger numbers on the falling notes | Synthesia | keys |
| A note highway in perspective, lanes per string or fret button | Rocksmith (a real fretboard, numbered frets, colored strings), Guitar Hero, Clone Hero, Frets on Fire, YARG | guitar, bass |
| A tab lane: strings drawn across, fret numbers moving toward a hit line | Yousician | guitar, bass, ukulele |
| A fretboard drawn still, lighting the notes sounding | Guitar Pro (under the tab) | guitar, bass |
| Strings drawn upright, notes falling onto them | Chordify's player | guitar, ukulele |
| Tablature, with or without the staff, scrolling with a playhead | Songsterr, Guitar Pro; Yousician offers five: tab, tab and notes, notes, staff, staff and tab | guitar, bass, drums |
| Chord boxes (finger diagrams) for the chords coming | Yousician, Rocksmith+ (a "noteway" orientation or the chord book's), Chordify, Guitar Pro | guitar, bass, ukulele |
| A chord grid or chord sheet: names in bars, or over the lyrics | Chordify, Moises, Songsterr's chords view | any chord player |
| A pitch lane: bars at each note's pitch over time, the lyrics under, the singer's own pitch drawn over them | UltraStar Deluxe, SingStar, Performous (pitch as a wave), Trala for violin | voice, violin, anything without fixed pitches |
| A fingering chart for the note sounding | fingering-chart apps (woodwinds, brass), Tonestro's notation colored by pitch | winds, brass |
| Drum lanes, cymbals told from toms by shape; the kick a bar across them all | Rock Band 3 Pro Drums, Clone Hero, YARG | drums |
| A pad grid lighting the pad to hit | Melodics | pads, drums |
| A keyboard highway: a section of keys in perspective, shifting along the range | Rock Band 3 Pro Keys, YARG | keys |
| The whole arrangement scrolling sideways, a colored bar per note, no keyboard | Music Animation Machine (Stephen Malinowski) | watching, not playing |
| A loop region shaded over the notes; a split screen for two players | Synthesia; Perfect Piano | practice |

Rocksmith also shows where the fretting hand should sit for the passage, moving it along the neck
(verified, Wikipedia). Rocksmith+ pulses a chord when all its notes are played (verified, Ubisoft).

## What each would take here

- **A still fretboard lighting the notes sounding** (inferred, the cheapest): a part's notes need a
  string and fret each. One pitch has up to five places on a guitar, so a choice is needed; the
  usual one keeps the hand in one position as long as it can. Files written from tab software often
  give a channel per string, which would settle it outright where it applies (not measured in the
  corpus). The same view serves bass and ukulele with another tuning.
- **A tab lane or note highway** (inferred): the same strings and frets, drawn moving. The tab lane
  is flat and reads like the piano roll turned sideways; the perspective highway needs 3D-looking
  drawing for no information the flat one lacks.
- **Chord boxes** (inferred): the chord detection already names chords per part
  ([the research](chord-detection.md)); a box is one shape per chord name, from a table, for guitar,
  ukulele and bass. The guitar parts are the ones best named (66% of their sounding moments).
- **A pitch lane for the sung line** (inferred, close to what exists): the sung line is already
  marked and the lyrics already drawn. Bars at pitch, syllables under them, with no microphone, is
  a guide for singers, and for violin, trombone or fretless bass, where keys mean nothing.
- **A fingering chart for winds and brass** (inferred): a drawing per note per instrument, from a
  table; the chart beside the column, showing the note sounding and the next.
- **Sheet music** (inferred, the most work): quantizing a MIDI file's timing into note values,
  then engraving it. Synthesia sells it separately because people asked for it so often; it is the
  view the apps for beginners lead with.
- **Drum lanes** already exist; Rock Band's convention would add the kick as a bar across the lanes
  and cymbals in another shape.
- **The whole-arrangement view** (inferred): the parts list's timeline already shows the song; a
  sideways scroll of every part, colored, would be a watching mode rather than a playing one.

## Screenshots

Not kept in the repository (they are the apps' own). The pictures studied are linked from the
App Store pages and Wikipedia articles above; a gallery of them is a local file, not committed.

## Sources

- Synthesia: [enabling sheet music](https://synthesia.app/support/Guide/DisplaySheetMusic)
- Yousician: [song screen](https://support.yousician.com/hc/en-us/articles/4419297148817-Song-screen),
  [reading tablature](https://support.yousician.com/hc/en-us/articles/206932099-How-to-read-guitar-tablature)
- Rocksmith: [Wikipedia](https://en.wikipedia.org/wiki/Rocksmith),
  [chord charts](https://www.ubisoft.com/en-gb/game/rocksmith/plus/news-updates/6qfPe1LGEymsFyO5KbiYRJ/how-to-read-and-practice-guitar-chord-charts),
  [bass chord charts](https://www.ubisoft.com/en-ca/game/rocksmith/plus/news-updates/37P255QRlxXvNJN09l2asc/rocksmith-dev-diary-may-2022-bass-chord-charts)
- Clone Hero: [video game drums](https://wiki.clonehero.net/books/guitars-drums-controllers/page/video-game-drums)
- YARG: [GitHub](https://github.com/YARC-Official/YARG), [v0.13.0 (Pro Keys)](https://newreleases.io/project/github/YARC-Official/YARG/release/v0.13.0)
- UltraStar and Performous: [Wikipedia](https://en.wikipedia.org/wiki/UltraStar),
  [Performous](https://github.com/performous/performous)
- Chordify: [Hooktheory's review](https://www.hooktheory.com/blog/chordify-alternatives/)
- Melodics: [how it works](https://melodics.com/how-it-works)
- Music Animation Machine: [musanim.com](https://www.musanim.com/),
  [Stephen Malinowski](https://en.wikipedia.org/wiki/Stephen_Malinowski)
- Songsterr, Guitar Pro, Moises, Tonestro, Trala, Perfect Piano: their App Store pages' screenshots
