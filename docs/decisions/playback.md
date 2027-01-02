# Playback

> Product decisions, each with the reasoning that produced it: what the product must do, and why
> it is that way. Part of [`docs/decisions/`](README.md); how the thing is built is in
> [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md).

## The built-in synthesizer, with a bank that always plays

**Songs play through `rustysynth` and a General MIDI SoundFont; Colombo is the recommended bank.**
**A small free GM bank comes with the app**, and plays when none is set or the chosen one fails to
load, with a notice saying why and how to set Colombo (2026-11-30). The app should make sound out of
the box.

**The bundled bank is GeneralUser GS 2.0.3, by S. Christian Collins, compiled into the programs**
(2026-12-01). The Package Builder falls back on it too, for test play.

- **Its license allows bundling with an MIT app**: free use in software projects, bundling and
  modification, with no attribution required. The author asks that his downloads not be linked
  to, so the repository keeps its own copy, with the license beside it.
- **It is a plain `.sf2`, which `rustysynth` reads**; the compressed `.sf3` banks it does not.
- **It is about 32 MB**, a fraction of FluidR3's 141 MB, and still a complete General MIDI bank
  with a GS drum set, which is what a fallback needs.
- **TimGM6mb was rejected for its GPL**, despite being smaller: it would not sit in an MIT program.
- **Compiled in, not a file beside the program**: nothing to find or lose at run time, and a build
  from source plays the same as a release.

**With no bank set, the app asks once whether to download Colombo** (2026-12-31). The song list shows
the question, with the size, at the first start on every device alike: **Download** or **Not now**. The
bundled bank plays meanwhile. It replaces the download without a question below, of 2026-12-01 and
2026-12-06: some 240 MB is too much to fetch unasked on a connection that may be
metered.

- **The answer is remembered** (`bank_download` in `settings.json`). After Not now, which Esc and a
  tap beside the question also mean, the app does not ask again and shows no notice of the bundled
  bank; it says once that Settings can download it later.
- **A download asked for goes on**: one cut short or failed starts again with the app. One that a
  build from before the question had under way does too, which its `.part` file tells.
- **On the song list, not over a song**: a song opened first plays, and the question waits.
- **Nothing says whether the connection is metered**: Android would want one more permission for it.
  The size is in the question.
- **A device controlled from another** asks on its own screen; the API's *Download* control in
  Settings starts it too, and closes the question.

**Android's cloud backup leaves out the downloaded bank** (2026-12-31). Android backs up 25 MB of an app
at most, and nothing at all of one that has more, so with the bank no settings or favorites were backed
up either.

- **By its file names**, not the whole `soundfonts` folder: a bank of the person's own would stay in the
  backup. A test compares the names in the backup rules with the bank's.
- **A copy to a new device takes the bank**, which saves the download: it does not go through the cloud,
  and [Android's documentation](https://developer.android.com/identity/data/autobackup) names files too
  large for the cloud as the reason to have two lists. On Android 11 and earlier one list serves both,
  so there the bank is left out.
- **A half-finished download is in neither.** A download begins from the start again, so its file is of
  no use, and it would start one on the new device unasked.
- **A restored device asks**, once: a bank that was in has left no answer behind, and an answer to
  download that was not finished is forgotten when the app makes its new id
  (`Settings::on_a_new_device`). Not now stays.

**With no bank set, the app downloads Colombo, for now** (2026-12-01). Colombo GM GS2 (Vanilla,
17.11) is fetched into the data folder's `soundfonts` folder from this repository's
`bank-colombogmgs2-17.11` release, while the bundled bank plays with a notice of the progress; once
it is checked and loaded the app changes to it, mid-song too, and later starts load it from there.

- **From a release of this repository, not the publisher's**: SourceForge replaces the zip at one
  address with each version, which would break the pinned digests. KaraokeMachine keeps an
  unchanged copy on a release of its own for that reason, and its bank table's digests (the zip's
  and the `.sf2`'s) are copied here.
- **This repository hosts its own copy** (2026-12-03), the same archive on a release of the same
  name, `bank-colombogmgs2-17.11`, never marked latest. Until then the app fetched KaraokeMachine's;
  a copy here keeps PianoMachine's download from depending on another product's releases, as
  KaraokeMachine's does not depend on anybody's. A new version is a new release, never a replaced
  asset, so a shipped app keeps fetching the version it was pinned to. Hosting it makes this
  repository its redistributor: the release page names the author and the CC-BY-SA 4.0 license.
- **Fetched, not bundled**: it is 262 MB, and its CC-BY-SA claim and borrowed samples are why
  KaraokeMachine fetches rather than bundles it too.
- **Interim** (until 2026-12-31): PianoMachine has no settings or installer yet to ask first, as KaraokeMachine's
  installers do. `--no-download` turns it off; a failure is a notice, and the next start tries
  again. Revisit when there is a settings page or an installer.

**A tablet or a phone downloads Colombo at once, as a computer does** (2026-12-06 to 2026-12-31). From
2026-12-02 to 2026-12-06 a device asked first, in a notice over the song with **Download** and
**Not now**, because it may be on a phone's data or short of space. The question was in the way:
the person expects the app to sound right from the start, and a missed or declined notice left
the bundled bank playing with no clear reason. `--no-download` still turns the download off. The
Settings panel offers the same download whenever Colombo is not on the device, for a download
that failed.

- **PianoMachine Pocket followed it** until it was [retired](foundations.md#one-app-on-every-device-the-screen-chooses-the-orientations-and-pocket-is-retired) (2026-12-06 to 2026-12-12): it chooses the bank at the start with the same
  code as the full app, so it downloads Colombo at once too, on the desktop and on the iPhone, and
  `--no-download` turns it off.

**The Settings panel chooses the bank: Choose… picks a `.sf2` file, Default forgets it** (2026-12-02).
The file is kept in `settings.json` (`soundfont`) and plays at every start; Default goes back to
Colombo when it is on the computer, else the bundled bank. `--soundfont` and `PM_SOUNDFONT` still
win for their run. The bank is read on a thread and changes once read, mid-song too, as Colombo's
download does; a file that does not read is said in a notice and the bank playing stays.

- **Not on a tablet or a phone**: SDL has no file dialog there, so Choose… is left out. A bank
  copied in through the Files app could be offered later.
- **A bank chosen while Colombo downloads stays**: the download finishes, and Default plays it.

## A GS drum part is drums

**A channel that Roland GS's "Use for Rhythm Part" SysEx makes a drum part is drums everywhere,
not only channel 10; and channel 10, if one makes it melodic, is melodic** (2026-12-01). About 1.4%
of the song corpus sends it, almost always to add a second drum part, which played as a piano, was
drawn on the keyboard as notes, transposed, and offered as a melodic part.

- **Everywhere a channel's kind matters**: the built-in synthesizer plays the drum kits on it (its
  program choosing the kit), the roll draws it in the drum tracks, transpose leaves it alone, the
  automatic and suggested parts name it Drums, the suitability score counts it as drums, and the
  MIDI port is sent the same SysEx, so a GS instrument does what the file asks.
- **A GS Reset or a GM System On puts the parts back as General MIDI has them**; a seek sends the
  drum parts as they stand at the new position.
- **A channel that changes kind during a song is, for the roll and the parts, what it is for most of
  its notes**; the sound follows each change as it comes.
- **MIDI in**: an instrument that sends the SysEx itself has its drum channel's keys lit as drum
  pads, not piano keys.
- Only GS's message: XG's and GM2's ways of choosing a drum channel are not read; the corpus count
  that started this found GS's.

## Practice aids

**v1 has tempo slow-down, an A–B loop, transpose, and a count-in with a metronome** derived from the
song's tempo map (2026-11-30). They are applied by the sequencer, so the screen and the sound stay
together.

- **Speed is 25%–150% in 5% steps** (2026-11-30): slow enough to learn a fast passage, a little
  fast to push one. The pitch does not change: the synthesizer simply plays the notes later.
- **The loop is `[A, B)`, and reaching B jumps to A as a seek does** (2026-11-30): what sounds is
  silenced, so no note hangs across the jump, and the instruments are put back as the song has them
  at A. A with no B does not loop.
- **The transpose is the player's, up to an octave either way, on top of a package's default**
  (2026-11-30). Drums are not transposed. A loose file, and every song opened, starts at 0.
- **The count-in is one bar, on by default; the metronome is off by default** (2026-11-30). The
  count-in plays before playing from the start or from the loop's A, which is when a player needs
  to find the tempo; elsewhere, resuming mid-song, it would only be in the way. A bar is the bar at
  that point of the song, at its beat and at the speed set.
- **Beats are the time signature's lower note**: 3/4 clicks three quarter notes a bar, 6/8 six
  eighths (2026-11-30). It is what the file says; a file with no time signature is 4/4.
- **The click is a short tone the player generates, not a drum note** (2026-11-30). A note on the
  drum channel would depend on the bank's kit, on what the song does to that channel's volume and
  program, and on whether the drum part is muted; a generated click is the same everywhere, cannot
  be muted by a part's switch, and needs no synthesizer. A bar's first beat is higher and louder. On
  the built-in synthesizer, that is; on MIDI out the click is a drum note after all
  ([below](#midi-in-and-out-are-a-build-feature)).
  Its volume is the player's to set, 10%–200% of its own level (2026-11-30;
  [the keys](interface.md#the-keys-for-the-practice-aids)).

## A loop's ends land on the beat

**Pressing A or B marks the beat, not the moment of the press** (2027-01-02, asked for by the person).
Until then a loop's ends were where the keys were pressed. People press late, and never twice at the
same distance from the beat, so the repeat stumbled. The idea came from Muskey; the rules are our own,
since a MIDI file says where its beats are.

- **A goes to the nearest beat**, the dotted beats in 6/8 and the like. In a song playing, the press
  counts as 0.15 seconds earlier, scaled by the speed. In a song stopped it counts where it stands.
- **B makes the loop whole bars long** where that is within a beat of the press, else whole beats. Bars
  are counted from A, not from the bar lines, so a loop can start on a pickup and still repeat evenly.
- **Both ends go up to 40 ms ahead, alike, for a note played ahead of either beat.** In 1,383 songs of
  the packages, 39% of the bars have a note starting that little before the bar line: a loop exactly on
  the line would leave it out at A and cut it off at B. Moving both alike keeps the loop's length. The
  count-in still leads into the beat.
- **In a song whose beats are not the music's, an end goes to the nearest note** within half a second,
  and the lengths are not made even. A file played in without a click has such beats. They are told
  from the notes, which start all over the beat instead of at the same places in it: 86 of those 1,383
  songs, and nearly none is in doubt. Swung and loosely played songs count as matching.
- **Alt+A and Alt+B mark the exact moment**, and `--loop` takes exact times. A beat marked by B after an
  exact A is as far off its beat as A is, so the loop is still even.
- **There is no switch.** The bottom bar's Loop, the Practice panel and the phone remote mark the beat
  too.
- Tried with 25,940 loops of 1 to 8 bars on those songs, each press late by 0.15 seconds give or take
  0.1: 98.5% came out as the bars meant.

## The song can wait for the player's notes on one lane

**With wait mode on, the song stops at each note of one lane, the wait lane, until the player
strikes it on a MIDI instrument, then goes on** (2026-12-14; replaces wait mode being [left out of
v1](foundations.md#what-the-first-version-does-and-does-not)). Playing the song through at a slow
speed showed the person that a song is learned faster when it waits: a hard passage is found note
by note, with the accompaniment coming in only as each note is found.

- **One lane waits, chosen apart from I play**: wait mode is a switch in the Practice panel, and
  which lane it waits on is a setting of the lanes. While a lane of notes or of drums exists, one of
  them is always the wait lane; lanes of chords and of lyrics never are. The first such lane made
  becomes it; when the wait lane goes away, the one with the lowest letter that can wait takes
  over. Waiting on the lanes marked I play was weighed and turned down: the person wants to learn
  one hand while the other lane, also theirs, is only watched; and a lane with I play off can wait
  too, its own note then sounding from the song as the player strikes it, as a guide.
- **An hourglass beside a lane's letter marks the wait lane, only while wait mode is on**: lit on
  the wait lane, dim on every other lane that can wait; clicking a dim one moves the wait there.
  Off, nothing is drawn, so lanes look as they always have. An hourglass reads as waiting and is
  used nowhere else in the app; a pause sign would be taken for the transport's.
- **The wait lane is also chosen from the lane's menu and the Practice panel** (2026-12-15): a
  lane's menu, on the Stage and in the Lanes panel, has *Wait on this lane*, checked on the wait
  lane; the Practice panel has *Wait on*, the letters of the lanes that can wait, under Wait for
  me. Both only while wait mode is on, as the hourglass. The hourglass alone was not found: the
  person looked for it in the lane's menu and beside the switch.
- **Every note of a chord must be struck**: the song goes on once every key starting at that point
  has been struck since the song last went on. A key still held from before must be struck again,
  so a repeated note is played twice. Notes of the lane starting within a few tens of
  milliseconds of each other are one chord, since a file recorded from playing never starts a
  chord's notes together. Any one key of the chord was weighed: easier, but the chord is not what
  gets learned.
- **A simplified lane waits for what it draws**: on a lane of notes set to [repeats and octaves
  merged](display.md#a-lane-of-notes-can-simplify-them-repeats-merged-one-octave), a merged note
  is one strike, at its start, and of a chord's keys of one letter only the lowest drawn is
  awaited. What the player reads is what the song asks for; waiting for the file's every repeat
  and double would stop the song on notes the lane never showed.
- **The keys awaited light on the screen's keyboard**: in the lane's color, pulsing, each turning
  solid once struck, until the chord is complete and the song goes on. The falling notes stopped
  on the keys show where; the keyboard shows what is still missing.
- **Each key awaited is marked by a shape too, not only a color** (2026-12-15): a ring on the key,
  swelling with the pulse, that turns to a solid dot once struck, near black or near white as the
  key's fill needs; and a glow in the lane's color rising behind the notes from each key still
  awaited. The color alone failed in use: a key lit by its note is in the note's pitch color, the
  lane's color mixed into it can match another pitch's (lane A's green is C's), and with many
  notes crossing the line the person could not count which keys were still wanted. A ring is
  not the held key's outline and bar, so a key both awaited and held shows both; the glow sits
  under the notes so none of their names is covered. Drum pads keep the color alone.
- **A drum is struck on any channel** (2026-12-14, found in review): a lane of drums takes its
  hits from the drum channel or from keys of the same numbers, since an arranger keyboard read on
  its hands' channels plays a kit as keys and never sends the drum channel; waiting for that
  channel alone stopped the song for good. A drum pad never stands for a key of the tune.
- **A note counts in its own octave or one either side, at first** (2026-12-15, replaces matching
  the key alone): a keyboard's octaves are not always the song's, a small keyboard or one moved
  by its octave buttons playing the tune an octave away, and waiting for the very key stopped the
  song on notes the player had played. The Practice panel's **Octaves**, under Wait for me, sets
  it: its own octave, one either side, or any. One either side is the default: it forgives the
  usual shift, while a note of the same name far off, in the other hand, does not pass for
  it. It is the keyboard's, so it is kept in the settings, not per song. Each
  key awaited is matched on its own, so a chord may be played partly shifted; requiring the chord
  as a whole shifted was weighed and left, since a player may shift one hand only. Drums are
  always their own key.
- **A key struck stands for one key awaited** (2026-12-15, replaces each awaited key taking any
  key in reach, even one another took): a chord with one note in two octaves, a C under a C and
  an E, needs two keys of that note struck, an octave apart or wherever the reach lets them be.
  One C passed both, so the octave the lane showed was never learned. The keys struck are matched
  to the keys awaited so that as many pass as can. A key struck twice is still one key.
- **A note alone in several octaves passes with one key of it** (2026-12-17, replaces a plain
  octave always needing both keys): a point whose keys are all one note, as a C3 under a C4 and
  nothing else, goes on once any key of that note within the Octaves reach is struck. It is a
  doubling heard as one note, often a second part or the other hand, and waiting for both stopped
  the song on a note the player had played. Whatever else the point awaits, a drum, is still
  needed; a chord with other notes beside the doubled one still needs a key for each octave,
  unless **Doubled notes** says otherwise (below). The key struck is the one that turns struck.
  Always on, whatever Doubled notes says: unlike a chord, there is no shape left to learn by
  striking both.
- **A key struck goes to the note it was played with** (2026-12-15, replaces each key going first
  to its own octave): the matching first finds the shift, in octaves, at which most of the keys
  struck are the chord's, and gives each key to the note it is at that shift. A chord with its
  bass doubled above (A♯2 under F3, A♯3, D4) played an octave low by the right hand (F2, A♯2,
  D3) lit the bass, since A♯2 is its own key, while the player had struck the upper A♯ with the
  rest; the ring then stood on the wrong key. The shift only decides which note a key goes to: a
  chord played partly shifted still passes. With no shift, or a tie, each key goes to its own.
- **A chord half struck is forgotten after a while without another of its keys** (2026-12-15):
  once some keys of the point are struck, each further one must come within a second of the one
  before, or none counts struck any more and the player strikes the chord again. Keys may still
  come one at a time, which a player finding a chord needs, but a chord built up a key every few
  seconds was not a chord learned, and a song waiting for ever on the last of four keys gave no
  sign the first three no longer stood. A second leaves time for a rolled chord or one found key
  by key, and is short of a fresh attempt. With nothing struck, the song waits as long as it
  takes.
- **How long is the player's: 1, 2 or 3 seconds** (2026-12-15, replaces a fixed second): the
  Practice panel's **Chord time**, under Wait for me, or `--wait-chord 1s|2s|3s`. A second proved
  too short for the person early in learning a song and right later on, so it is a choice; three
  fixed ones are enough to tell apart and need no stepper. One second stays the default. It is
  how far along the player is, not the song's, so it is kept in the settings.
- **A chord's doubled notes may be left out, as far as the player says** (2026-12-15 for the
  bass; 2026-12-17 a choice of three, replacing the **Bass optional** switch): the Practice
  panel's **Doubled notes**, **All** at first, **No bass** or **One**, or `--wait-doubles
  all|no-bass|one` (`--wait-bass needed|optional`, the switch's flag, still means All and No
  bass; a settings file that had it on reads as No bass). Kept in the settings.
  - **No bass**: a point of three or more keys whose lowest note is also among them an octave or
    more higher has that lowest key as its bass, and the song goes on once the rest is struck,
    with or without it. A bass under the chord is often the other hand's or a second part's, and
    a player learning the chord shape should not be held on it; requiring the doubled note above
    keeps it from dropping the lowest note of any chord.
  - **One**: every note the point has in more than one octave needs one key of it, in whichever
    octave, and a note it has once still needs that key. A chord such as A♯3, D♯4, G4, D♯5, G5,
    the hands each playing the D♯ and the G, held the song until both D♯ and both G were struck,
    while the player learning one hand's part had played every note of the chord. The bass rule
    did not reach it, since the lowest note there is not doubled.
  - **Why a choice, not a wider switch**: All still teaches every voicing as written; No bass
    keeps every note above the bass; One is the loosest, and a player moves along them as a song
    is learned. The setting was named for the bass while it only covered the bass; with One it
    covers any note doubled, so it is named for that.
  - The keys that may be left out are matched after the others, so they never take a key
    another needs. They are still marked awaited, and turn struck if struck.
- **Wrong keys are ignored, and glow red** (2026-12-15, the glow): the song keeps waiting. A key
  held whose note is none of the chord's, in any octave, glows red from the keys the way a key
  awaited glows in the lane's color. A key of a note in the chord is never called wrong, even an
  octave off, since the Octaves setting may count it.
- **Once part of a chord is struck, the keys still missing glow lighter** (2026-12-15): the glow
  of a key struck goes, and the others turn toward white, so with three of four struck the
  last one stands out.
- **A bent note passes with its own key or a key its bend takes it to** (2026-12-15): a note
  whose pitch bend reaches another key, the key [Show bends draws for
  it](display.md#a-bent-note-keeps-its-box-on-the-key-struck-and-the-key-it-bends-to-gets-one-of-its-own),
  counts struck on its own key or on any of those, each within the Octaves reach. A file's note
  of B bent up to C sounds as C, so a player without a bend wheel, or reading the box of C, plays
  C, and waiting for the B alone stopped the song on the note heard. Every bent note takes either,
  not only one already bent as it starts: which key a player reaches for is theirs to choose, and
  an early bend and a held one were not worth telling apart. It is still one note, so one key
  passes it, and a key struck still stands for one key awaited: with a C awaited beside the bent
  B, a single C passes one of them. The ring stays on the key struck; each key it bends to has a
  fainter, thinner ring, steady and unlit, until the note is struck, so the player sees it counts
  without taking it for a second note wanted. A key held that a bend takes a note to is not a
  wrong note, struck or not.
- **What sounds rings on while the song waits**: notes already struck keep sounding until the song
  moves on and they end as the file says; nothing is cut, so a stop is not a gap in the sound. The
  metronome, the lyrics and the falling notes stop with the song. A long wait can leave a chord
  held, which was accepted over a cut at every stop.
- **Playing in time never stops the song**: a key struck early counts, and the song allows for
  the output's lag (as [the notes reaching the keys when heard](#a-note-reaches-the-keys-when-it-is-heard)
  does), so a note struck when it reaches the keys on the screen lets the song go on as if it had
  never waited. Without that, the 30 to 40 ms by which the sound leads what is heard would hold
  up every note, and a fluent player would feel the song drag. The note timing in Settings,
  when set later, is allowed for too: a player plays to the screen and the sound it moves.
- **The wait lane is kept with the lanes**: in the song's last setup and in its views, as a lane's
  other settings are. **Wait mode itself is kept per song**, in the song's last setup beside its
  speed and not in its views: a song being learned opens waiting, one already known plays through.
- **It needs a MIDI input**: with none connected the switch is shown greyed out, with a hint that
  it needs one; an input lost while the song waits pauses the song with a notice, rather than
  leaving it waiting for keys that cannot come. A build without the `midi` feature has no switch.
- **The keys**: `Shift+W` turns it on and off, and `--wait` starts a song with it on
  ([the keys](interface.md#the-keys-for-the-practice-aids)).
- **Not decided yet**: a touch keyboard on the screen as the input, for a tablet with no
  MIDI instrument.

## Wait mode can wait for both hands, on two lanes

**With Both hands on, wait mode waits on two lanes, one for each hand, and the song goes on only
once both hands' keys are struck** (2026-12-17; one lane stays the default). The person learns a
piece one hand a lane, and wanted the song to wait for the two together once each hand is known.

- **A switch, then the second lane**: *Both hands*, in the Practice panel under Wait for me,
  while wait mode is on. On, a second lane of notes waits too, the lowest other letter that can
  at first; *And on*, under *Wait on*, picks it by its letter. Both hourglasses are lit; clicking
  a dim one, or a lane's menu's *Wait on this lane*, moves the wait from the lane chosen longer
  ago. Off, the first lane alone waits. Lighting any number of hourglasses, with no switch, was
  weighed: the switch says plainly whether the song waits for one hand or two.
- **Each hand's doublings are its own**: a note in one hand and the same note an octave away in
  the other are two keys to strike, whatever *Doubled notes* says, and a note alone in several
  octaves passes with one key only within one hand; a bass is left out only under its own hand's
  chord. The other hand plays its own part, not a doubling of this one's.
- **A key both hands play is struck once**: there is one such key on the keyboard, and asking for
  it twice would stop the song on a press nobody makes.
- **The hands are not told apart by MIDI channel**: each key struck stands for one key awaited,
  whichever hand's, and the keys awaited are matched to those struck all together, so any
  keyboard works, split or not. Reading the hands from a split keyboard's channels was weighed and
  left: it needs a split set up, and the matching does not need it.
- **Each hand may play an octave off on its own**: the octave a hand's chord was played in is
  found from its own keys, a key struck that the other hand awaits as written left out, as [one
  hand may already be shifted](#the-song-can-wait-for-the-players-notes-on-one-lane).
- **Each lane lights its own keys, in its own color**, on its own keyboard; a key held whose note
  neither hand awaits glows red.
- **Kept with the lanes**: the switch and the second lane, in the song's last setup and its
  views, as the wait lane is.

## Wait mode darkens the notes already played

**While wait mode is on, every note that started before now is drawn dark, on every lane, and the
notes the song waits for stay bright** (2026-12-15). The song stands still on the start of the
notes it waits for; with [the hit line](display.md#the-moment-to-play-can-be-a-line-above-the-keys) on, the notes struck before them go on
falling below the line to the keys, as bright as the ones awaited and right where the glow rises,
and the person could not tell which were to play. Darkened as [Darken struck
notes](display.md#a-note-can-go-dark-once-it-sounds-so-the-next-one-stands-out) darkens them, with
the same shade, the only bright notes at the line are the ones to strike.

- **It is automatic**, not a setting: in wait mode a note is never played late, since the song
  waits for it, so a note's color past the line has no use. Darken struck notes stays for the
  rest of the time.
- **It differs from Darken struck notes at one moment only**: that switch darkens a note as it
  starts, and the song waiting stands exactly on the start of the notes awaited, so it would
  darken them too. Wait mode darkens a note once it started *before* now; while the song moves,
  the two are the same. With wait mode on, the switch adds nothing.
- **The Practice panel shows the hit line and Darken struck notes too**, beside Wait for me
  (2026-12-15): they are aids to playing on time, looked for where the other aids are. They are
  the View panel's settings, switched from either panel.

## A note reaches the keys when it is heard

**The falling notes follow what is heard, not what the synthesizer has rendered** (2026-12-03). A
player plays when a note reaches the keys, so the screen must agree with the ears, as rhythm games
and piano trainers do with their audio and video offsets.

- **The app allows for the output's lag itself**: the screen runs behind the audio thread's reports
  by the rest of the buffer just rendered plus the latency the device reports. Measured on a
  desktop's own output: 42 ms, which had put the notes on the keys before they were heard. It
  needs no setting, and follows a device change.
- **A note timing in the Settings panel covers what no device reports**: a display's own delay,
  Bluetooth headphones that understate theirs, and the player's feel. It is milliseconds, later
  (positive) or earlier, 10 ms a step within ±300 ms, 0 at first, and remembered. One setting,
  not separate audio and video offsets: the app plays and draws both itself, so what it cannot
  measure is the sum.
  *Amended 2026-12-13: a screen's picture delay had a setting of its own for a day, Notes earlier
  in View, added to this one; it is merged back, and this one setting covers it too, set below
  zero for [a television whose picture is late while the piano's sound is
  not](interface.md#a-television-shows-the-tablets-layout-larger-and-asks-for-its-game-mode).
  Two settings that move the same thing and add up left the person asking which to step, and the
  sum is still all the app can use. A saved Notes earlier is read once into this one, as much
  earlier (`note_timing_ms` less `notes_earlier_ms`, within ±300 ms), so no adjustment is lost.
  The cost is that changing where the sound comes from (the piano over MIDI, or the television)
  means stepping it again.*
- **It moves the screen only, never the sound or the MIDI out**, which already sound when the audio
  says (see [MIDI in and out](#midi-in-and-out-are-a-build-feature)).

## MIDI in and out are a build feature

**A `midi` Cargo feature, off by default, adds MIDI out (play through an external synthesizer) and
MIDI in (keys pressed light up on the screen, with no grading)** (2026-11-30). Builds without it have
no MIDI keys or options and compile no `midir`. A lost output port falls back to the built-in
synthesizer with a notice and switches back when the port returns. Built in milestone 6.

- **MIDI out plays the song exactly as the built-in synthesizer would** (2026-11-30): the same
  timing, mutes, speed, loop, transpose and seeking, because the audio output stays the clock and
  only where the sequencer's messages go changes. A seek or the loop's jump resets the port (notes
  off, controllers and programs back to their defaults) and sends the instruments of the new
  position, as for the synthesizer.
- **The count-in and metronome click follow the song to MIDI out** (2026-12-01; until then they
  stayed on the built-in audio). A player at an external instrument expects the beat from it, not
  from the computer's speakers, which may be off. On the port the click is a GM wood block on the
  drum channel, high (76) on a bar's first beat and low (77) on the others, its velocity scaled
  by the click's volume; it is sent past the part mutes, so muting the drums does not silence it.
  The cost the generated click avoided is accepted: its sound is the instrument's kit's, and a
  song that turns its drum channel down or changes its kit changes the click too.
- **MIDI out is as late as the audio output** (2026-11-30): each message is sent when the audio it
  stands for would have been heard, about 30 ms after the moment the sequencer reaches it on a
  typical Windows device. Sending it at once would put the song ahead of the click and of the
  screen, which runs at the audio's pace; in step is worth more than 30 ms.
- **MIDI out needs the audio output** (2026-11-30): it is the clock. With no audio device there is
  no MIDI out either; a song plays only where there is sound to keep time by.
- **A port is chosen by name, or part of one** (2026-11-30): `--midi-out NAME` and
  `--midi-in NAME` match the exact name first, then ignoring case, then a name that contains it,
  so `--midi-out roland` finds the module without its full name. A name the system gives two
  ports (two of the same device) is numbered from the second, `NAME #2`, so each can be chosen.
- **The output list offers each device's input with it** (2026-12-03): in the list of MIDI
  outputs, an output the system also lists as an input is followed by a second line, "… and light
  the keys played on it", that chooses the device both ways at once. A keyboard is usually played
  as well as played on, and choosing it twice in two lists is the longer way round; the line is
  marked as the chosen one while both ports are that device. Ports are taken as one when their
  names are the same, as thru's rule is. The input list stays plain: an input is not always worth
  playing the song on, and the output is the choice made first.
- **Thru: an input's notes can sound with the song, off by default** (2026-11-30). A player with
  a digital piano or a synthesizer hears their own instrument already, so thru would double it; a
  controller keyboard with no sound of its own needs it. It plays note-ons, note-offs and the
  sustain pedal, on the channel the instrument sends, where the song goes (the built-in
  synthesizer or the MIDI out port): on the song's own channel the player hears the song's
  instrument there, so setting the keyboard to the channel of the part being practiced plays it
  with that part's sound. Programs and other controllers from the instrument are not played,
  so they cannot change the song's instruments.
  **Thru is held back while the input is the output's own port** (2026-12-01): a keyboard that is
  both the MIDI input and the MIDI output already sounds the keys played on it, so thru would
  send each one back to be played a second time. Ports are taken as one when their names are the
  same, as TickTapDrum does. The status line says "Thru (same device)" meanwhile; with another
  output, or the built-in synthesizer, thru plays again.
- **The input is read on the player's channels: chosen, or a Yamaha arranger's hands**
  (2026-12-01): `--midi-in-channels LIST` (`1-4`, `1,4,10`, `all`) sets the channels whose keys
  light and go thru. Without it, every channel is read, except that an input that has sent
  Yamaha SysEx is read on 1 to 4: an arranger sends the right hand there (with its layered
  voices on 2 and 3) and the left, and its Multi Pads and style parts on 5 to 16, which no hand
  played ([research](../research/yamaha-keyboards.md)). A channel left out still ends what it
  began, so nothing hangs. The status line shows the channels when they are not all ("In: NAME
  ch 1-4"). TickTapDrum's rule, following the channel of the first note played, was not taken:
  it drops the left hand.
- **MIDI out puts the device in General MIDI mode when it opens** (2026-12-01): GM System On
  (`F0 7E 7F 09 01 F7`), then 100 ms before anything else. Songs are General MIDI files, and a
  Yamaha keyboard in its own (XG) mode takes a bank select 0 on channel 10 for a melodic bank:
  the drums play as a piano, from the song's own bank select or from the reset's. In General
  MIDI mode channel 10 is drums and bank selects are ignored; heard on a keyboard, the same song
  played its drums as a piano before and as drums after. A song's XG or GS bank variations are
  lost on such a device, which a General MIDI player does not miss. The reset sends no bank
  select on channel 10 either, for a device that ignores GM System On.
- **MIDI out sends GM System On again at every new song** (2026-12-01), in place of the reset a
  seek sends there. The reset puts back bank, program, volume, pan and bend; Reset All
  Controllers leaves the RPN settings (bend range, tuning) and the reverb and chorus sends, and
  the reset leaves channel 10's bank alone, so a song inherited whatever the one before set and
  did not set again itself. GM System On puts all of it back, and whatever was changed on the
  keyboard since the port opened. Its 100 ms pause is nothing at a song's start; a seek or the
  loop's jump keeps the plain reset, whose notes would wait behind it. A port that refuses the
  SysEx gets the plain reset.
- **MIDI out can be sent quieter, at full level by default** (2026-12-03): `--midi-level PERCENT`,
  **Shift+[** and **Shift+]**, or MIDI level in the Settings panel, from 10% to 100%, scales the
  channel volumes (controller 7) the song sends, the reset's 100 included. It is the one way MIDI
  out does not play the song as the built-in synthesizer does, and it is needed because the app
  cannot hear the instrument at the other end: on an arranger keyboard the song's parts come out
  far louder than the keys the person presses on it, because the file sets each part near the top
  of its range while the keyboard's own part sits wherever its mixer was left. Turning the parts
  down on the keyboard does not hold, since the song's own volume messages and every seek's reset
  write over them; the app owns the stream, so it is the side that can balance it.
  - **Only the channel volume is scaled, never the note velocities**: velocities are the playing's
    own dynamics, and on most instruments they choose the sound as well as its loudness, so
    scaling them would make the song play softer rather than quieter. Scaling both would take the
    cut twice over.
  - **The level only lowers.** Controller 7 has little room above a song's own values, so an
    instrument that is too quiet is turned up on the instrument, where there is more range.
  - **The volumes already sent go out again when the level changes**, so a change is heard at
    once and not only at the song's next volume message.
  - **The click follows the song's drum channel down**, as a song that turns its drum channel
    down already takes it with it.
  - **It is remembered between runs** (`settings.json`, `midi.level`), unlike the ports, thru and
    thinning, which are a choice for the run: those follow what is plugged in today, while the
    level balances the song against an instrument that is the same tomorrow. It matters most on a
    tablet, which has no command line to set it from. `--midi-level` is for its run only and is
    not written, as every switch is.
- **MIDI out can thin the song for a slow link, off by default** (2026-12-01): `--midi-thin`
  leaves out a controller or pitch bend that repeats the value its channel already has, and a
  pitch bend that a newer one on the same channel replaces within 5 ms. Over a Bluetooth MIDI
  link, a busy song's runs of pitch bends back up and its notes drag; USB plays them tight.
  Sequencers send what the file holds and leave the link to the transport, so by default MIDI out
  does too; thinning is for a player who has only the slow link. Heard on a keyboard through a
  Bluetooth adapter: in a busy passage it left out 40% of the messages and played tighter.
  Controllers whose repeat means something (bank select, data entry and RPN/NRPN, channel mode)
  always go.
