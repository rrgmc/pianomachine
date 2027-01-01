# Curation

> Product decisions, each with the reasoning that produced it: what the product must do, and why
> it is that way. Part of [`docs/decisions/`](README.md); how the thing is built is in
> [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md).

## Parts are required to package a song

**A song cannot be packaged without parts**, and every part must select at least one note. Which
parts can be taken over is the point of a PianoMachine package, so a curator must have defined and
tested them. The package writer (the Builder, and `pm-pack`) refuses a part that selects no
note and a selector naming a channel or track on which the file plays no note (2026-11-30).

## The Builder suggests parts, the curator decides

**The PM Package Builder proposes one part per channel and program, merging channels that carry the
same instrument; the curator renames, merges and splits them (adding time and key ranges) and tests
them with solo and mute while listening** (2026-11-30). Suggesting first makes curation fast; the
curator's ear decides.

A channel whose program changes mid-song to another one is split by time, a part per program, and
the same program on several channels, or over several stretches, is one part (2026-11-30). The drum
channel is always a part of its own. The Builder suggests them for every song it is given, and its
"re-suggest" puts them back after edits; `pm-pack spec` writes them too.

## A channel the file keeps at volume 0 is muted, not suggested as a part

**A channel whose volume (controller 7) the file holds at 0 under every note it plays is given the
automatic fix that mutes it, so the Builder suggests no part for it and its page says "Channel N is
silent"** (2026-12-02). Such a channel is heard on no bank: often a guide copy of the tune that the
arranger turned down, as in a KAR whose piano doubled every note of the sung line at volume 0 and
showed as a part that played nothing. A channel turned up for any one of its notes is left alone,
and a curator who wants it can remove the fix on the song's page. The player itself still plays a
file's volume as written.

## A bend left off center is suggested on the song's page, and waits for a curator

**A channel whose pitch bend a return leaves off center, with notes then starting on it, is offered
the fix that recenters it, as a suggestion the curator adds with a click; it is never applied by
itself** (2026-12-13), as in KaraokeMachine, whose detector in `sm-fixes` this is. Every later note
on such a channel plays out of tune until the file bends again: a song played well for three and a
half minutes and then its English horn and flute played 44 cents sharp to the end. But a part may
mean to play into a held bend, and nothing in the file tells the two apart for certain, so a person
decides.

**Bends sharing a timestamp count as one step, the last of them.** Only that one sounds, and a file
written on a coarse grid (that song has 30 ticks to a quarter) can hold a whole return in one tick,
shuffled, ending on a step away from center that the detector used to read as a new bend.

## Suitability also rates how well the parts separate

**A song's suitability is KaraokeMachine's file-quality rubric plus a part-separation component**
(2026-11-30), made of:

- **one instrument per part** (per channel until 2026-12-01): a part whose notes change to another
  family mid-song is penalized;
- **selectors needed**: parts that need fewer, simpler selectors score higher;
- **playable range**: the part fits its instrument's real range and polyphony;
- **a curator's rating**, 0–10, of how cleanly it separates.

A song that is pleasant to sing along to can still be a poor one to play along to, if its
instruments are tangled across channels.

**The components, each scored 0 to 2, and the score from them** (2026-11-30, built in
`pm-suitability`; the Builder shows it, with its breakdown and warnings, after every edit):

- **arrangement** (KaraokeMachine's file-quality half; its lyric half is
  [scored apart](#the-words-are-scored-apart-and-never-move-the-suitability)): a point
  for at least three instrument channels, or two and drums, and a point for at least 60 s with at
  least 60 notes a minute;
- **one instrument per part**: 2 when no part plays notes in more than one GM family, 1 when one
  part does, 0 when more do. A change within a family (one piano to another) is free. A song with
  no parts is checked per channel;
- **selectors needed**: 2 when no part needs a key range, 1 when at most half the parts do, 0
  otherwise. Track and time ranges are free;
- **playable range**: each melodic part is checked against its GM family's keys and the notes it
  plays at once, counted chord by chord from the notes starting together (a first-guess table, such
  as a guitar's 35–88 and six strings, a bass's 23–67 and two). 2 when every part fits, 1 when the
  worst misses by a little (at most 5% of its notes out of range, polyphony over by one), 0
  otherwise. A part with less than 5% of the melodic notes is warned about but not counted. Drums
  are not checked;
- **a curator's rating**: round(rating / 5).

The score is the sum scaled to 0–10, out of 10 with a rating and out of 8 without, so an unrated
song is not capped at 8; it carries the warning "not rated by a curator". Every score stores its
breakdown, its warnings and the rubric's revision, so a low score explains itself and packages can
be rescored when the rubric changes. Ratings and the default transpose count: the range is checked
on the keys as they will play.

**The rubric was revised once the Builder suggested and edited parts** (2026-12-01, revision 2).
A suggested part splits a channel where its program changes, so a channel moving to another family
cost points twice, under one instrument per channel and again under selectors, for parts that
separate exactly. So the instruments are checked per part, and only key ranges cost a selector:
a track or time range is an exact cut, while a key range guesses where one hand ends and the other
begins. Polyphony counted every note still sounding, so a sequenced strum ringing into the next one
read as nine notes on a six-string guitar; it is now counted from the notes that start together.
And the worst part decided the range, so 18 effect notes in a 7,800-note song could zero it; parts
too small to matter now only warn.

## The Package Builder is a local web page

**The PM Package Builder is a separate program shaped like KaraokeMachine's: a local web server on
the loopback address, shown in a webview window of its own (`wry` and `tao`) on Windows and macOS,
and in the default browser on Linux or with `--browser`** (2026-11-30).

- **KaraokeMachine's shape**, so the two products' curation tools work alike and its window code is
  copied rather than invented.
- **A curator's tool is forms, lists and tables**: song fields, a parts table with selectors, fixes,
  a channel inspector, a score breakdown. A page does that with plain HTML, where PianoMachine's
  SDL3 screen would need every control drawn by hand. The page is HTML, JavaScript and CSS compiled
  into the program, with no build step and nothing fetched from the network.
- **Linux gets the browser, not a window**: `wry` links libwebkit2gtk at load time, so a build with
  the window would not even start on a machine without that library, and `--browser` could not
  rescue it. The window is a cargo feature (`desktop`), off by default and target-gated to Windows
  and macOS.

**It test-plays in-process through `pm-audio`**, the same synthesizer and the same song preparation
as a package (fixes, the parts on the file's own keys, then the default transpose), so the curator
hears solo and mute at once, with no running PianoMachine needed. Notes in no part have a solo and
mute of their own, so soloing a part silences everything else. After a parts edit the song reloads
where it was playing. With no SoundFont set, or one that does not load, it plays with the bundled
bank and the page says so and why; with no audio device, the page says why and everything but
sound works.

**One spec is edited at a time, in memory, and Save writes it**: an unsaved mark shows until then,
and closing the window or the tab with unsaved changes asks first. Problems (overlaps, parts with no
notes, selectors naming a channel or track the file lacks, an unreadable file) and the suitability
are worked out again after every edit; a build shows every reason it was refused.

**Songs keep the order of the list, and their numbers are the curator's** (2026-11-30). A song is
moved up and down the list (buttons, or Alt with an arrow key on its row) without its number
changing, and "Renumber 1–N" numbers them 1, 2, 3… in the order listed, so a songbook can be put in
order first and numbered once. Numbers stay unique: a move keeps them, a renumber makes a fresh run,
and typing a number already used is refused.

**Paths are picked in native dialogs in the Builder's window, and can always be typed**
(2026-11-30). The spec to open or create, a folder of songs or the songs themselves, and the
package to write each have a Browse button that opens the platform's own open or save dialog over
the window. A browser tab cannot open one, so with `--browser` (and on Linux) the buttons are not
shown and the boxes are typed into, as they always can be.

**The Builder has an icon of its own: note bars falling onto piano keys** (2026-11-30), drawn
for PianoMachine rather than taken from KaraokeMachine, so the two products' builders, often open
side by side, are told apart at a glance. It is in the Windows executable and on the window.

**Changed 2026-12-01**: the spec-based program described above is now the **PM Spec Editor**
(`pm-spec-editor`), kept for editing one song's parts; the **Package Builder** is the curation tool
below. The window, the loopback server, in-process test play and the icon carry over to it.
**Changed again 2026-12-01**: the Spec Editor is [retired](#the-spec-editor-is-retired), its
per-song editing moved to the Builder's song page.

## The Package Builder curates a folder, as KaraokeMachine's does

**The PM Package Builder works exactly as KaraokeMachine's package builder: it is pointed at a root
folder of MIDI and KAR files, keeps its own database there (`pm-package-builder.pmbuild`), scans
every file, and curates from the songs it found: browsing and filtering them, rating and filing
them in favorites, and building packages from them** (2026-12-01).

- **The same layout and the same dark pages**: KaraokeMachine's header, its banded filter bar with
  the A–Z strip and the chips, its pager, its row buttons and its curation tabs, its Open page
  (recent folders, a folder browser, a typed path), and its Scan, Favorites, Packages, Folders,
  Duplicates, Lyrics and Settings pages, in that order, which follows the work.
- **The database is the document**: a `.pmbuild` opens the folder it sits in; the tool reopens the
  folder opened last. The tool never writes to the songs; packages go to `_pmout` in the root.
- **A song is the hash of its bytes**, so identical copies are one song with several files; files
  that play the same notes are grouped and the best shown (highest suitability, then most copies),
  undone by *Every version*. Nothing is reviewed.
- **What PianoMachine scores replaces what KaraokeMachine scores**: the scan suggests each song's
  parts and scores how well they separate; the list shows the parts and the suitability where
  KaraokeMachine shows the melody channel and lyric quality.
- **What makes no sense here is left out**: there is no karaoke machine to reach, no video or CDG,
  and a package is one file, so there are no volumes or held numbers.

A song's parts, fixes and transpose are [edited on its page](#a-songs-parts-are-edited-on-its-page-in-the-builder),
and a song [plays on a running PianoMachine](#the-builder-plays-a-song-on-the-pianomachine-app-when-settings-says-so)
when Settings says so.

## A package takes each song's suggested parts until they are edited

**A package built in the Builder gives each song the parts, fixes and transpose a curator gave it
on its page, and the ones the Builder suggests where nobody did: the suggested parts, the
automatic fixes and no transpose** (2026-12-01; until the song page could edit them, every song
took the suggestion). They are scored with the curator's rating as the package is built, and a
song without parts, with a problem in its parts, or whose file is no longer on the disk, stops the
build with every reason listed.

## A song's parts are edited on its page in the Builder

**The Package Builder's song parts page edits a song's parts, fixes and default transpose, as the Spec
Editor did: renaming a part and changing its instrument, editing its selectors, splitting it by
key, by time or by track, merging two, deleting one, adding a channel and putting the suggestion
back, with test play, solo and mute beside them** (2026-12-01).

**Changed 2026-12-01**: the editing moved from the song page to **a page of its own**, reached by
*Edit the parts* on the song page and by ♫ on every row of the song list: the editor is the
largest thing the Builder shows, and it crowded out the song's other facts. **The song page only
shows the settings**: the parts (name, instrument, notes, keys, channels, tracks), the problems,
the fixes and the transpose. **The parts page sends the song to the PianoMachine app** with the
parts, fixes and transpose it shows (every edit is already saved, so these are what a package would
hold), whichever way Settings' "Where songs play" points, since trying a part on the instrument is
what the page is for; whatever plays in the Builder stops first.

- **The edits sit beside the suggestion**: the scan's parts and fixes are kept as found and the
  curator's are stored apart, none meaning "the suggestion". A scan, even one re-analyzing
  everything, never touches an edit; *Back to the suggestion* clears the song's edits to its parts
  and fixes.
- **Edits belong to the song**, the hash of its file, and so to every package holding it: the same
  file gets the same parts everywhere. Parts per package are left out until a need shows; a
  learner wanting a line the curator's parts folded away has
  [the app's switch to parts by channel](parts.md#a-packaged-song-can-be-played-by-channel-instead-of-its-curated-parts).
- **Every edit is written at once**, as everything else in the Builder is: the database is the
  document, so there is no Save and no unsaved mark. There is no undo; *Back to the suggestion*
  is the way back.
- **The problems and the suitability are worked out again after every edit, and stored**: the
  lists, sorts and filters see the edited parts, and a scan scores an edited song with its edits.
  The lyrics suitability stays as the scan found it: it reads the words and the notes, not the
  parts.
- **After an edit, a song playing here reloads where it was**, with solo and mute starting again,
  since the parts they named may have changed.
- **The lists mark a song whose parts were edited**, and a filter tells edited songs from those
  still on the suggestion, so a curator sees what nobody has looked at yet.
- **Parts can be copied from another version of the song**, the near-identical files grouped with
  it, and the copy is refused, with why, when a selector names a channel or a track this file does
  not play.
- **The words on the page are the Builder's**: channels are numbered 1–16 as on its other pages,
  and the names a split gives ("low", "high", "from 1:23") are said in the page's language.

## A song's page is in tabs, as KaraokeMachine's is

**The Builder's song page shows one subject a tab: Details (the song's facts and its suitability),
Parts (the parts, fixes and transpose, with *Edit the parts*), Files (its files and other
versions), Filing (its favorites and packages) and Lyrics (the lyrics suitability, the sung line,
the chords and the words); Details is the one open** (2026-12-13). Stacked down one page, the
panels read as a sequence when they are things somebody comes to the page for one at a time, and
the parts and the words pushed everything after them out of sight. The tabs are KaraokeMachine's
(the shared `.songtabs` of `sm-web-static`, with the same names), and Parts is PianoMachine's own
tab, its rule in the Builder's `parts.css`.

## The Spec Editor is retired

**The PM Spec Editor is removed once the Package Builder edits a song's parts** (2026-12-01): it
was kept only for that, and two tools editing parts in two places (a spec, the Builder's database)
would split a curator's work. `pm-pack spec` and `pm-pack build` stay, for packages made from a
spec on the command line.

## The words are scored apart, and never move the suitability

**A song's words get a second score, the lyrics suitability, 0–10, which the suitability never
counts** (2026-12-01): PianoMachine is for playing along and needs no words, so an instrumental must
not rank below a song with lyrics, yet a curator choosing songs to sing along to while playing wants
to see how good the words are. It is KaraokeMachine's lyric rubric, unchanged: **lyrics** (0–3:
none, a business card, a chord chart, words that stop early or are over in under 45 s score 0; a
line at a time 1; thin words, or a file that spaces every syllable or none, 2; otherwise 3) and
**sync** (0–3: the share of syllables within 120 ms of a note), their sum scaled from 6 to 10, with
KaraokeMachine's warnings. Sync is measured against every melodic channel, KaraokeMachine's answer
when it finds no melody channel, even where [the sung line](#the-builder-shows-which-channel-plays-the-sung-line)
is found: the rubric stays KaraokeMachine's either way.

**A song whose words no single part plays is flagged, not marked down** (2026-12-01): a backing
track whose tune was left to the singer, such as many karaoke files, gets the `no_melody` lyrics
warning. It fires when no single melodic channel has a note under at least half of the syllables,
and only when the words land on the music, so `poor_lyric_sync` does not fire too. Neither score
moves. The suitability rates playing along, and someone learning the bass loses nothing when the
vocal line is missing. Sync is unchanged because it is KaraokeMachine's rubric. The Lyrics filter's *no part plays them*
finds these songs, for a curator who wants the tune in a package or wants to leave it out.

The Builder shows it beside the suitability: a Lyrics column on the song lists, a sort and a filter,
and on the song page its two components and warnings. **Every package stores it** beside the
suitability, as `lyrics_suitability` (2026-12-01), from the words as the package will read them.

## The Builder shows which channel plays the sung line

**The scan finds the channel that plays the tune of the words, KaraokeMachine's melody channel, and
the song page shows it** (2026-12-01). It is KaraokeMachine's detection, copied whole: several
signals must agree (notes on the syllables, a track named for the melody or voice, one note at a
time, a singable range) and the winner must stand clear of the runner-up, or nothing is claimed and
the page says why. It is read from the file at every scan, not imported from a `.kmbuild`: the file
is where KaraokeMachine finds it too, and a folder KaraokeMachine never curated gets it as well.

The song page says it under the lyrics suitability (*Sung line*: the channel, how sure, from which
signals) and marks the suggested part that plays that channel. **It is shown and decides nothing**,
as in KaraokeMachine: it moves neither score, and a package and the app are unchanged. It is kept
so a curator can see which part carries the tune, and for whatever comes to use it next, such as
naming that part or finding the backing tracks it is missing from.

## The Builder counts a song's chords for picking songs, and stores none

**The scan measures how a song's chords would show on the player's piano rolls, and the Builder
filters and sorts by it** (2026-12-02): how many chord marks the file carries, how much of the song
the suggested part naming chords longest names them (detected as the rolls detect them), and, where
the file carries a chart, how far that part's chords agree with it on root and major or minor. The
Songs page filters by *Chords* (shown over 90% of the song, the file has a chart, detection agrees
with the chart 70% or more, shown under half of it) and sorts by *Chords shown*; the song page says
all three. The bar for *shown* is high because most karaoke arrangements hold a part that comps:
half of a sample of 200 files named chords over 93% of the song, and nine in ten over 66%.
It is for picking songs whose chords will show well, such as a songbook for comping.

Remeasured 2026-12-03, after
[a part that plays chords is named wherever it sounds](display.md#chords-can-be-shown-on-the-piano-rolls-from-the-chart-or-detected-per-part):
over 1,196 files, the median song names chords over 95% of its length, against 86% before, and
three songs in five over 90%, against two in five. The bar for *shown* is left where it is: it
asks for a part that comps the whole song, and more songs now have one. A scan reads a song again
when the detector changes, so the stored numbers follow (`ANALYSIS_REVISION`).

- **Shown, never scored**: as the sung line, it moves no suitability and changes no package.
- **No chords are stored, in the database or a package**: the player detects them as a song
  loads (a few milliseconds a song, every part), so they follow the parts as edited, the song as
  transposed, and every improvement of the detector, where stored ones would go stale. Should a
  curator ever correct chords, those would be a manifest field of their own, the curator's, with
  the file's marks and then detection beneath them.
- **Measured on the suggested parts**: a curator's own parts may name more or less; the next scan
  does not see them.

## The Builder says how far a song's detected chords can be believed

**The scan keeps a confidence, 0 to 100, for the chords detected over all of a song's parts
together**, those of its [chord sheet](display.md#the-lyrics-can-be-a-chord-sheet) (2027-01-01).
The song page says it, as *mostly right* (85 and over), *needs checking by ear* (75 and over) or
*often wrong*, and the Songs page's *Chords* filters by the first and the last. The player says the
same over the sheet.

- **Why**: a band picking a song for a rehearsal wants to know whether its sheet will be right, and
  nothing said so. The person asked whether a score could, and for it to come first.
- **It rates the detection, not the song**: it is the detector's own doubt, so it needs no chart,
  and it costs one detection. In songs that do carry a chart it follows how right the chords are
  better than any other measure tried
  ([the research](../research/chord-detection.md#how-sure-the-detector-is)).
- **The app's song list shows it too**, as **Chords** beside *Play* and *Sing*, 0 to 10 as they are
  (2027-01-01), asked for on trying the sheet. The percent's tenth is rounded so that 9 is *mostly
  right*, 8 *check by ear* and 7 *often wrong*; a song with its own chart gets 10. **The app works
  it out** as it checks that each song plays, and a package does not say it: songs packaged before
  get it, and it follows every improvement of the detector.
- **Apart from *Chords shown***, which says how much of a song the lanes name chords over in one
  part. A song can show chords all through and have many of them wrong.
- **Shown, never scored**, as the other chord stats: it moves no suitability and changes no
  package.

## The curator's rating is the Builder's "Your score"

**KaraokeMachine's *your score*, 0–10, is the curator's rating that the suitability takes as its
fifth component** (2026-12-01): setting it on a row scores the song again at once and clears the
"not rated" warning, and a package stores it as the song's rating.

## The Builder's pages are translatable

**Every word the Package Builder shows comes from a message catalog, in US English and Brazilian
Portuguese, as KaraokeMachine's surfaces do** (2026-12-01): Fluent catalogs (`pm-locale`, a copy
of `km-locale`), keys in the markup, plurals chosen by the catalog. The pages speak the language
chosen on Settings (remembered for the person, not the folder), else the browser's, else English.
Song titles, artists, folders and tags are data and are never translated. The PianoMachine app
became translatable the same way (2026-12-02); see
[The app speaks a language chosen in it](interface.md#the-app-speaks-a-language-chosen-in-it).

## The Builder plays a song on the PianoMachine app, when Settings says so

**The row's ▶ plays where Settings says: here, in the Builder (the default), or on a running
PianoMachine app** (2026-12-01), as KaraokeMachine's Builder plays a song on its karaoke machine.
On the app, the song shows and plays with what a package would give it (the suggested parts, the
fixes, the transpose), so a curator tries it where it will be played; the app's window comes
forward.

- **A choice, never a fallback.** An app that does not answer is said in the toast ("not answering
  at …: start it and turn on Playing from outside in its Settings, or play here instead"); the
  Builder does not quietly play the song itself. A song heard from the wrong place looks exactly
  like a ▶ that worked, which is why KaraokeMachine's header names its machine, and why this one
  does too: "▶ here" or "▶ PianoMachine", linking to Settings.
- **The song is always sent, never named by its path.** KaraokeMachine hands a machine on the same
  computer a path because a video is hundreds of megabytes; a MIDI file is kilobytes, so one route
  serves every address and the app never reads the curated folder.
- **Where it plays and the app's port are kept in the folder's database** (2026-12-03), as
  KaraokeMachine keeps its machine's address. **A port, not an address**: the app serves the
  loopback address alone, so the only thing that can differ is the port `--api-port` moved it to;
  empty is [the default](repository.md#pianomachine-never-uses-karaokemachines-ports).
- **Settings asks the app nothing** (2026-12-03). It used to say whether the app answered, which
  needed the `discover` route; with the API off until the player turns it on, a page saying "not
  answering" would mostly be reporting an app that is not running yet. The ▶ says it at the moment
  it matters, and the route is gone.
- **Test play in the Builder stays**, for a curator with no app running.

## The Builder sends packages to a song library, never to an app

**A package's page has *Send* beside *Build*: it builds the package and sends it to the song library
chosen in Settings, with the library's code** (2026-12-15, the person's). The library, `pm-library`,
then has it for every device that uses it ([the song library](library.md)).

- **A library only, never an app.** A library is the one place on the home network that holds
  packages for every device; sending to one app at a time is not wanted, and would reverse the
  rule above that the Builder reaches an app on this computer only. So ▶ Play stays as it is, a
  port on the loopback address, and a library is never offered Play: it has no screen and no sound.
- **Chosen once, in Settings, and kept in the folder's database** with its id, its name and its code,
  as KaraokeMachine's Builder keeps its machine and as where ▶ plays is kept. Settings lists the
  libraries found on the home network (`_pmlibrary._tcp`, and a sweep of this computer's networks at
  the library's port), and has an address box (`192.168.1.20`, the port then 7372) and the code.
- **Asked before it is kept, and nothing is written for one that refuses**: what answers must say
  `pm-library` on `/api/v1/discover`, so an app given by mistake is said to be one; a library
  picked from the list must answer with the id it was found under; and it must take the code. A
  wrong or refused code is said plainly, and the code box asks for it again.
- **Anchored on the library's id**: a library that answers somewhere else is looked for by its id
  on the home network and followed there, as KaraokeMachine's Builder follows its machine; another
  library at the old address is never taken for it.
- **Send builds every time**, into the file Build writes: the Builder does not track whether a
  package changed since its last build, a build of MIDI files is quick, and a library given an
  older file than the page shows is the mistake this avoids.

## Song names and favorites are imported from KaraokeMachine, and imported favorites are read-only

**The Package Builder imports the titles, artists, languages and notes typed in a KaraokeMachine
`.kmbuild`, and the favorites the curator ticks, with their songs; a favorite imported is marked
with the file it came from and cannot be changed here: no song is filed in it or taken out, and it
is not renamed or made a working list** (2026-12-01). The same person curates the same corpus in both tools, and should not type a name or
file a song twice. KaraokeMachine stays where those decisions are made, so an imported list follows
it rather than forking from it.

- **Songs are matched by their bytes.** KaraokeMachine's song id is the SHA-256 of the file cut to
  16 bytes, the start of this database's id, so a song is found whatever its folder or file name.
  A song only KaraokeMachine knows is counted and said, never created.
- **The `.kmbuild` is only read.** Settings offers the one imported from last, else the one in
  the same folder, and takes any path.
- **A song's fields fill blanks, unless the run is asked to overwrite**, field by field, as
  KaraokeMachine's restore does; overwriting asks first. A field KaraokeMachine never set is never
  touched, and a language that is not a language code is left out and counted.
- **The curator ticks which favorites to import.** Settings lists KaraokeMachine's, with how many of
  each one's songs this folder holds; the lists imported before start ticked, and before any was,
  every list with a song here. A list not ticked is left as it is.
- **An imported list is the same list on every import**: it keeps KaraokeMachine's own id for it
  and the file, so importing again replaces its songs and working-list mark, and follows a rename
  made there.
- **An imported list's name is KaraokeMachine's after `KM: `**, and a favorite made here cannot
  start with `KM:` (in any case), so the curator's own lists never clash with imported ones, and
  the list says where it came from wherever it is shown. A list imported before the prefix gets it
  on the next import. A KaraokeMachine favorite none of
  whose songs are in this folder (its videos) is not made. A list deleted in KaraokeMachine stays
  here until deleted, and the result names it: a package may be sourced from it.
- **An imported favorite can be deleted**, which leaves its songs; the next import brings it back.
  It can source a package like any other.
- **Not imported (yet)**: the curator's rating, which rates singing along, not playing along;
  tags and merges, which could follow the same way.
- **Songs thrown away in KaraokeMachine are never imported as thrown away**: a song is thrown away
  there for what it is to sing, and here it is judged by what it is to play. Nearly all of them
  were thrown away for having no words (184,000 of 192,000 on the curator's corpus, deleted by
  their karaoke score), and most of the rest for a language not sung; for playing along, 82% of
  the wordless ones and 92% of the others separate into parts well (suitability 7 or more),
  against 91% of the songs kept. They are most of what this tool curates.
