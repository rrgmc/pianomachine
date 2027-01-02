# Songs: the timeline and parts

> Part of the [architecture notes](../ARCHITECTURE.md). Product decisions live in
> [`docs/decisions/`](../decisions/); this file says how the thing is built.

## `pm-song`: a MIDI file into a timeline

`Song::load` and `Song::from_bytes` read a Standard MIDI File (`.mid`, `.kar`) with `midly` into two
views of the same file, both in **microseconds from the start**:

- **`Song::events`**: every channel message, merged across tracks and sorted. This is what the
  sequencer sends to the synthesizer.
- **`Song::notes`**: note-on and note-off pairs, sorted by start. This is what the display draws.

**Ticks are converted once, at load, through the file's tempo map**, so nothing downstream knows
about ticks or tempo. Every event and note keeps the track it came from, which selectors need.
Events that come after `MAX_SILENCE_US` of nothing are dropped as debris of a damaged track
rather than music, and counted in `discarded_events`, so one bad tail cannot stretch a song to hours.

**Drum parts come from the file, not only channel 10.** Roland GS's "Use for Rhythm Part" SysEx
(`drum_part_change`), and GS Reset or GM System On putting the parts back, become events of their
own in `Song::events`, with the command `DRUM_PART` (`0xF0`, not a channel status): the channel,
and the drum map (1 or 2) or 0 for melodic. Only changes are kept, so the common GS Reset at the
start of a file leaves nothing. At one tick they sort after note-offs and before the other
messages, so the bank and program after them find the channel's kind set. `Song::drum_channels`
(a bit per channel, worked out from the events at each call) says which channels are drums: what a
channel is for most of its notes. Each `Note` carries `drums` from it, which the display, the
parts, the key ranges and transpose read instead of the channel; code that has only events asks
`Song::is_drums` or `is_drums(mask, channel)`.

**The tempo map is kept too** (`Song::tempo_map`, module `tempo`): the tempo changes and time
signatures in microseconds, and every beat up to the end of the song (`Beat`: time, bar, place in
the bar, beats in the bar), worked out at load. A beat is the signature's lower note (an eighth in
6/8); a file with no signature is 4/4, one timed in SMPTE frames counts 4/4 at 120 bpm, and a
signature that changes mid-bar starts a new bar. The sequencer walks `beats` for the metronome, and
`count_in_at` gives the bar a count-in into a position plays: its beats and the length of one.
Key signatures are kept beside them (`TempoMap::key_signatures`, `KeySignature`: time, sharps or
flats held to −7..=7, minor), one per time, the last in track order winning; a file with none has
an empty list, so `Song::key_at` (the last at or before a time, else the first) says `None` and a
caller can tell a written key from a guessed one.

**A loop's ends** (module `looping`): `Song::loop_start` and `loop_end` put a mark on the counted beats
(`TempoMap::is_counted`), by [the
rules](../decisions/playback.md#a-loops-ends-land-on-the-beat), and work from the notes at each press,
with nothing kept. `Song::beats_match` takes each note's place in its beat as an angle, with the beat
parted in 1, 2, 3, 4 and 6, and asks whether one of the five mean vectors is at least 0.3 long; it takes
0.6 ms on the longest song measured. The songs measured have nearly all under 0.15 or over 0.45. A count
of notes near a sixteenth, tried first, took swung songs for mismatched. Past the last beat B is the
song's end, as the player stops there and would never reach a later one.

**A key can be estimated from notes** (`estimate_key`, module `key_estimate`), for a song that
writes none: Krumhansl–Schmuckler, each note's pitch class weighted by how long it sounds,
correlated (Pearson) with the Krumhansl–Kessler profiles of the 24 major and minor keys. It gives
a `KeySignature` at time 0, a minor key with its relative major's sharps or flats, written with
five flats to six sharps as `transposed` writes them; `None` with no notes or a histogram that
does not vary. Measured with `task keys` over 5,000 files sampled across the local corpus
(2026-12-13), the estimate over every melodic note:

- 64% of the files read write a key signature; 6% of those change key. Two in three of the
  written ones are C major (2,143 of 3,179), most of them a sequencer's default rather than the
  key: the estimate agrees with only a quarter of them.
- Where a file writes a key other than C major (1,036 files), the estimate has the same signature
  in 74%, the same key and mode in 59%, and is a fifth away in 13% (the usual confusion of a key
  with its dominant or subdominant). Of the 93 written minor, 68% get the same signature.
- KAR files that write a key in their words (`B=#####`, which `sm-lyrics` strips from the first
  line) are too rare to read for it: about 2 in 20,000 files, one of them writing two keys. And
  `sm-lyrics` only finds where such an annotation ends, not which key it names, so the staff does
  not read them.

So the staff lane reads a song whose every key signature is C major, not flagged minor, as writing
none, and takes the estimate (`pm-display`'s `staff_roll::key_written`; [the
decision](../decisions/display.md#a-lane-of-notes-can-be-drawn-on-a-staff-that-scrolls-sideways)).

**The words are read too** (`Song::lyrics`, module `lyrics`): lines of timed syllables
(`LyricLine`, `Syllable`, in microseconds), copied and much reduced from KaraokeMachine's
`km-song`. The conventions are tried in KM's order: Soft Karaoke (a `@KMIDI KARAOKE FILE` text
event; the other text events of the track named `Words`, else of the one with the most, `@` lines
left out), then lyric meta events, then text events on a track named `Words`, `Lyrics` or the like.
Events of more than one track whose later tracks repeat an earlier one (a quarter of their
syllables with the same letters on the same tick) are read by `once_per_singer`, KaraokeMachine's:
the track with the most letters is kept whole, and the others, fullest first, add only the lines
(their own breaks) that overlap no line kept, each opening a line in a marked file.
`\` and `/` (or a carriage return or newline) at either end of a syllable start a line; a page is
only a line here, since two lines are drawn at a time. A file with no marks is cut at pauses of
1.2 s and at about 40 characters, at a word; a marked line past 64 characters is cut at a word.
A syllable runs to the next; the last of a line is held at most a second, never past the next
line, and an empty event ends the syllable before it. The text is decoded once per file (module
`lyrics::encoding`, KM's `TextDecoder` cut down, on `encoding_rs` and `chardetng` at KM's
versions): in the encoding the caller declares (`Song::from_bytes_with_lyrics`, whose
`LyricsHints` `pm_pkg::prepare` fills from the entry's `lyrics_encoding` and `language`), else
UTF-8 when all the file's text bytes are, else `chardetng`'s guess when it decodes to letters
mostly outside the Latin blocks (`reads_as_another_script`; a single-byte guess needs 8 such
letters) or, for a language in `LATIN_LANGUAGES` (Central European, Turkish, Baltic; the BCP 47
primary subtag), when `chardetng` hinted with that language's country domain names one of its
encodings, else, for a file that names no language, the Central European, Turkish or Baltic
encoding whose reading fits one language's letters (`latin_family`, over `LATIN_LETTERS`: at
least 8 letters, at most one error in 20, and Windows-1252, read against the Western letters,
erring by 4 more or a tenth of the letters, whichever is more; an error is a letter the language
does not write, a capital after a small letter, or, counting 2, a non-letter between two
letters; runs of one character are skipped), else Windows-1252; where
that is a single-byte encoding, a file that is EUC-KR pairs (`mostly_strict_euc_kr`, one broken
pair in 50 allowed) decoding to Hangul, or clean Shift-JIS decoding to kana, at least 8 letters, is
read as that instead (`korean_or_japanese`). `is_known_encoding` is the label check the manifest
uses.

KM's clean-ups are copied into submodules of `lyrics`, with KM's reasoning in their comments, and
applied as the words are read. `annotations`: the file's `Dialect` is measured once over the events
its convention reads (`<` opening lines and `%` chord events, from 16 events; harmonica tabs stacked
over a word); a key annotation (`B=#####`) before the first word goes, chord events go, tabs come
off each event, and a track of tabs beside the words is left out. The chord events are kept
apart, as `Song::chord_marks` (`ChordMark { time_us, symbol }`, the symbol as written without its
`%`): `chord_marks` reads every lyric and text stream (track and kind), not the words' alone, and
keeps the one with the most `%` events, at least `MIN_CHORD_MARKS` (8) at as many ticks and half
of them no longer than `MAX_CHORD_SYMBOL_CHARS` (12). Space marks are not read in them; nothing
transposes them. `spacing`: `_` between letters is
a space and before the end a canceled one; a file that spaces every syllable (95%, short
fragments) or, unmarked, none, gets `SYLLABLE_DIVIDER` (U+2006) between its syllables, which
`pm-display` draws as a space where its font lacks it (`pm-ui`'s `Text::stand_in`). `redact`: contact details are masked with an
em dash per syllable, times untouched. `notices`: after the lines are formed, a line that is only a
legal notice, or only masked contact details, is dropped; then `looks_like_a_banner` lines (credits,
labels, ornaments, telephone numbers, or any line that had contact details masked) are dropped from
each end, at most 8 per end. `recase`: last, KM's `recase_shouted`: words with at least 20
capitals, a run of 5 letters (a chord chart has none) and under 8% of their cased letters
lowercase have each line whose capitals outnumber its lowercase letters lowercased with its first
letter a capital, per syllable.
`lyric_line_at(now)` is the line
to draw as the current one: the first that has not ended. The `survey` example counts files with
lyrics, and lists them with `SURVEY_LYRICS` set.

**Each note carries its `Bend`** (the `bend` module): how its channel's pitch bend moves it while
it sounds, as up to `Bend::POINTS` (4) `BendPoint`s (`at_us` after the note's start, `cents` from
its key) joined by straight lines, or `Bend::NONE`. `bend_notes` runs at load and again after
`Fix::RecenterBend`: it follows each channel's bend through the song in cents, the wheel read
through the channel's bend range (registered parameter 0 set by data entry, CC 6 and 38; 200
cents until set; Reset All Controllers recenters it), takes the bend in force at the note's start
(a bend at its own tick counts, as bends sort before the tick's note-ons) and each change while it
sounds, and keeps a curve only for a note that bends `Bend::SHOWN_CENTS` (50) or more. Each
message is a held step; a drift of under 15 cents from the step before is that step; the curve is
cut to where the pitch leaves the key (10 cents) and comes back, and simplified, keeping the point
farthest off the line until none is 15 cents off it or four are kept. `cents_at` reads it at a
moment, `widest_cents` its farthest, and `keys(key)` the `BentKey` stretches it spends nearer
another key than the one struck: the curve cut where the pitch passes halfway between two keys
(interpolated along it), each stretch the key nearest, the struck key's and those of no length
left out. Drum notes never bend. A `Note` is copied with its bend, so every view the notes go
through has it.

`melodic_key_range` gives the lowest and highest key outside the drum parts, which the screen fits
its keyboard to. `notes_between` gives the notes sounding in a window, with their index, so the
screen can look up each note's part.

## Chords

`pm_song::chords` names chords from a song's notes, with the method of
[the research note](../research/chord-detection.md): beat windows, duration-weighted pitch
classes, cosine templates over 15 kinds with priors, a bonus for a bass on the root, and Viterbi
smoothing at 0.25 a change. A `Detector` holds the choices the research compared (windows, bass,
cost of a change, major and minor only), a `Gate` for which windows hold a chord, and how many
silent windows keep the chord before them. `Detector::ARRANGEMENT` is the research's main variant
over every note; `Detector::PART` names a window of one part where three distinct pitch classes
sound at one moment, and every window of a part that does that in at least half the windows it
sounds in (`Gate::Chordal { together: 3, percent: 50 }`, decided once per group over all its
windows, before any window is scored). It keeps the chord through windows whose notes are all its
tones and through a rest of up to four beats that the part's notes come back after (a longer
rest, or one the song ends in, ends the chord at its first silent window), and leaves the rest
unnamed.
`ChordKind::Power` is in the vocabulary but scores only in a window that `Heard::power` marks
(`power`): the set of keys sounding at once that sounds longest in it is a root, lowest, and the
fifth above it, for at least half the time anything sounds. There it scores as a pure window
would (1 and the bass bonus), and its root is the bass, so a change struck off the beat, with the
chord before ringing into the window, names that window; elsewhere its score is negative
infinity. Such a window also passes the `Chordal` gate, so a part of power
chords proves it plays chords.

`Detector::detect_groups` passes over the notes once, putting each note's piece of each window in
its group (a part, for `detect_parts`), then runs one detection per group; drums are never heard.
The result is `ChordSpan`s, a run of windows with one root and kind as one chord whose bass is the
one heard longest through it; `chord_at` finds the chord at a time. A `Chord` names itself in
English (`Am7`, `F#`, `C/E`, sharps and flats as most often written) and `transposed` moves it.
`spelled(key)` names a chord as a song in `key` writes it, on the line of fifths: a root between a
flat second and a raised fourth about the tonic, and a bass as the chord's own tone. `plain` is its
triad.

`rate_chords(song)` (`chords/confidence.rs`) is `Detector::ARRANGEMENT` with how far each chord can
be believed. The scores and the cost of a change that Viterbi smooths with are read as a hidden
Markov model, and forward-backward gives each window the probability of its chord's root and triad.
A chord's confidence is its windows' mean, *doubtful* under 0.6; the song's is the mean by time,
in percent, rated by `ChordRating` (good from 85, fair from 75, else poor). `SHARPNESS` (12) turns
a score into a likelihood: it was chosen so the percent is close to the share of chords that are
right ([the research](../research/chord-detection.md#how-sure-the-detector-is)).

The `chords` example scores it against the charts some files carry, per part with
`CHORDS_PARTS`.

`name_held(keys)` is the other way round and has nothing statistical about it: the keys held on a
MIDI instrument, one bit per key, named only where their pitch classes are exactly a chord's
tones, the lowest key the bass. Three pitch classes at least; where one set is two chords'
(`Csus2` and `Gsus4`), the one rooted on the bass wins, then the earlier of
`ChordKind::DETECTED`. The app names the keys under its split with it, each frame
([the decision](../decisions/display.md#the-chord-played-on-a-midi-instrument-can-be-named-above-the-keys)).

## Fixes

`pm_song::Fix` is KaraokeMachine's four corrections, copied: `IgnoreBankSelect`, `MuteChannel`,
`ForceProgram` and `RecenterBend`, each on a channel, plus `Unknown` for a kind a newer build
wrote (kept as its JSON text, never applied). **`Song::apply_fixes` rewrites `events` and `notes`
in memory**; the MIDI bytes stay as the file has them.

- Ignoring bank select drops CC 0 and CC 32 on the channel.
- Muting drops the channel's note events and notes, then recomputes the duration and the longest
  note.
- Forcing a program drops the channel's program changes and puts one at time 0, after the other
  set-up messages there and before the first note.
- Recentering a bend inserts a bend to center before a note that starts `RECENTER_GAP_US` or more
  after the channel's last bend while it is off center. KaraokeMachine's gap is a beat of the file;
  the fix keeps it at half a second, a beat at 120 bpm, rather than reading the tempo map.

Indices change, so fixes are applied before `Parts` are worked out. `automatic_fixes` has KM's
detector, a bank select of 126 or above (an XG kit or effects bank) on a melodic channel that plays
notes, which `IgnoreBankSelect` makes every bank play the same way; and one of its own,
`silent_channels`: a channel whose volume (CC 7, 100 until the file sets it, kept through Reset All
Controllers) is 0 at every note-on it plays, which `MuteChannel` takes out of the parts. A muted
channel gets no bank fix.

## Transposing

`Song::transpose(semitones)` shifts the key of every note event (note-on, note-off, key pressure)
and note outside the drum parts, clamping at 0 and 127, and moves the key signatures with them
(`KeySignature::transposed`: written with five flats to six sharps). **Every index stays where it was**, so a
`Parts` worked out before it stays valid: a package's selectors name the file's own keys, and
`Package::load` transposes by `default_transpose` after working out the parts.

`task survey DIR=… LIMIT=…` (the `survey` example) reads every MIDI and KAR file under a folder and
counts what fails and why, for checking the parser against a large library. With
`SURVEY_ENCODINGS` set it also counts the encodings lyrics are decoded in
(`Song::lyrics_encoding`, which decides as loading does) and lists every file not in UTF-8 with
its first line past ASCII, so two builds can be compared file by file.

## Parts

`pm_song::Parts` is a song's parts and **which part every event and note belongs to, worked out
once at load**:

- `Part { name, program, selectors }`; `Selector { track, channel, time_us, keys }`, each optional
  but the channel. `Selector::matches` is the whole rule.
- `Parts::new(song, parts)` fills `note_part` (one byte per note) and `event_part` (one byte per
  event). **The first matching part wins**; packages forbid overlap, so in practice there is one.
- **A note-off takes the part of the note-on it ends**, found by pairing them as the notes are, so
  a time range that ends mid-note does not leave it sounding.
- Events that are not notes (programs, controllers, bends) belong to no part: they always play.
- A part number fits in a byte. `NO_PART` (255) is "no part", so a song has at most 254 parts
  (`MAX_PARTS`).

**This is what keeps the audio thread simple**: it looks up a byte per event and checks a bit, and
never evaluates a selector.

`Parts::automatic(song)` makes the automatic parts of a loose file: one per channel that plays a
note, ordered by `family_order` (the program's GM family, the drum channels after every family) and
within a family by first note, named from `GM_PROGRAMS` by the program in effect at the channel's first
note, "Drums" for channel 10, repeated names numbered. `note_counts` says how many notes each part
has. `by_family` regroups any parts, a package's included, by `family_order`, keeping their order
within a family and renumbering `event_part` and `note_part` to match; the app calls it on every
prepared song, while `pm_pkg::prepare` keeps the saved order, which the Package Builder edits by
position.

`suggest_parts(song)` makes the parts the Package Builder suggests: **one per instrument, merging
the channels that play it**. A channel whose program changes after its first note is split into
stretches, each selected by a time range by note start (the first from 0, the last to `u64::MAX`),
the boundary at the program change rounded up to a whole millisecond so a manifest records it
exactly; a change too close to the previous note to fit one is ignored. Stretches of every channel
on one program become one part with a selector each; the drum channels are "Drums" on their own. Parts
are ordered as `Parts::automatic`'s are, by `family_order` then first note, and named from `GM_PROGRAMS`. Every note falls in exactly one stretch and
a stretch starts at a note, so the parts never overlap and none is empty.
