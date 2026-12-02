# PianoMachine

Learn to play songs from MIDI and KAR files, on any instrument.

Notes fall toward an on-screen keyboard in time with the music, each pitch in its own color. Choose
the parts you want to play yourself and the ones you want silent; the rest of the song plays along
as your accompaniment. You can slow it down, loop a passage, transpose it, and follow the lyrics.

> **Status: early.** What works today: songs from `.pmpkg` packages or any MIDI or KAR file, played
> through a bundled SoundFont or an external MIDI synthesizer; falling notes; parts you can take
> over; speed, loop and transpose; lyrics; and the PM Package Builder for making packages. The
> design is in [`docs/decisions/`](docs/decisions/README.md) and the milestones in
> [`docs/plans/v1.md`](docs/plans/v1.md).

## Contents

- [Installing](#installing)
- [Getting started](#getting-started)
- [The screen](#the-screen)
- [Parts](#parts)
- [Drums](#drums)
- [Practicing](#practicing)
- [Lyrics](#lyrics)
- [Playing over MIDI](#playing-over-midi)
- [Songs and packages](#songs-and-packages)
- [Making packages](#making-packages)
- [Keyboard reference](#keyboard-reference)

## Installing

Download the file for your platform from the
[release page](https://github.com/rrgmc/pianomachine/releases). Each release (from the one after
0.3.0) has all three programs: PianoMachine itself, the PM Package Builder and `pm-pack`.

| Platform | File | What it is |
|---|---|---|
| Windows | `pianomachine-setup-<version>-windows-x86_64.exe` | A setup program. It installs for you alone and needs no administrator; tick the programs you want. |
| Windows | `pianomachine-portable-<version>-windows-x86_64.zip` | Every program in one folder. Nothing is installed. |
| macOS | `pianomachine-setup-<version>-macos-<arch>.pkg` | A notarized installer. The programs go in Applications. |
| Debian, Ubuntu | `pianomachine_<version>-1_amd64.deb` (or `_arm64`) | Install with `sudo apt install ./pianomachine_<version>-1_amd64.deb`. |
| Other Linux | `pianomachine-<version>-x86_64-unknown-linux-gnu.tar.gz` (or `aarch64`) | Unpack it anywhere; `./install.sh` adds the menu entries. |
| Linux | `pianomachine-portable-<version>-linux-x86_64.tar.gz` (or `aarch64`) | Every program in one folder. Nothing is installed. |

**Once installed, double-click a `.pmpkg` song package to add it to PianoMachine.** Double-clicking
a folder's `.pmbuild` file opens it in the Package Builder. (The Windows setup program asks before
setting this up, ticked by default.)

MIDI and KAR files keep opening in whatever program opens them now. To play one, drop it on
PianoMachine's window or give it on the command line.

The portable copies and the Linux tarball set up no file types on their own. Run
`pianomachine --register` and `pm-package-builder --register` to add them (`./install.sh` does
both), and `--unregister` to remove them.

**An iPad version is being built.** It runs the whole app, but it is not released yet: it is built
from source and installed from a Mac
([`BUILDING.md`](BUILDING.md#the-ipad-app)). On the iPad, songs go in PianoMachine's folder in the
Files app, under `packages`, or open a `.pmpkg` or MIDI file in PianoMachine from the Files app. A
keyboard over Bluetooth MIDI is paired with **Pair…** under Bluetooth MIDI in the Settings panel;
it then shows under MIDI out and in.

To build PianoMachine from source, see [`BUILDING.md`](BUILDING.md).

## Getting started

Start PianoMachine. It opens on the [song list](#songs-and-packages): pick a song, or drop a MIDI or
KAR file onto the window. You can also give a file on the command line:

```sh
pianomachine song.kar
```

| Key | Does |
|---|---|
| **Space** | Play or pause |
| **Left** / **Right** | Move five seconds back or forward |
| **Home** | Go back to the start (or to the loop's start) |
| **Esc** | Go back to the song list (or click or tap the song's name, behind the **‹**) |

**H** (or **?**) opens a sheet of
every key over the song, grouped by what they are for; **H** or **Esc** closes it. When the window
is too small for all of it, the sheet has pages: **Left** and **Right**, or a click on the sheet, turn them. `pianomachine --help`
lists every command-line option.

### Language

PianoMachine speaks English and Brazilian Portuguese. It starts in your system's language when it
has it, and in English otherwise. **Ctrl+L**, on the song list or a song, opens the list of
languages: pick one with the arrows and **Enter**, or a click, and the window changes at once. The
first line goes back to following the system. Your choice is remembered; `--locale pt-BR` (or `en`)
picks one for a single run. Song titles, artists and part names stay as they were written.

Parts PianoMachine names itself after their instrument ("Electric Bass (pick)", "Drums") are named
in the app's language too. **Ctrl+Shift+L** switches them back to their original English names, as
many keyboards list their sounds, and again to translated; your choice is remembered.
`--instrument-names original` (or `translated`) is for a single run.

### Sound

PianoMachine plays out of the box with the General MIDI bank that comes with it, GeneralUser GS, and
says so on the screen. When no other bank is set, it also downloads the recommended Colombo
SoundFont (262 MB) into its data folder and switches to it once it is ready; later starts use it at
once. `--no-download` turns the download off. On an iPad it asks first: tap **Download** on the
notice over the song, or in the Settings panel.

To use another General MIDI bank, pick its `.sf2` file with **Choose…** in the Settings panel;
**Default** goes back to Colombo. For one run, give it with `--soundfont bank.sf2` or the
`PM_SOUNDFONT` variable instead.

The screen stays on while a song plays, and may sleep while it is paused. On an iPad, **Keep the
screen on** in the Settings panel chooses instead: **Never**, **While a song plays** or **Always**.
On an iPad the song also pauses when you leave the app.

If the audio device changes (headphones plugged in or out), the sound moves to the new one. If no
device opens, the song waits where it was; press **Space** to try again.

## The screen

The song fills the window between two bars. The **title row** at the top has **‹ Songs** (back to
the song list), the song's title and artist, the MIDI instruments in use, and four tabs: **Parts**,
**Practice**, **View** and **Settings**. Each tab opens a panel at the right and closes it again;
one is open at a time. The panels sit beside the notes, which narrow to make room; **Pin** in
the Parts panel's header moves every panel over them and back. Over the notes, a panel ends
under its last row, so the notes still fall below it. A panel taller than the window scrolls. The **bottom bar** has
**Restart** (back to the start, or to the loop's start), **Play**/**Pause**, the time, a seek bar
you click or drag along, **Loop**, and the speed, which opens Practice. Messages, such as a sound
problem, show at the top of the notes, with a button when there is something to do about it.

Each key and each falling note is labeled with its note name (C, D, E…). Where the name is too wide,
it is stacked (C over #). Every C on the keyboard also shows its octave number in small digits, so
middle C reads C4.

A note keeps its color while it sounds, edged in a lighter shade. A part that is muted, or left out
of a solo, lights no keys.

- **K** (or **Note names** in the View panel) hides the names on the falling notes. Start with
  `--note-names off` to have them hidden from the start.
- **Shift+K** (or **Name repeated notes** in the View panel) names only the first note of a run of the same note in a
  part; after a rest of a second or more, the note is named again. Start with
  `--repeated-names off` for this.
- **F1** and **F2** (or **Colors** in the View panel) color the notes by pitch (every C one
  color, every F another) or by part. Start with `--colors part` to color by part.

### One part at a time

The screen shows the parts you play. A song opens with the part that has the most notes played.
Clicking a part's row in the Parts panel, or one of its falling notes, selects it. To keep another
part in view, play it on [another piano roll](#more-piano-rolls), beside the one you learn. The
drums are always the last part of a song opened as a file, wherever they start.

If no part is left for you to play, the screen just shows the song falling, which is handy for
watching or listening to it first.

A small picture before each part's name says what kind of instrument it is: keys, mallets,
guitar, bass, strings, voice, brass, winds, synth, drums or effects. The roomiest layout of the
Parts panel shows it.

A small pink note after a part's name marks the part that plays the tune of the words, when the
song has lyrics and the tune can be told apart from the rest (the same detection as
KaraokeMachine's). Songs where it cannot tell show no note.

To see every part fall at once, click **Show every part** under the parts: while it is on, every
part falls, whatever its role, and the button stays lit and says **Showing every part**. The roles
keep their own values and change as usual meanwhile, so you can set up the song while you watch
all of it; click the button again and only the parts your roles say fall. It also colors the notes by
part, so you can tell the parts apart, and puts your colors back when it ends; **Pitch** still
switches to colors by pitch in the meantime.

### Auto-fit

The keyboard fits the passage being played, so the keys get wider where the notes stay close
together. **Z** (or **Fit the keyboard** in the View panel) turns this off, and the keyboard covers the range of
the whole song. To keep the keyboard from changing all the time, it is fitted in sections of at least
fifteen seconds. With several rolls, a roll whose parts have finished, or rest for a long while,
shrinks to one octave, giving its room to the others. Each change falls toward the keyboard as a blue line, with arrows showing which way
each end will move, and then the keys slide smoothly to the new range. Start with `--auto-fit off` to
have it off for one run.

### Your switches are remembered

The metronome, the count-in and its click volume, the lyrics, the note names, the repeated names,
auto-fit, always showing the drum lanes, the activity lights, the colors, the language and the instrument names stay as you last set them, the next time you start PianoMachine. On a computer the window also opens where you left it, at the size you left it; if that place is on a monitor that is no longer there, it opens in the middle of the screen. The
speed, the transpose, the loop and the parts belong to the song, and start afresh with each one;
to keep a setup of the parts, save it as a [view](#views).
They are kept in `settings.json`, in `%APPDATA%\PianoMachine` on Windows,
`~/Library/Application Support/PianoMachine` on macOS and `~/.config/pianomachine` on Linux;
delete it to go back to the defaults. A switch given on the command line is for that run only.

### Fonts

Text is drawn in a system font: Segoe UI, Helvetica or DejaVu Sans. To use another, set `PM_FONT` to
a `.ttf` file.

Japanese, Korean, Chinese and Thai are drawn in a font for that script when the main one lacks them:

| System | Fonts |
|---|---|
| Windows | MS Gothic, Malgun Gothic, Microsoft YaHei, Leelawadee UI |
| macOS | Hiragino or Apple SD Gothic Neo, Thonburi |
| Linux | Noto Sans CJK, Noto Sans Thai or TLWG Loma, if installed |

## Parts

A **part** is one instrument of the song. A package's songs have parts chosen by whoever made the
package; a loose MIDI or KAR file gets one part per MIDI channel, named after its instrument.

The **Parts** panel opens at the right of the falling notes, beside them. **Tab**, or the
**Parts** button, opens and closes it. A song opens with it open. The double arrow beside its
close button makes it **slim**, and back: a narrower panel with the piano rolls, each part's
name, and Show every part, Reset and Views as pictures. The **⋯** button at the end of
a part's row opens a line under it with its roles, roll and Solo; click it again to close it. Open
as many as you like. The app remembers slim or whole, and the pin, for the next time it starts.
Each part has a row with its
number in the part's color, a light, its name, and its **role**:

| Role | Picture | What it does |
|---|---|---|
| **Play** | ▶ play | Its notes fall on the screen and it is silent, so you carry it yourself. |
| **View** | an eye | Its notes fall and it sounds: play along with a guide. |
| **Hear** | a loudspeaker | It sounds, but its notes do not fall. |
| **Off** | a circle struck through | It neither falls nor sounds. |

Click a role to give it to the part. One part always falls: the last part with Play or View
keeps it until you give another part one. The role chosen lights up in its own color: Play in yellow,
View in blue and Off in red; Hear in gray. The
headphones after the roles are **Solo**: they make only the soloed parts heard. With more than one
[piano roll](#more-piano-rolls), a small chip before them shows the number of the roll the part
falls on, in the roll's color; click it to move the part to the next roll.

The panel fits the window. With many parts it changes to a denser layout: a single row per part
with the roles as pictures only, and then a row with just the role's picture, which you click to
step it through the four. When even that does not fit, the list scrolls with the mouse wheel or by dragging it.

**G**, or the bars button beside **Pin**, shows each part's **timeline** in place of its roles: a
bar over every stretch of the song where the part plays, as high as how busy it is there, with a
line where the song is now. Press it again for the roles. PianoMachine remembers which you chose.

Above the parts is how many [piano rolls](#more-piano-rolls) there are, with **−** and **+**. Under
the parts are **Show
every part**, **Reset** and **Views**, and at the foot **By channel**, which switches to the parts
by channel (see below).

The keys still work with the panel closed:

| Key | What it does |
|---|---|
| the part's number | Play it or stop playing it |
| **Shift** + number | Mute it or unmute it |
| **Ctrl** + number | Solo it or unsolo it |

For every part at once:

| Key | Does |
|---|---|
| **0** | Play only the part under the cursor |
| **Shift+0** | Unmute all |
| **Ctrl+0** | Unsolo all |
| **Alt+0** | Put every part back on the first piano roll |
| **Alt+N** | [Name the piano roll](#more-piano-rolls) of the part picked: type, then **Enter** |
| **Alt+-** / **Alt+=** | One piano roll fewer / more |
| **Alt+]** / **Alt+[** | [Rotate the piano rolls](#more-piano-rolls) right / left |
| **R**, or **Reset** in the Parts panel | Put everything back as the song opened: nothing played, muted or soloed, one roll, every drum sounding. Press or click it twice: the first asks "Sure?" |
| **Tab** | Open or close the Parts panel |

### Curated parts or parts by channel

A song from a package can have its parts by channel: press **C**, or switch **By channel** in the
Parts panel, and again to switch back. By channel, the song has one part per MIDI channel, as a
loose file has, and carries on from where it was, so you can pick out a line the curator merged
into another part. The song's fixes and transpose still apply. Switch back to get the curated parts
again.

### More than nine parts

Every part, including those past 9, can be reached with the panel's cursor:

| Key | Does |
|---|---|
| **Page Up** / **Page Down** | Move the cursor, opening the Parts panel |
| **Enter** | Play the part under the cursor |
| **Shift+Enter** | Mute it |
| **Ctrl+Enter** | Solo it |
| **Alt+Enter** | Move it to the next piano roll |
| **Alt+Shift+Enter** | Put it alone on a new piano roll |

The panel scrolls to keep the cursor in view.

### Activity lights and colors

A light beside each part's name glows while that part has a note sounding, so you can see which
parts are playing, in the full Parts panel and the slim one. **N** turns the lights off and on; on
the iPad they are always on. When notes are colored by part, each name is
drawn in its part's color.

### More piano rolls

A part with many notes can crowd the others. You can have several piano rolls side by side, each
with its own keyboard, and put each part on the one you want.

- **Alt+=** and **Alt+-**, or **Piano rolls** **+** and **−** at the top of the Parts panel,
  add a roll and take one away, up to nine. The keys narrow to share the window; a roll whose
  keys get too narrow to read says **Too narrow** across its top, until you widen the window or
  take a roll away.
  Taking one away removes an empty roll if there is one; otherwise the last roll's parts move to
  the one before it.
- Each part's roll chip in the Parts panel shows which roll it falls on, in the roll's color.
  Click it, or press **Alt** + number, to move the part to the next roll (after the last it goes
  back to the first). This does not change its role.
- **Alt+Shift** + number puts that part alone on a new roll at the right, and plays it.
- **Alt+]**, or **Rotate** in the View panel, rotates the rolls: every part
  moves to the next roll, and the last roll's parts to the first (roll 1 to 2, 2 to 3, 3 to 1), so
  the rightmost roll comes to the left. **Alt+[** rotates them the other way.
- Only the parts you play fall, on whichever roll they are. Each roll shows only the keys of the
  parts you play on it, so its keys are as wide as possible. Each is numbered at its top left; a
  roll with no part you play shows one octave, dimmed. A roll with no part on it at all is not
  shown until you move a part onto it; the other rolls keep their numbers.
- With more than one roll, each roll has its own color, always the same for the same roll: its
  number at the top is in that color, and so is the roll chip of every part on it. Beside the
  number are the pictures of the parts on that roll, dimmed for those you do not play.
- With more than one roll shown, the roll of the part picked in the Parts panel is framed where its
  notes fall, so you see which roll it falls on, while that part is played. The drums fall on no
  roll, so picking them frames none.
- **Name a roll**, such as "Right hand": click its number at the top of the roll or its
  **Rename** in the View panel, or press
  **Alt+N** for the roll of the part picked in the Parts panel (even with just one roll), type the
  name and press **Enter**; **Esc** leaves it as it was, and an empty name takes it away. The name
  shows at the top of the roll, after its number. It moves with the roll's parts when you rotate
  the rolls, and a view keeps it. If you take a roll away by mistake, the next roll you add gets
  its name back (until you reset the parts or close the song).
- Start with `--rolls 3`, or `--roll 2:3,4` to put parts 3 and 4 on roll 2; `--roll-name
  "2:Left hand"` names roll 2.

### Views

A **view** puts the parts back as you set them, in one pick: which parts you play, which are muted
or soloed, curated or by channel, how many rolls, their names and which roll each part is on, and
the drum lanes muted or soloed. Save as many as you like for a song, such as "Right hand" or "Bass and drums".

- **V** opens the song's views.
  Click one, or press its number, to put it back. **Save as new view** saves the parts as they
  are now, as "View 1", "View 2" and so on.
- The view you put back is named on the **Views** chip at the foot of the Parts panel. Once you change a
  part, an asterisk follows its name there and in the list, and the list offers **Save changes
  to** that view. Nothing asks you to save: pick another view or carry on as you like.
- **F2** renames the view picked: type the name and press **Enter** (**Esc** keeps the old one).
- **Delete**, or a right-click on a view, deletes it; press or click it again to confirm.
- A view belongs to the song's file, wherever it is: the same file in another package, or opened
  on its own, has the same views. If the song's parts have changed since, the view puts back the
  parts it still finds and says how many it did not.
- A song still opens as it always has; nothing changes until you pick a view. The speed, the
  transpose and the loop are not part of a view.
- Views are yours, never in the package: a file per song in your **views folder**,
  `PianoMachine\Views` in your Documents. The **Settings** list shows it; pick that line to
  choose another. If the old folder has views, you are asked whether to bring them along. On an
iPad the views stay in the app's own folder, and Settings does not show the line.

**To share your views between computers**, keep the views folder in a folder your cloud drive
syncs (OneDrive often syncs Documents already), and choose the same folder on each computer. A
song's views are read when you open it and when you open its views, so a view saved on one
computer shows up on the other once the drive has copied it. Avoid changing the same song's views
on two computers at the same moment.

For a one-off copy, such as onto a USB stick, **Export all views to…** and **Import views
from…** ask for a folder each time and leave the views folder as it is. When importing, songs with
no views here take the imported ones; where a song has other views here, you are asked once
whether to **append** the imported views (a name already used gets a number) or **overwrite**
them.

## Drums

Drums fall in a strip of lanes to the left of the keyboard: one lane each for hi-hat, snare, kick,
toms, cymbals and other drums, each lane always in its own color. The notes fall onto pads that show
a picture of the drum and light up when hit. A strong hit falls lighter, with a white line along its
top; a soft one falls darker.

- The strip shows while you play a part with drums, or while the drums are the part in focus. **D**
  (or `--drums`) keeps it shown whenever the song has drums, with the drums of parts you are not
  playing falling in it, to keep time by.
- When the drums are the only thing on the screen, the keyboard goes and the drums take the whole
  width, split into thirteen lanes: closed, pedal and open hi-hat, side stick, snare, clap, kick,
  high, mid and floor tom, crash, ride and other. A pad there still mutes or solos its whole drum
  (every hi-hat, for one).
- **Click a pad** to mute that drum in every part. **Right-click** it to solo it: while any drum is
  soloed, the others are silent. A silent pad is dark; a soloed pad is framed in blue.
- The lanes are wide enough for their names only while you play a part with drums; otherwise they
  are narrower, leaving the keys more room. When the keyboard needs the room, they get narrower still.

Drums are not only on MIDI channel 10. When a song turns another channel into a drum part (with
Roland GS's "Use for Rhythm Part" message), those drums play as a drum kit and fall in the lanes too.

## Practicing

| Key | Does | Start with |
|---|---|---|
| **-** / **=** | Slow down or speed up, in 5% steps from 25% to 150% | `--speed 75` |
| **A** / **B** | Mark the start and end of a loop | `--loop 30,45.5` (0:30 to 0:45.5) |
| **Backspace** | Clear the loop | |
| **Up** / **Down** | Transpose a semitone up or down, up to an octave either way | `--transpose -2` |
| **M** | Turn the metronome on or off | |
| **Shift+M** | Turn the count-in on or off | |
| **[** / **]** | Make the click quieter or louder, from 10% to 200% | `--click-volume 60` |

- **Speed**: the notes fall at the same pace as the sound. The speed is shown at the top right.
- **Loop**: the song goes back to A each time it reaches B, and **Home** goes to A.
- **Transpose**: the notes fall onto the keys they now sound on. Drums stay as they are.
- **Count-in**: playing from the start, or from A, counts in one bar of clicks first.
- **Metronome**: clicks every beat, the first of each bar higher. The metronome and count-in follow
  the song's own tempo and time signature, at the speed you set.

### The panels

The **Practice** panel has the same aids: speed and transpose − and +, the metronome, the
count-in, the click volume, and the loop, with **Start here**, then **End here**, then **Clear**.
The bottom bar's **Loop** button does the same three steps.

The **View** panel has what the screen shows: lyrics, chords over the lyrics, note names, repeated
note names, how the keys fit, the colors, the drum lanes, the part lights (not on the iPad, where
they are always on), and the piano rolls:
**Rotate**, and a **Rename** for each (how many is set in the Parts panel). Under **Experimental** is what is still being
tried: beat lines on the rolls, which chords the rolls show, and the last chord played.

The **Settings** panel has what you change least: the sound bank playing (**Choose…** another, and
how its download is going), the MIDI instruments out and in (**Change** opens their lists), the channels heard, MIDI
thru and thinning, the language, the instrument names translated or in their original English,
and the views folder (not on an iPad). **Ctrl+,** opens and closes it, and **Esc** closes any panel. The keys for
each setting still work as before, and every change is remembered.

## Lyrics

A KAR or MIDI file with lyrics shows them on a line of their own above the falling notes, never over
them. The line being sung and the next one alternate between the left and right halves of the
screen (a line too long for half the screen is shown alone), and the words turn amber as they are
sung. **L** hides and shows the lyrics, giving their space back to the notes; `--lyrics off` starts
with them hidden.

Some files mark the song's chords among their lyrics. With **Chords over the lyrics** on
(Settings, under Experimental; off at first, or `--chords on`), the chords are written above the
words, each over the syllable where it starts, and the chord already sounding at the start of each
line. They are shown as the file writes them: a file in solfège shows `LA-` for A minor, and a
transposed song still shows the chords of the original key.

**Chords on the rolls** (Settings, under Experimental; off at first, or `--roll-chords
off|chart|detected|struck`) draws a faint line across a piano roll where each chord starts, falling
with the notes, with the chord's name above it, as large as the notes' names, at the roll's left or,
past the notes there, the first free place to the right. **The song's chart** shows the chords the
file marks, as written, on every roll. **Detected per part** names the chords each part plays
from its own notes (`Am7`, `F#`, `C/E`, following a transposition), on the roll of the part that
holds the most chords: a part that plays one note at a time, such as the tune or the bass,
gets none. A detected chord's line falls at the beat it is named from, or, with **detected per
part, where struck**, where the chord's notes are played, so a chord played a little early or late
lines up with its notes. A chord held for a long time is named again, with no line, at a bar line
about half a roll further up, so its name stays in sight while it lasts. Detected chords agree with
a human chart about three beats in four.

**Last chord in the rolls' corner** (Settings, under Experimental; off at first, or
`--last-chord on`) names, in the top-right corner of each roll, the last chord to reach the
keyboard, in larger letters on a dark plate, until the next one does: what is sounding, without
looking down the roll. After a chord ends with none after it, as in a break, it goes away two
seconds later. It shows the chords the rolls show, so it needs **Chords on the rolls** on.

**Beat lines on the rolls** (Settings, under Experimental; off at first, or `--beat-lines on`)
draws a faint gray line across the piano rolls and the drum lanes at every beat, falling with the notes, and an amber
one at the first beat of each bar. The beats are the ones the file's time signature counts, and in
6/8, 9/8 and 12/8 the dotted beats a player counts: two, three and four to a bar.

Text in the file that is not sung is left out: sequencer credits and contact details, publishers'
notices, and chord or key names. Words written all in capitals are shown in sentence case.

**Other alphabets.** Lyrics in Cyrillic, Greek, Japanese, Chinese, Korean and other non-Latin
encodings are recognized and drawn. Polish, Czech, Slovak, Romanian, Croatian, Turkish, Lithuanian
and Latvian are told apart from Western European text by their letters. Where that is not enough
(very short files, and Hungarian and Estonian, whose letters look Western), a package can give the
song's language or encoding.

## Playing over MIDI

PianoMachine can play a song through a MIDI synthesizer, sound module or keyboard, and show the keys
you press on a MIDI keyboard:

```sh
pianomachine --midi-out "Roland" --midi-in "Keystation" song.kar
```

| Key | Does | Start with |
|---|---|---|
| **O** | Cycle the output: the built-in synthesizer, then each MIDI device | `--midi-out NAME` |
| **I** | Cycle the input | `--midi-in NAME` |
| **Shift+O** / **Shift+I** | Open a list of outputs or inputs (or click "Out:" or "In:" at the top right) | |
| **T** | Turn thru on or off | `--midi-thru` |
| **W** | Thin the MIDI stream, for slow links | `--midi-thin` |

A device name can be given in part and in any case. The top right always says where the song plays.
In the device list, pick one with the arrows and **Enter**, or click it; **Esc** closes the list.

**Output.** Timing, mutes, speed, loop and transpose work the same as on the built-in synthesizer.
The count-in and metronome play as a wood block on the drum channel. **O** skips the system's own
software synthesizers and loopback ports; pick those from the list. The device is put in General
MIDI mode when it opens and again for every new song, so a Yamaha or Roland keyboard plays channel 10
as drums and no song inherits the effects, tuning or drum settings of the one before.

**Input.** The keys you press are marked on the on-screen keyboard with an outline and a bar, over
the color of the note the song plays there. Nothing grades what you play. `--midi-in-channels 1-4`
reads only those channels: on a Yamaha arranger keyboard, channels 1 to 4 are your hands, so its
accompaniment style does not light keys.

**Thru** plays what you play on the input through the output, with the song's instrument on the
channel your keyboard sends. It is useful with a keyboard that has no sound of its own. When the
input and output are the same keyboard, it already sounds its own keys, so thru holds back and says
"Thru (same device)".

**Slow links.** Over Bluetooth MIDI, busy songs can fall behind. **W**, or Thin in the Settings
panel, leaves out repeated controller values and pitch bends that change nothing audible, so the
song keeps time.

**Unplugging.** If the output is unplugged, or is a keyboard that sends Active Sensing and is
switched off, the song carries on with the built-in synthesizer and switches back when the device
returns. If the input is unplugged, its keys stop being marked and the notes it was playing through
thru are ended, until it returns.

## Songs and packages

When started without a song, PianoMachine opens on the song list: every song of every `.pmpkg`
package it finds. Each song shows its title, its artist, how long it plays and how many parts it
has, side by side in as many columns as the window has room for. The two buttons at the right of
the filters switch between that grid and a **table**: a line a song, with a column each for the
title, the artist, the length and the parts. PianoMachine remembers which you chose.

- **Type** to search titles and artists; case and accents do not matter. On a tablet, tap the
  search field first to bring up the keyboard. The **×** in the field, or **Esc**, clears the
  search; with no search, **Esc** quits.
- The filters under the search show **All** the songs, the **Recent** ones (the songs you opened
  last, most recent first), your **Favorites**, or the songs of one package. **Ctrl+Left** and
  **Ctrl+Right** step through them.
- Click the **star** on a song, or press **Ctrl+D**, to make it a favorite, and again to undo it.
  A song opened from the list has the same star after its name in the title row. Recent and
  Favorites are kept on each computer or tablet, with your other settings.
- The **arrows**, **Page Up** / **Page Down** or the mouse wheel move through the list. On a
  tablet, drag it; let go while it moves and it keeps scrolling for a moment, as every list does.
- **Enter**, or a click, opens a song. With a song open, **Back to the song** at the top right
  returns to it, as **Tab** does.

Songs that cannot be played (a damaged file, or one with no notes) are found in the background after
the app starts. They are shown dimmed and marked unplayable, with the reason when selected.

Packages are read from:

- the `packages` folder in PianoMachine's data folder:
  - Windows: `%APPDATA%\PianoMachine`
  - macOS: `~/Library/Application Support/PianoMachine`
  - Linux: `~/.local/share/pianomachine`
- any folder given with `--packages DIR`;
- the folders listed in the `PM_PACKAGES` variable.

A package you double-click, drop on the window or open from the Files app is copied into the
`packages` folder, named after the package. Adding a newer version of a package you already have
replaces the older one.

## Making packages

A package holds songs together with their parts, as its curator defined them. There are two ways to
make one: the **PM Package Builder**, which runs in a browser or its own window, and **`pm-pack`**,
for scripts.

### The PM Package Builder

```sh
pm-package-builder /path/to/songs --init   # start curating a folder of MIDI and KAR files
pm-package-builder                         # reopen the folder you opened last (--pick to choose)
```

The Package Builder keeps its own database in the folder (`pm-package-builder.pmbuild`) and never
changes your song files. Opening a `.pmbuild` file opens its folder. Its pages are at
`http://127.0.0.1:7371/` (`--port` picks another port). They are in English or Brazilian Portuguese:
the browser's language, or the one chosen on Settings. It is laid out like KaraokeMachine's Package
Builder.

**Pages**

| Page | What it does |
|---|---|
| **Scan** | Reads every MIDI and KAR file (again only when one changes), suggests each song's parts and scores how well they separate. |
| **Songs** | Lists the songs, with filters and actions (below). |
| **Favorites** | Your named lists of songs. |
| **Packages** | Packages built from favorites, numbered, and written as `.pmpkg` files in `_pmout` with each song's parts. |
| **Folders** | How many songs each folder has, and their average suitability. |
| **Duplicates** | Identical files count as one song; songs that play the same notes are grouped, with the best one shown. |
| **Lyrics** | Search the songs' words. |
| **Settings** | Language, where songs play, and importing from KaraokeMachine. |

**The song list.** Filter by words, artist, A–Z, suitability, lyrics suitability, your score, parts,
edited parts, language, tags, lyrics, favorites, copies, newest, every version, in no package, or
thrown away. Each row has:

- ▶ to hear the song with its parts;
- ☆ to file it in a favorite;
- ✎ to rename it;
- ♫ to edit its parts;
- its language, and your 0–10 rating, which counts toward its suitability.

The tabs above the list act on the ticked songs, or on everything the filter matches: add them to a
favorite or a package (or make a package from the filter), tag them, set their language, or throw
them away.

**Suitability.** Each song is rated from 0 to 10 for how well it suits PianoMachine. Beside it is a
separate **lyrics suitability**: how well its words serve singing along, rated as KaraokeMachine
rates them. It never counts toward the main score. A backing track, whose words no part plays, is
flagged and can be filtered. A song's page also says which channel plays the sung melody and marks
the part that plays it.

**Chords.** The scan also measures how a song's chords would show on PianoMachine's piano rolls:
how much of the song its chords are named over, and, when the file carries a chord chart, how often
the detected chords agree with it. Filter the Songs list by **Chords** (shown over 90% of the
song, the file has a chart, detection agrees with the chart, shown under half of it) or sort by
**Chords shown** to
find songs to play chords along with. It is only shown, and changes no score.

**Editing a song's parts.** The parts are what a package plays of the song, and what a player picks
from. A song's page shows its parts, fixes and transpose as they stand; **Edit the parts** there, or
♫ in the song list, opens its parts page, where you can:

- rename a part, or give it another instrument;
- under **Change…**, split it by key (typed as C4 or 60), by time (from where the song is playing)
  or by track; merge it into another; change which channel, track, keys and seconds it takes; or
  delete it;
- add a part for a channel;
- go back to the suggested parts with **Suggest again**, or with **Back to the suggestion**, which
  also restores the automatic fixes;
- edit the song's **fixes** (such as silencing a channel or playing it as another instrument) and
  its **transpose**;
- copy the parts of a near-identical version of the song.

A table shows what each channel and track of the file plays and which part takes it, and marks the
channels whose notes are in no part. Every change is saved at once, the problems (parts that overlap,
or take no notes) and the suitability are worked out again, and a playing song carries on where it
was. The player above the parts has **Solo** and **Mute** for each part, and **Play on the app**
sends the song to a running PianoMachine with the parts, fixes and transpose on the page, whichever
way Settings' "Where songs play" is set. In the song list, ✎ beside the part count marks songs whose
parts were edited; a scan never undoes an edit.

**Playing in PianoMachine.** On Settings, "Where songs play" can send a song to a running
PianoMachine instead of playing it in the page. PianoMachine opens it with its parts, fixes and
transpose, so you hear it exactly as it will be played. The header shows which is chosen (▶ here,
or ▶ PianoMachine). PianoMachine listens for this on `127.0.0.1:7370`, from this computer only;
`--api-port N` moves it and `--no-api` turns it off.

**Importing from KaraokeMachine.** Settings can import the song names, languages, notes and chosen
favorites from KaraokeMachine's Package Builder (its `.kmbuild` file). An imported favorite is named
`KM: …` and follows the original, renames included; it cannot be changed here.

### `pm-pack`

`pm-pack` does the same from the command line, through a spec file:

```sh
pm-pack spec songs.json first.kar second.mid   # write a spec with suggested parts
pm-pack score songs.json                       # rate each song, with the reasons
pm-pack build songs.json songs.pmpkg           # build the package
pm-pack describe songs.pmpkg                   # show what a package holds
```

1. **`spec`** suggests the parts: one per instrument, merging channels that play the same one and
   splitting a channel whose instrument changes. Where a file needs it, it also adds a fix to ignore
   its bank select.
2. **Edit the spec**: rename parts, or split a channel with `keys`, `track` or `time_ms` ranges. Add
   your own rating as `"suitability": {"rating": 8}`.
3. **`score`** rates each song from 0 to 10, with the reasons: a full arrangement, one instrument
   per part, parts picked out without key ranges that fit their instrument's range, and your rating. It
   also rates the lyrics for singing along, separately.
4. **`build`** writes the package, with both ratings.

A song's `fixes` (the same as KaraokeMachine's: mute a channel, ignore its bank select, force its
program, recenter a stray pitch bend) and its `default_transpose` are applied when it plays.

## Keyboard reference

| Key | Does |
|---|---|
| **Space** | Play or pause |
| **Left** / **Right** | Back or forward five seconds |
| **Home** | Go to the start, or to the loop's start |
| **Esc** | Back to the song list |
| **Ctrl+L** | Choose the language (on the song list too) |
| **Ctrl+Shift+L** | Instrument names translated or in their original English |
| **Ctrl+,** | Settings |
| **F10** | Open the packages folder (on the song list too) |
| **1**–**9** | Play a part (with **Shift**: mute; **Ctrl**: solo; **Alt**: next roll; **Alt+Shift**: a new roll) |
| **0** | Play only the part under the cursor (with **Shift**: unmute all; **Ctrl**: unsolo all; **Alt**: all on roll 1) |
| **Page Up** / **Page Down**, **Enter** | Move the parts cursor, play the part under it |
| **R** | Reset every part (press twice to confirm) |
| **C** | Curated parts or parts by channel (packaged songs) |
| **V** | The song's views: save, rename, delete, export to or import from a folder; **1**–**9** in the list apply one |
| **Tab** | Open or close the Parts panel |
| **N** | Activity lights on or off |
| **G** | The parts' timelines in place of their roles, or the roles |
| **D** | Always show the drum lanes |
| **-** / **=** | Slower, faster (with **Alt**: one piano roll fewer, more) |
| **A** / **B** / **Backspace** | Loop start, loop end, clear the loop |
| **Up** / **Down** | Transpose |
| **M** / **Shift+M** | Metronome, count-in |
| **[** / **]** | Click quieter, louder |
| **L** | Lyrics on or off |
| **K** / **Shift+K** | Note names, repeated names |
| **Z** | Auto-fit the keyboard |
| **F1** / **F2** | Color by pitch, by part |
| **O** / **I** | Next MIDI output, input |
| **Shift+O** / **Shift+I** | List of MIDI outputs, inputs |
| **T** | MIDI thru |
| **W** | Thin the MIDI stream |

## What the first version will do

- **Play a song with falling notes**, through a built-in SoundFont synthesizer. A small bank comes
  with it, so it plays out of the box, and the recommended Colombo SoundFont is downloaded on first
  start. *Done.*
- **Choose parts to play and to mute while the song plays.** A part is an instrument as the song's
  curator defined it, even when it is spread over several MIDI channels or moves between them.
- **Practice aids**: slow the tempo, loop a passage, transpose, and count in with a metronome.
- **Lyrics**, when the file has them, shown like a karaoke screen.
- **Curated song packages** (`.pmpkg`), each song rated for file quality and for how cleanly its
  instruments can be separated. A loose `.mid` or `.kar` file plays too, with one part per channel.
- **The PM Package Builder**, for curators to scan a folder of songs, rate, file and package them,
  listen to them, and define and test their parts. *Done.*
- **MIDI in and out**: play through an external synthesizer, and see the keys you press light up on
  the screen. *Done.*

It runs on Windows, macOS and Linux. It is written in Rust with SDL3, following the approach of
[KaraokeMachine](https://github.com/rrgmc/karaokemachine). It has been checked on macOS (Apple
silicon), including MIDI out and in through a Bluetooth MIDI adapter.

## Documents

- [`BUILDING.md`](BUILDING.md): building it from source, running it from the code, and packaging it.
- [`CHANGELOG.md`](CHANGELOG.md): what changed in each release.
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
The iPad app carries the [DejaVu Sans](https://dejavu-fonts.github.io/) font, under its own
license, which travels beside it. The Colombo GM GS2 SoundFont it downloads is not part of PianoMachine; its file claims
CC-BY-SA 4.0. PianoMachine itself is MIT-licensed.
