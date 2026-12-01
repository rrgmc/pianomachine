# PianoMachine

Learn to play songs from MIDI and KAR files, on any instrument. Notes fall toward a keyboard in time
with the music, each pitch in its own color. Pick the parts you want to play yourself, mute the
ones you want silent, and the rest of the song plays along as your accompaniment.

> **Status: early.** Pick a song from your `.pmpkg` packages, or open any MIDI or KAR file, and it
> plays through a SoundFont (one comes with it) while its notes fall onto a keyboard; each part can be taken over, the
> song slowed down, looped and transposed, and its lyrics follow along. Built with MIDI, it plays
> through an external synthesizer and marks the keys you press. The PM Package Builder makes
> packages. The rest below is still to come; the design is in
> [`docs/decisions/`](docs/decisions/README.md) and the milestones in
> [`docs/plans/v1.md`](docs/plans/v1.md).

## Installing

From the release after 0.3.0, each [release](https://github.com/rrgmc/pianomachine/releases) holds
every program (the app, the PM Package Builder, the PM Spec Editor and `pm-pack`), in the carrier
each platform expects:

| Platform | File | |
|---|---|---|
| Windows | `pianomachine-setup-<version>-windows-x86_64.exe` | the setup program: installs for you alone, no administrator; tick what you want |
| Windows | `pianomachine-portable-<version>-windows-x86_64.zip` | every program in one folder, nothing installed |
| macOS | `pianomachine-setup-<version>-macos-<arch>.pkg` | the installer, notarized: the programs go in Applications |
| Debian, Ubuntu | `pianomachine_<version>-1_amd64.deb` (or `_arm64`) | `sudo apt install ./pianomachine_<version>-1_amd64.deb` |
| Other Linux | `pianomachine-<version>-x86_64-unknown-linux-gnu.tar.gz` (or `aarch64`) | unpack anywhere; `./install.sh` adds the menu entries |
| Linux | `pianomachine-portable-<version>-linux-x86_64.tar.gz` (or `aarch64`) | every program in one folder, nothing installed |

Installed, **double-clicking a `.pmpkg` song package adds it to PianoMachine**, and a folder's
`.pmbuild` opens in the Package Builder (the Windows setup program asks, ticked by default). MIDI
and KAR files keep opening with whatever opens them now; drop one on PianoMachine's window, or
give it on the command line, to play it. A portable copy or the tarball associates nothing until
you run `pianomachine --register` and `pm-package-builder --register` (`./install.sh` runs both);
`--unregister` takes them back.

## Trying it

It needs a Rust toolchain, CMake and a C compiler (SDL3 is built from source). It plays out of the
box with the General MIDI bank that comes with it, GeneralUser GS, and says so on the screen.
With no bank set it also downloads the recommended Colombo SoundFont (262 MB) into its data folder
and changes to it when it is ready; later starts use it at once (`--no-download` turns that off).
Any General MIDI `.sf2` can be set instead. With
[Task](https://taskfile.dev) installed:

```sh
export PM_SOUNDFONT=/path/to/bank.sf2   # optional
task run SONG=/path/to/song.kar
```

or `cargo run --release -p pianomachine -- --soundfont bank.sf2 song.kar`. A file can also be
dropped onto the window. **Space** plays and pauses, **Left** and **Right** move five seconds,
**Home** goes back to the start, **Esc** goes back to the song list. If the audio device changes
(headphones connected or removed), the sound moves to the new one; if none opens, or it was missing
from the start, the song waits where it was and **Space** tries the device again. `task` lists everything else
that can be run. Keys and falling notes are labeled with their note name (C, D, E...), stacked (C over #)
where the name is too wide for its key or note; **K**, or the Names button, hides the names on the
falling notes (`--note-names off` at the start); **Shift+K**, or the Repeats button, names only
the first of a run of the same note in a part (`--repeated-names off` at the start). **Z**, or the
Auto-fit button, fits the keyboard to the part of the song being played instead of the whole song,
in sections of at least fifteen seconds, so the keys get wider where the notes stay close together
and the keyboard does not keep changing (`--auto-fit on` at the start; off by default). A change
falls toward the keyboard as a blue line, with arrows showing which way each end will move, and
the keys then slide smoothly to the new range. Each C on
the keyboard carries its octave number (C4 is middle C) in small digits above its letter. A note keeps its color while it sounds, edged in a lighter shade of it; a muted part, or one left out of a solo, lights nothing. The two small lines under the title list every key.

### Every program in one folder

```sh
task dist:bin          # dist/bin/<platform> and dist/bin-console/<platform>
task dist:bin ZIP=1    # ...and a versioned archive of each
```

builds the release and gathers the app, the Package Builder, the Spec Editor and `pm-pack` into one
folder, with nothing to install: the instrument bank and the pages are inside them. On Windows,
`dist/bin` holds the ones to double-click, which open no console beside their window, and
`dist/bin-console` their `-console` twins, which print `--help` and the log to the terminal.

The release carriers are built from those folders, with the same scripts the release workflow runs:
`task dist:windows` (the setup program, tested by installing it into a scratch folder, and the
portable copy; needs [Inno Setup 6](https://jrsoftware.org/isinfo.php)), `task dist:linux` (the
`.deb`, the tarball and the portable copy, built and checked in Docker), and `task dist:macos` (the
`.pkg`, unsigned, for the Mac that built it). See
[`docs/architecture/releases.md`](docs/architecture/releases.md).

### Songs and packages

Started without a song, PianoMachine opens on the song list: every song of every `.pmpkg` package
it finds. Type to search titles and artists (case and accents do not matter), move with the arrows,
Page Up/Down or the mouse wheel, and press **Enter** or click to open a song; **Esc** clears the
search, then quits. Songs that cannot be played (a damaged file, one with no notes) are found in
the background once the app has started, and shown dimmed and marked unplayable, with the reason
when selected. Packages are read from the `packages` folder of PianoMachine's data folder
(`%APPDATA%\PianoMachine` on Windows, `~/Library/Application Support/PianoMachine` on macOS,
`~/.local/share/pianomachine` on Linux), from folders given with `--packages DIR` and from the
`PM_PACKAGES` path list.

A package holds songs with their parts as a curator defined them, and the **PM Package Builder**
makes one (below). For scripts, `pm-pack` does the same from the command line: it writes a spec for a
set of files with suggested parts (one per instrument, merging channels that play the same one and
splitting a channel whose instrument changes), you edit the parts (rename them, or split a channel
with `keys`, `track` or `time_ms` ranges), and it builds the package:

```sh
task pack -- spec songs.json first.kar second.mid
task pack -- score songs.json
task pack -- build songs.json songs.pmpkg
task pack -- describe songs.pmpkg
```

`score` rates each song from 0 to 10 for how well it suits PianoMachine (a full arrangement, one
instrument per channel, parts that are whole channels and fit their instrument's range, and your
rating, given in the spec as `"suitability": {"rating": 8}`), with the reasons, and its words from 0
to 10 for singing along (the lyrics suitability, which never counts toward the first); `build` stores
both in the package. A song's `fixes` (KaraokeMachine's: mute a channel, ignore its bank select,
force its program, recenter a stray pitch bend) and its `default_transpose` are applied when it
plays; `spec` adds the bank-select fix itself where a file needs it.

### The PM Package Builder

```sh
task builder DIR=/path/to/songs -- --init   # start curating a folder of MIDI and KAR files
task builder                                # the folder opened last (-- --pick to choose)
```

The curation tool, laid out as KaraokeMachine's package builder: point it at a folder and it keeps
its own database there (`pm-package-builder.pmbuild`; giving the tool a `.pmbuild` opens its folder), never
touching the songs. Its pages are at `http://127.0.0.1:7371/` (`--port` for another). **Scan** reads every MIDI and KAR file (again only when one changes), suggests
each song's parts and scores how well they separate. **Songs** lists them with KaraokeMachine's
filter bar (words, artist, A–Z, suitability, lyrics suitability, your score, parts, language, tags,
lyrics, favorites, copies, newest, every version, in no package, thrown away), a pager, and on each
row: ▶ to hear it with its suggested parts, ☆ to file it in a favorite, ✎ to rename it, its language and your 0–10
rating (part of its suitability). Beside the suitability, each song shows a **lyrics suitability**:
how well its words serve singing along, rated as KaraokeMachine rates them, which never counts
toward the suitability; a backing track, whose words no part plays, is flagged and can be filtered.
A song's page also says which channel plays the sung line, found as KaraokeMachine finds it, and
marks the part that plays it. The tabs above the list act on the ticked songs or on everything
the filter matches: put them in a favorite, add them to a package (or make one from the filter),
tag them, set their language, throw them away. **Favorites**, **Packages** (sourced from favorites,
numbered, built to a `.pmpkg` in `_pmout` with each song's suggested parts), **Folders** (songs and
mean suitability per folder), **Duplicates** (identical files are one song; songs playing the same
notes are grouped, the best shown), **Lyrics** (search the words) and **Settings** complete it. It
speaks English or Brazilian Portuguese: the browser's language, or the one chosen on Settings.
Settings also imports the song names, languages, notes and chosen favorites typed in
KaraokeMachine's Package Builder (its `.kmbuild`); an imported favorite is named `KM: …`, follows
KaraokeMachine's, renames included, and is not changed here.
Editing a song's parts is still the Spec Editor's, below.

**▶ plays here, or on PianoMachine.** On Settings, "Where songs play" sends a song from its row to a
running PianoMachine instead, which opens it with its suggested parts, fixes and transpose and plays
it, so you try it where it will be played. The header says which (▶ here, ▶ PianoMachine). The app
listens for this on `127.0.0.1:7370`, from this computer only; `--api-port N` moves it and
`--no-api` turns it off.

### The PM Spec Editor

The first builder, kept for editing one song's parts by hand until the Package Builder does it.

```sh
task spec-editor                 # the start page: open a spec or make a new one
task spec-editor SPEC=book.json  # straight to a spec
```

or `cargo run --release -p pm-spec-editor --features desktop -- [--soundfont bank.sf2] [book.json]`. It
opens in a window of its own on Windows and macOS (WebView2, which Windows 11 has, or WKWebView), and
in your default browser on Linux or with `-- --browser`; it serves only this machine (`127.0.0.1`).
The window has its own icon. In it, **Browse…** buttons pick the spec, the songs and the package file in the system's
file dialogs; in a browser the paths are typed. Make a new spec by picking MIDI and KAR files from a
folder: every song gets suggested parts. Move
songs up and down the list (**Alt+Up**, **Alt+Down**) and **Renumber 1–N** in that order. Then,
song by song, set its title, artist, language, tags, default transposition and your 0–10 rating,
its fixes, and its parts: rename them, change their program, split one by key, by time or by track,
merge two, add or delete one, edit their selectors, or put the suggestion back. A channel table
shows what each channel and track plays (programs, notes, key range, polyphony, and which parts take
them). Press **Play** (or **Space**) to hear the song as the package will play it, with **Solo** and
**Mute** on each part and on the notes no part takes; edits are heard at once. Problems (parts that
overlap or select nothing, a missing file) and the suitability score update after every edit.
**Save** (Ctrl+S) writes the spec; **Build package** writes the `.pmpkg`, or lists every reason it
was refused. Sound needs `PM_SOUNDFONT` or `--soundfont`; without it everything else works.

Text is drawn in a system font (Segoe UI, Helvetica or DejaVu Sans); set `PM_FONT` to a `.ttf` file
to use another. Japanese, Korean, Chinese and Thai are drawn in a system font for that script where
the main one lacks them: MS Gothic, Malgun Gothic, Microsoft YaHei and Leelawadee UI on Windows,
Hiragino or Apple SD Gothic Neo and Thonburi on macOS, Noto Sans CJK and Noto Sans Thai (or TLWG
Loma) on Linux if they are installed.

### Parts

The parts list, top right, has the package's parts, or for a loose file one part per MIDI channel
named by its instrument, with four switches each. **Play**: press the part's number, or click its
name, and its notes fall; only the parts you play are drawn. **Mute**: press **Shift** with the number, or click its Mute box, and it
goes silent. They are separate, so you can play along with a part still sounding as a guide, or mute
it and carry it alone; right-click the Play box (or the name) to play and mute the part at once (and again to undo both). **Solo**: press **Ctrl** with the number, or click its Solo box, to hear only
the soloed parts; right-click the Solo box to solo and play the part at once (and again to undo both). **0** plays none (every note is then drawn dimmed, except those of hidden parts), **Shift+0** unmutes all,
**Ctrl+0** unsolos all, **Tab** hides the list (and the control strip). Parts past 9, like any other, are reached with the list's cursor: **Page Up**
and **Page Down** move it, **Enter** plays the part under it, **Shift+Enter** mutes it and
**Ctrl+Enter** solos it. **2nd**: press **Alt** with the number, click its 2nd box, or
**Alt+Enter** on the cursor, and the part's notes fall on a second piano roll right of the first, so
a part with many notes does not get in the way of the others; each roll shows only the keys its own
parts play (of those, the parts you play, so the keys are as wide as the parts allow), and a roll with none of the parts you play shows its own notes dimmed. Right-click a part's 2nd box to
put every other part on the second roll and leave that one alone on the first (and again to put
them all back on one roll). Right-click a
part's Mute box to mute it and hide it too (the box is crossed): while you do not play it, its notes
are not drawn at all. A plain click only mutes.
**Alt+0** puts every part back on one roll. **R**, or the **Reset** button at the
top of the list, puts every part back as the song opened: none played, muted or soloed, one roll,
and every drum lane sounding. A list too
long for the window scrolls with the cursor or the mouse wheel. A light beside each name lights
while the part has a note sounding, so you can see which parts are playing; **N** turns the lights
off and on. With the colors by part, each name is drawn in its part's color. Drums fall in a strip of lanes left of the keyboard, one lane per kind of
drum (hi-hat, snare, kick, toms, cymbals, other), each in its own color whatever the colors, onto pads that show a picture of the drum and light as they are hit; a strong hit falls lighter, with a white line along its top, and a soft one darker. The strip shows while a
part with drums is played; **D** (or `--drums`) keeps it shown whenever the song has drums, with
the drums of the parts you are not playing falling dimmed, to keep time by. Click a pad to mute that drum in every part, and right-click it to solo it: while any drum is
soloed, the others are silent. A silent pad is dark, and a soloed one is framed in blue. When
the keys need the room, the lanes get narrower.
Drums are not only on channel 10: a song that makes another channel a drum part with Roland GS's
"Use for Rhythm Part" message has those drums played as a drum kit and falling in the lanes too,
not played as a piano on the keyboard.

### Practice

**-** and **=** slow the song down and speed it up, in 5% steps from 25% to 150%; the notes fall at
the same pace as the sound. What is set is shown at the top right. `--speed 75` starts at 75%.
**A** marks the start of a loop and **B** its end: the song goes back to A each time it reaches B,
and **Home** goes to A. **Backspace** clears the loop. `--loop 30,45.5` starts with a loop from
0:30 to 0:45.5. **Up** and **Down** transpose by a semitone,
up to an octave either way (drums stay as they are), and the notes fall onto the keys they now sound
on; `--transpose -2` starts two semitones down. Playing from the start or from A counts a bar of
clicks in first (**Shift+M** turns that off); **M** turns on a metronome that clicks every beat,
the first of each bar higher. Both follow the song's own tempo and time signature, at the speed
set. **[** and **]** make the click quieter and louder (10% to 200%); `--click-volume 60` starts at
60%.

The same aids are on buttons in a strip under the help, for the mouse: speed and transpose − and
+, the loop's A, B and "No loop", the metronome and count-in (lit when on), the lyrics, the note
names, and the color schemes (the one in use lit). Beside them a seek bar shows where the song is, and the loop; click it, or drag along it,
to move. **Tab** hides the strip with the parts list.

### Colors

**F1** and **F2**, or the Pitch and Part buttons, choose how notes are colored: by pitch class
(every C one color, every F another) or a color per part.
`--colors part` starts with one.

### MIDI

MIDI is optional at build time. Build or run with the `midi` feature:

```sh
cargo run --release -p pianomachine --features midi -- song.kar
task run-midi SONG=song.kar -- --midi-out "Roland" --midi-in "Keystation"
task midi-ports                  # what MIDI outputs and inputs there are
```

**O** cycles where the song plays: the built-in synthesizer, then each MIDI device (a hardware
synthesizer, module or keyboard; the system's own software synthesizers and loopback ports are
passed over, and the list below has them). Timing, mutes, speed, the loop and transpose are the
same either way, and the count-in and metronome click move with the song: on a MIDI device they
play as a wood block on the drum channel. **I** cycles the
MIDI input: the keys you press on it are marked on the on-screen keyboard with an outline and a bar,
over the color of the note the song plays there. Nothing grades what you play. **T** turns thru on:
what you play on the input sounds with the song (useful with a keyboard that has no sound of its
own; it plays on the channel the keyboard sends, with the song's instrument there; when the
input is also the output, the keyboard sounds its own keys and thru holds back, saying "Thru (same
device)"). `--midi-out
NAME`, `--midi-in NAME` (a name or part of it, any case) and `--midi-thru` set them at the start.
`--midi-in-channels 1-4` reads only those input channels; a Yamaha arranger is read on 1 to 4,
its hands, by itself, so its style does not light keys.
Over a slow link such as Bluetooth MIDI, busy songs can drag; **W** (or `--midi-thin`) leaves
out repeated controller values and runs of pitch bends that change nothing audible, so they keep
time, and the top right says "Thin". The output is put in General MIDI mode when it opens and
again at every new song, so a Yamaha or Roland keyboard plays channel 10 as drums and no song
inherits the effects, tuning or drum settings of the one before. The
top right always says where the song plays. **Shift+O** and **Shift+I**, or a click on "Out:" or
"In:" there, open a list of the outputs or inputs: pick one with the arrows and **Enter**, or a
click; **Esc** closes it. If the output is unplugged, or is a keyboard that sends Active Sensing
and is switched off, the song carries on with the built-in synthesizer and switches back when it
returns; an unplugged input stops marking keys, and
ends the notes it was playing through, until it returns. A build without the feature has none of this and needs no MIDI library.

### Lyrics

A KAR or MIDI file with lyrics shows them in a line of their own above the falling notes, never
over them: the line being sung on one side and the next on the other, alternating left and right
(a line too long for half the screen is shown alone), the words turning amber as they are sung. What the file carries that is
not sung is left out: a sequencer's credits and contact details, publishers' notices, and chord or
key notation; words written all in capitals are shown in sentence case. Words in Cyrillic, Greek,
Japanese, Chinese, Korean and other non-Latin 8-bit encodings are recognized and drawn, and a
package can name a song's encoding where they are not. Polish, Czech, Slovak, Romanian, Croatian,
Turkish, Lithuanian and Latvian 8-bit encodings are told apart from Western ones by their letters;
in a package, a song's language does it for short files, and for Hungarian and Estonian, whose
letters read as Western ones. **L** hides and shows
them, giving their line back to the notes; `--lyrics off` at the start.

## What the first version will do

- **Play a song with falling notes**, using a built-in SoundFont synthesizer. A small bank comes with
  it so it plays out of the box, and the recommended Colombo soundfont is downloaded on first
  start. *Built.*
- **Pick parts to play and to mute while the song plays.** A part is an instrument as the song's
  curator defined it, even when it is spread over several MIDI channels or moves between them. The
  parts you play are the ones drawn on screen; muting is a separate switch.
- **Practice aids**: slow the tempo, loop a section, transpose, and count in with a metronome.
- **Lyrics**, when the file has them, shown like a karaoke screen.
- **Curated song packages** (`.pmpkg`), each song rated for file quality and for how cleanly its
  instruments can be separated. A loose `.mid` or `.kar` file plays too, with one part per channel.
- **PM Package Builder**, a tool for curators to scan a folder of songs, rate, file and package
  them, listen to them, and define and test their parts. *Curation built; part editing is in the
  PM Spec Editor until it moves in.*
- **MIDI in and out**, optional at build time: play through an external synthesizer, and see the keys
  you press light up on screen. *Built.*

It runs on Windows, macOS and Linux first. It is built in Rust with SDL3, following the approach of
[KaraokeMachine](https://github.com/rrgmc/karaokemachine).

**Checked on macOS** (Apple silicon, macOS 27, 2026-12-01): `task check` passes, the app opens its
window, plays a MIDI file with sound through the bundled bank, and `--screenshot` draws the screen.
MIDI out and in work through a Bluetooth MIDI adapter: a keyboard played what the app sent, and the
keys played on it reached the app.

## Documents

- [`docs/decisions/`](docs/decisions/README.md): why it is the way it is, area by area.
- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) and [`docs/architecture/`](docs/architecture/): how
  it is built.
- [`docs/plans/`](docs/plans/README.md): what is being built, in which milestones.
- [`docs/research/`](docs/research/README.md): investigations, such as the similar apps that
  inspired it.
- [`docs/PLAN.md`](docs/PLAN.md): the original idea.

## Credits

The bundled SoundFont is [GeneralUser GS](https://github.com/mrbumpy409/GeneralUser-GS) 2.0.3 by
S. Christian Collins, under its own license, which allows bundling it:
[`crates/playback/pm-bank/assets/LICENSE-GeneralUser-GS.txt`](crates/playback/pm-bank/assets/LICENSE-GeneralUser-GS.txt).
The Colombo GM GS2 SoundFont it downloads is not part of PianoMachine; its file claims
CC-BY-SA 4.0. PianoMachine itself is MIT.
