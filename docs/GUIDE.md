# Using PianoMachine

Everything PianoMachine does, section by section. For what it is and how to install it, see the
[README](../README.md).

## Contents

- [Getting started](#getting-started)
- [The screen](#the-screen)
- [Lanes](#lanes)
- [Parts](#parts)
- [Drums](#drums)
- [Practicing](#practicing)
- [Rehearsing with a band](#rehearsing-with-a-band)
- [Lyrics](#lyrics)
- [Playing over MIDI](#playing-over-midi)
- [Songs and packages](#songs-and-packages)
- [Making packages](#making-packages)
- [Keyboard reference](#keyboard-reference)

## Getting started

PianoMachine is for any instrument, not only piano. What falls on the screen can be shown as your
instrument reads it: notes on [keys](#lanes) or on [a staff](#a-staff-lane-of-notes), chords as
[guitar or ukulele shapes](#lanes-of-chords) or as names, [a track for each drum](#drums), and
[lyrics](#lyrics) for a singer.

Start PianoMachine. It opens on the [song list](#songs-and-packages): pick a song, drop a MIDI or
KAR file onto the window, or choose one with **Open a file** (see
[Opening a MIDI or KAR file](#opening-a-midi-or-kar-file)). You can also give a file on the command
line:

```sh
pianomachine song.kar
```

| Key | Does |
|---|---|
| **Space** | Play or pause |
| **Left** / **Right** | Move five seconds back or forward |
| **Home** | Go back to the start (or to the loop's start) |
| **Shift+Esc** | Go back to the song list (or click or tap the song's name, behind the **‹**) |
| **Esc** | End [Arrange](#where-the-lanes-stand), or close the panel open at the right; it never leaves the song |

**H** (or **?**) opens a sheet of
every key over the song, grouped by what they are for; **H** or **Esc** closes it. When the window
is too small for all of it, the sheet has pages: **Left** and **Right**, or a click on the sheet, turn them. `pianomachine --help`
lists every command-line option.

On a computer the window's title bar says **PianoMachine** and the version you are running, such as
**PianoMachine 0.11.0**, which is what to quote when you report a problem. On every device, the
song list says it too, at the right end of the line at the bottom, such as **v0.11.0**: that is
where to read it on a phone, a tablet or a television, which have no title bar.

Under its icon, in the Start menu, the Dock, Launchpad, a desktop's menu or a phone's home screen,
the app is called **Piano Machine**, in two words, so a narrow label breaks between them rather than
in the middle of a word. On a Mac that is also its name in Applications, `Piano Machine.app`.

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
asks once, on the song list, whether to download the recommended Colombo SoundFont (about 240 MB).
With **Download**, it keeps playing while the bank arrives in its data folder, and switches to it once
it is ready; later starts use it at once. After **Not now**, it does not ask again: **Download** in the
Settings panel, under Sound, gets the bank whenever you want it. This is the same on a computer, a
tablet, a phone and a television. `--no-download` turns the question and the download off for a run.
If a download fails, it starts again the next time the app starts.

To use another General MIDI bank, pick its `.sf2` file with **Choose…** in the Settings panel;
**Default** goes back to Colombo. For one run, give it with `--soundfont bank.sf2` or the
`PM_SOUNDFONT` variable instead.

The screen stays on while a song plays, and may sleep while it is paused. On a tablet, **Keep the
screen on** in the Settings panel chooses instead: **Never**, **While a song plays** or **Always**.
On a tablet or a phone the song also pauses when you leave the app.

If the audio device changes (headphones plugged in or out), the sound moves to the new one. If no
device opens, the song waits where it was; press **Space** to try again.

A falling note reaches the keys when you hear it: the screen allows for the time the sound takes to
leave the speakers, as the audio device reports it. Some delays no device reports, such as a slow
display's or some Bluetooth headphones'. If the notes still seem to land before or after the sound,
move **Note timing** in the Settings panel, 10 ms a step from −300 to +300 ms: later (plus) if the
notes arrive first, earlier (minus) if the sound does. It moves the falling notes, the keys they
light and the lanes, never the sound or MIDI out. It is remembered; `--note-timing MS` sets it for
one run.

A television or a projector shows its picture late, often by 50 to 100 ms and more. When the sound
comes through it too, the two stay together and there is nothing to set. When the song plays on
your piano over MIDI, or from speakers of its own, the notes reach the keys after you hear them:
move **Note timing** earlier, below zero, until they meet. The easiest way to find it is to play a
song and step it while you listen, from [the page in a browser](#the-page-in-a-browser) if the
screen is across the room. Set it back to zero if the sound later comes through the television
again. On Android 11 and later the app also asks the screen for its game mode, which on most
televisions shortens the delay; set **Note timing** after it has switched.

## The screen

The song fills the window between two bars. The **title row** at the top has **‹ Songs** (back to
the song list), the song's title and artist, the MIDI instruments in use, and five tabs: **Lanes**,
**Parts**, **Practice**, **View** and **Settings**. Each tab opens a panel at the right and closes it again;
one is open at a time. In a narrow window, the tabs show as pictures alone when their names don't fit, as on
a touch screen, and narrower still **‹ Songs** shows only its arrow. Where the MIDI instruments do not all fit, the output stays, its name cut short, and the others give way. The panels sit beside the notes, which narrow to make room, so nothing
is hidden under them. A panel taller than the window scrolls. The **bottom bar** has
**Restart** (back to the start, or to the loop's start), **Play**/**Pause**, the time, a seek bar
you click or drag along, **Loop**, and the speed, which opens Practice. On a tablet, the battery
shows at the right end of the bottom bar, and at the bottom right of the song list: its level in
percent, green with a bolt while plugged in, and red at 20% or less, since the tablet's own status
bar is hidden. On Android its navigation bar is hidden too: swipe in from the top or bottom edge to
see both for a moment, and from the left or right edge for **Back**. Messages, such as a sound
problem, show at the top of the notes, with a button when there is something to do about it.

Each key and each falling note is labeled with its note name (C, D, E…). On a narrow black key or
note, a sharp keeps its letter as large as the white keys' and writes a small # beside it or over
it; only where even that does not fit is the name written smaller, or stacked (C over #). The
falling notes' letters grow with their lane's keys: on a large screen, where the notes are wide,
they are drawn up to twice the size, and a note too short for that takes a smaller letter. A
letter is a dark shade of its note's color, or light gray on a dark note. Every C on the keyboard also shows its octave number in small digits, so
middle C reads C4. The number is written in that octave's color, as notes are colored by octave, a
darker or lighter shade of it as needed to stand out on whatever color the key lights up in.

A note lights up as it is struck and goes back to its own color within a second, and it is edged in
white while it sounds. Chords and the heads on a staff light up the same way. With **Darken struck
notes** or wait mode on, none do. A part that is muted, or left out of a solo, lights no keys.

Every other lane marks what is being played the same way, in white. On a lane drawn as a staff, the
heads at the play line are ringed while they sound, and their lines edged. On a lane of chords, the
chord being played is edged: its pressed keys and the bars above them on keys, its row of frets and
its strings' bars on a guitar or a ukulele, its card and its heads on a staff, and its bar on a
lane of names. With **Darken sounding notes** on, nothing is edged, as on the falling notes.

- **K** (or **Note names** in the View panel) hides the names on the falling notes. Start with
  `--note-names off` to have them hidden from the start.
- **Shift+K** (or **Name repeated notes** in the View panel) names only the first note of a run of the same note in a
  part; after a rest of a second or more, the note is named again. Start with
  `--repeated-names off` for this.
- **Shift+F1**, **Shift+F2** and **Shift+F4** (or **Colors** in the View panel) color the notes by pitch, by part
  or by octave. By pitch, each white key has its own color, the same in every octave: C green,
  D red, E yellow, F blue, G orange, A magenta, B teal; a sharp is a darker shade of the note
  below it. By octave, each octave has its own color (middle C's is green), and its notes get
  lighter going up, from a dark C to a pale B, so you see at a glance where on the keyboard a
  note is. Start with `--colors part` or `--colors octave` to begin in one of those.
- **Shift+F3** (or **Softer colors** in the View panel) draws every note color at 45% of its brightness,
  for a screen that glares less in a dark room. It softens whichever scheme you use, the drum
  tracks and their pads, the keys the notes light and the colors in the Parts panel, so everything
  still matches.
  Start with `--soft-colors on` to have it on from the start.
- **Shift+H** (or **Color guide: Show** in the View panel's Falling notes) opens a sheet of what
  the colors mean: the twelve pitch colors on keys, each named; the part colors, with the kind of
  instrument each goes to; the octave colors from C1 to C7; and the chords' blue. The colors you
  use now are marked *in use*. **Esc**, **H** or a click closes it.
- **Note strength** in the View panel has the falling notes say how hard each is struck, as the
  drum tracks always do: a white triangle across the top of a strong note, and, when the colors
  are by pitch, a soft note lifted toward white. By part, every note of a part is one color, so only the
  triangle is drawn; a lighter note there could be read as another part. By octave, too, only the
  triangle: a lighter note there would read as a higher one. Off at first; start with
  `--note-strength on` to have it on.
- **Darken struck notes** in the View panel draws a note dark as soon as it starts sounding,
  until it has fallen out of sight. The notes still to play are then the brightest on the
  screen, so the next one is easy to find, even while a long note is held. The dark note still
  shows how long to hold it, and the key it lights keeps the full color. Off at first; start with `--dim-sounding on` to have it on.
- **Show bends** in the View panel draws the notes a song bends a note's pitch to (a saxophone
  sliding up a semitone, a guitar bending a string a tone and back). The note stays on the key
  you strike, as always; beside it, the key the pitch bends to gets a note of its own, in that
  key's color, from the moment the bend gets halfway there until it comes back, and a white
  arrow points into it from the note it comes from. While it sounds, that key lights too, in a
  softer shade than the key you hold. On a keyboard with a pitch-bend wheel, strike the note and
  roll the wheel as the arrow comes. Only bends of half a semitone or more are drawn; the small
  wobble a song adds for expression is left out, and so is a key a quick slide only passes. On
  at first; start with `--bends off` to have it off.
- **Join bent notes**, under Show bends in the View panel, draws a bend to the next key as one
  box over both keys while the note is bent, cut corner to corner: the color of the key you
  strike below the cut and the color of the key it bends to above, so the note turns into the
  other as it falls. A bend further than the next key keeps the arrow. Off at first; start with
  `--bend-join on` to have it on.
- **Timeline under the seek bar** in the View panel draws a combined activity chart of all parts on the
  lanes directly under the seek slider in the bottom bar, aligned with the playhead and loop
  markers, so you can see where your parts play even with the Parts panel closed. Clicking or
  dragging on the chart seeks the song. Off at first; start with `--seek-timeline on` to have it
  on.

### On a phone or in a small window

Where the title row's tabs and three lanes no longer fit (a phone, either way up, or a computer's
window about as small as one), PianoMachine lays itself out for the small screen. You don't choose
it: drag the window across that size and the layout changes, the song playing on where it was.
`pianomachine --phone portrait` (or `landscape`) opens a window a phone's size, with a finger's
sizes, to try it on a computer.

On a phone PianoMachine turns with the phone, portrait or landscape; on a tablet it stays in
landscape.

- **No title row.** The bar at the foot has the menu button at its left end, then **Play**, the
  time and the seek bar. The screen keeps clear of a phone's camera and its home indicator.
- **The menu** (its button, or **Tab**) unfolds over the notes: the song's title, then
  **Songs**, **All parts**, **Stage**, **Lanes**, **View**, **Speed and loop**, **Transpose**,
  **Metronome and count-in**, **MIDI and sound**, **Language**, **Updates** and **About**. A tap beside
  it, or **Esc**, folds it.
- **Each panel is a sheet over the notes**, one at a time: Practice is split into
  Speed and loop, Transpose, and Metronome and count-in; Settings into MIDI and sound, Language,
  Updates and About. There is no Parts panel: the Lanes sheet lists every part, on a lane or not, and the
  Parts key opens it. What the sheets leave out (a part's color, Solo and timeline, parts by
  channel, the chord part, the views folder, playing from outside, when the screen stays on) is in the
  panels of a larger window.
- **Up to three lanes**, **A** to **C**, stand in a **shape** picked from the list under
  **Shape** in the Lanes sheet (a tap on a shape tries it and keeps the list open; a long press
picks it and closes the list); there is
  no Arrange and nothing to drag. The shape turns with the
  window: lanes side by side in landscape stand one over the other in portrait. A song set up with
  more lanes in a larger window shows its first three and keeps the rest for the larger window.
- **A song opens on the notes**, with no sheet over them; **All parts** is one lane, never the grid.
- **A tap on All parts' notes** (or **F**, in a window of any size) shows one family of parts
  alone (Keys, Guitars, Bass, Drums and so on) while the whole song is still heard; each tap
  shows the next family, then every part again. A notice names the family. In a larger window
  with **All parts as a grid** on, a family of two parts or more is a grid of its own, a box per
  part.
- **The lyrics go at the top or the bottom**, as **Lyrics at** in the View sheet says, and stay
  there the next time. At the bottom they lie over the bar; in landscape, one line of them shares
  the bar's row. A larger window always shows them at the top.

### On a television

The Android app installs on a Google TV device (a Google TV Streamer or a Chromecast with Google
TV) as well, and shows on the television's home row with its banner. It is laid out as on a tablet,
larger: the window is drawn as 1,280 × 720 points whatever the television's size, so it reads from
across a room. The remote finds, plays and practices a song; the parts, the lanes, the views'
making and the settings are set up from a phone's or a computer's browser (see [Playing from
outside](#playing-from-outside)), whose address the song list's **From a phone** and the song
screen's QR button show, with its QR code and the code. A television with no songs shows them at
once. The app asks the television
for its game mode, and **Note timing** in the Settings panel, set below zero, makes up for the
picture's delay when the song plays on your piano (see [Sound](#sound)).

**On the song list** the arrows move through the songs and **OK** opens one. **Up** from the first
line reaches the filters and the search: **OK** on the search brings up the television's keyboard
(and its microphone), **OK** on a filter shows its songs, and **Down** goes back to the songs.

**In a song**, which opens on its notes with no panel open, and with nothing highlighted:

- **OK** plays or pauses, as the play/pause key of a remote that has one does.
- **Left** and **Right** go back or forward five seconds.
- **Up** shows a highlight on the bottom bar. The arrows move it along the bar (back to the start,
  play, the seek bar, the loop, the speed) and up to the title row, where it stops on **‹ Songs**,
  **Practice** and **Views** only; **OK** presses what it is on, and **Down** under the bar hides
  it. **OK** on the seek bar takes it: **Left** and **Right** then go back or forward fifteen
  seconds, until **OK**, **Up**, **Down** or **Back** lets it go.
- **Practice** keeps the highlight while it is open: speed, transpose, the metronome, the
  count-in, the click's volume and the loop, each pressed with **OK**. The speed on the bottom bar
  opens it too.
- **Views** lists the song's saved views; **OK** puts one back.

**Back** goes up one level at a time: it closes a list or a panel (Lanes, Parts, View or Settings
too, when a mouse or a keyboard opened one), then hides the highlight, then leaves the song for
the song list, then clears a search, then puts the app in the background; it never ends the app.
A mouse moved or a touch hides the highlight, and a keyboard paired with the television does what
the remote does with its arrows, **Enter** and **Esc**: there **Up** and **Down** do not
transpose. The hints name no keys. `pianomachine --tv` runs a computer's window as a television's,
drawn at its scale, with the arrows, **Enter** and **Esc** for the remote.

### One part at a time

The Stage shows your [lanes](#lanes) and the parts on them. A song opened for the first time has
no part on a lane and **All parts** on (below), so you see the whole song first, as a grid of its
instruments across the whole window, with the [Lanes panel](#the-lanes-panel) open beside it,
whatever panel was open over the last song (on a television, with none). After that, [a song
opens as you left it](#a-song-opens-as-you-left-it). **Reset** puts the parts back as the song
first opened.
Clicking a part's row in the Lanes or Parts panel, one of its falling notes, or its picture in a
lane's label (or a box's of the grid, below), selects it. Clicking anywhere else inside a lane
selects the parts falling there one after another, a part a click; inside a box of the grid, it
selects the box's part (in the drums' box, each drum part in turn).
A part selected on the screen while the Lanes panel is open is selected there, its lane's card
unfolded to show it, and Parts shows it selected when you switch to it; with any other panel open,
or none, the Parts panel opens on it. In All parts, a part on a lane has a small square
in its picture's corner, in its lane's color, with the lane's letter where it fits, so you can see
which parts are on the Stage and where. A part's picture in a label also shows how it is switched
in the Parts panel: crossed out in red while it is muted, framed in light blue while it is soloed,
and dimmed while another part's solo leaves it out.
**Right-click** a part's picture in a lane's label
to solo it, or unsolo it, as its Solo button does. To keep another
part in view, put it on [another lane](#lanes), beside the one you learn. Every song
lists its parts by kind of instrument: the keyboards first, then the tuned percussion, the
guitars, the basses, the strings, the voices, the brass, the reeds and pipes, the synths and the
rest, and the drums always last, wherever they start; a package's parts too, whatever order it
was saved in, by channel or not. Parts of one kind sit together, so the same picture never comes
back further down the list. Within a kind, parts keep the order they first play in (a package's,
the order its curator gave them). So every song's list reads the same way.

You can take every part off its lane (**0** does it at once): the Stage then shows no notes. To watch the whole song instead, switch to **All parts** (below), which then has the
screen to itself.

A small picture before each part's name says what kind of instrument it is: keys, mallets,
guitar, bass, strings, voice, brass, winds, synth, drums or effects. The whole panel shows it with
a mouse, and a long name is shortened to leave it room. The slim panel leaves it out, and so does
a touch screen, where the room goes to the name instead.

A small pink note after a part's name marks the part that plays the tune of the words, when the
song has lyrics and the tune can be told apart from the rest (the same detection as
KaraokeMachine's). Songs where it cannot tell show no note.

The screen shows the **Stage**, your own lanes: the parts you play and show. Two buttons on the
title row, left of **Lanes** past a thin rule, change it, each lit in yellow while it is on:

- **Parts band** (**F1**) shows or hides [the parts band](#the-parts-band) over the Stage. On All
  parts, it goes back to the Stage with the band shown.
- **All parts** (**F2**, the four squares) shows every part of the song falling at once, in place
  of the Stage. While it shows, the whole screen is edged in yellow on a warm brown background,
  where the Stage is a cool dark blue-gray, so you can tell them apart at a glance. Press it again
  to go back to the Stage.

To see the Stage across the whole screen, **right-click All parts** (a **long press** on a touch
screen), or **Lanes**: the panel open closes and All parts turns off. Do it again to bring back
what it closed. **Ctrl+Tab** does the same.

Where the window is narrow, Parts band drops its word first, then All parts drops its own, and in
the narrowest window only All parts' picture is left (F1 still works).

While All parts shows, your own lanes are hidden, kept as they are for when you turn it off.
A song always opens on the Stage, with All parts off and no panel open. Putting parts on lanes never closes All
parts: put as many as you like, then turn it off when you are ready. All parts always colors its
notes by part, so you can tell the parts apart; the **Colors** you choose color only your own
lanes, and All parts leaves that choice as it is.

#### The parts band

To find a part without leaving the Stage, use the **parts band** across its top. It has a thin row
for each part of the song except the drums: a light that is lit while the part sounds, its
picture and name, its lane box, and its notes over the last second and a half and the next six
seconds, moving left toward a dashed green line where the song is now. A note is a short dash as
long as the note, higher or lower in its row as its pitch is, so a tune rises and falls and a pad
holds. Notes already played, and those of a part you don't hear, are darker.

- **Click a row** to pick its part, as clicking its notes does: the Lanes panel opens on it, so
  you can put it on a lane and see the Stage change at once.
- **Click a lane box** to choose the part's lane from a list: **No lane**, each lane, or **New
  lane**. A part on a lane shows its lane's letter there; a part on none shows an empty box.
- **Right-click a row** (a long press, on a touch screen) to solo its part, and only it: any
  other part's Solo goes off. Right-click it again to take its Solo off. The row of the part
  soloed is framed in blue.
- **Hold the mouse button down on a row** to hear that part alone until you let go, leaving your
  own Solo and Mute as they were.

The band always shows while the Stage has no lane, since there is nothing else to pick from; hide
it then and it stays hidden for that song only. Once there are lanes, the **Parts band** button
(**F1**, or `--parts-band off` to start without it) decides, and is remembered; it is on at
first. It never takes more than a quarter of the Stage's
height: a song with many parts stands its rows in two or three columns, then makes the rows
thinner, and only then scrolls (with the mouse wheel over the band). All parts has no band, as it
shows every part already.

All parts can be shown as a **grid** instead: turn on **All parts as a grid** in the
View panel, or press **Shift+A**. Each part gets a box of its own, named at its top left with the
part's name and picture, and with its own keyboard fitted to what it plays, so the bass, the
pianos and the strings are not squeezed onto one wide keyboard. The boxes stand in the Parts
panel's order, the keyboards first and the drums last, so the parts of one kind of instrument (the
strings, say) stand together. A box's keyboard is
shorter than the one under a lane of your own, and its falling notes narrower, so that most of
the box is the notes coming down; where a key or a note is too small for its letter, it is drawn
without one. In a grid of many small boxes the keyboards shrink further, down to a thin strip, so
that the notes keep the room. A box is only as wide as its own keys, and the grid only as wide as
its boxes, centered on the stage, arranged to fill the width without packing boxes so tightly that
they lose the notes coming over their keys. The drums are a box of their own, last in the grid:
the hits fall down six tracks, one per drum, as on [a lane of drums](#drums), onto a row
of pads at the foot of the box, so a drummer can read the groove coming as a pianist reads the
keys. A pad shows its drum's name, or the drum's picture where the name would not fit. While the
drums have their box, there is no other row of drum pads under the grid, even with **Drum pads
always** on. With
**Drums in the grid** off (the View panel, **Shift+D**, or `--grid-drums off`), the drums take no
box and no tracks: they are a row of **drum pads** across the foot of the grid, a band one line of
text tall, each pad lighting up while its drum is being hit, so you can see what the kit is doing
without giving it a box. Nothing falls into them. The row has a pad for each of the six tracks,
however wide the grid is. Clicking a pad mutes that drum and right-clicking solos it, as anywhere else. The row is there whatever **Drum
pads always** says, since it takes so little room; with that switch on the row is drawn once
across the whole width instead. A song with a single part besides the drums stays one lane,
which shows the same, unless the drums have their box: then the grid is that part's box and the
drums'. A song of many parts makes a grid of many small boxes; press **F** to show one kind of
instrument alone, its parts in boxes that share the whole screen, then the next kind, and every
part again. While the Parts panel is open, the box
holding the selected part is framed in blue, as a lane is, and every box is framed in gray, keys
and all, so the boxes read apart. With **Grid at full speed**
(the View panel; on at first, or `--grid-speed off`), notes in a box, or on
[lanes side by side](#where-the-lanes-stand), fall as fast as on the whole screen, each showing a little less of
what is coming; turn it off to see the whole three seconds ahead in every one, with the notes
falling slower. It is on at first, and PianoMachine remembers the choice; start
with `--every-grid off` to have it off for one run.

### Auto-fit

The keyboard fits the passage being played, so the keys get wider where the notes stay close
together. **Z** (or **Fit to what is playing** in the View panel) turns this off, and the keyboard covers the range of
the whole song. To keep the keyboard from changing all the time, it is fitted in sections of at least
fifteen seconds. With several lanes, a lane whose parts have finished, or rest for a long while,
shrinks to one octave, giving its room to the others. Each change falls toward the keyboard as a blue line, with arrows showing which way
each end will move, and then the keys slide smoothly to the new range. Start with `--auto-fit off` to
have it off for one run.

### Your switches are remembered

The metronome, the count-in and its click volume, the lyrics, the note names, the repeated names,
auto-fit, always showing the drum pads, the drums' box in the grid, the colors and softer colors, the language and the instrument names stay as you last set them, the next time you start PianoMachine. On a computer the window also opens where you left it, at the size you left it; if that place is on a monitor that is no longer there, it opens in the middle of the screen. The
speed, the transpose and the loop belong to the song: the transpose and the loop start afresh with
each one, and the speed and the parts are kept for each song: see below.
They are kept in `settings.json`, in `%APPDATA%\PianoMachine` on Windows,
`~/Library/Application Support/PianoMachine` on macOS and `~/.config/pianomachine` on Linux;
delete it to go back to the defaults. A switch given on the command line is for that run only.
Recent and your favorites folders are in `song-lists.json` in the same folder; delete it to start
them afresh.

### A song opens as you left it

Each song opens with the parts as you last left them: its lanes, their names and settings, where
they stand on the Stage, which lane each part is on, which parts are muted or soloed and their
colors, curated or by channel, the chord part, and the drum tracks muted or soloed. It plays at
the speed you left it at, and a song you never slowed down at its own tempo, whatever speed the
song before it played at; and in wait mode if you left it in wait mode. Every song opens on the Stage, with All parts off. Nothing needs saving:
a change is kept as you make it. The transpose and the loop still start afresh.

- **Reset** (**R**) starts the song again as it first opened, and that is what the next opening
  shows, until you change it again.
- **Views** keep setups by name: picking one puts it back as before, and the song then opens as
  that view left it, with any change you made after.
- This is kept for each song's file on this computer or device, never in the package: one file a
  song in `PianoMachine\Last` in your Documents, beside the views folder (on a tablet, beside the
  views in the app's own folder). It stays there when you choose another views folder, and is
  never exported or imported with your views.
- Lanes and switches given on the command line (`--lane`, `--mute`, `--solo`…) start the song as
  new, then set what they say.

### Fonts

Text is drawn in a system font: Segoe UI, Helvetica or DejaVu Sans. To use another, set `PM_FONT` to
a `.ttf` file.

Japanese, Korean, Chinese and Thai are drawn in a font for that script when the main one lacks them:

| System | Fonts |
|---|---|
| Windows | MS Gothic, Malgun Gothic, Microsoft YaHei, Leelawadee UI |
| macOS | Hiragino or Apple SD Gothic Neo, Thonburi |
| Linux | Noto Sans CJK, Noto Sans Thai or TLWG Loma, if installed |

## Lanes

A **part** is one instrument of the song. A package's songs have parts chosen by whoever made the
package. A loose MIDI or KAR file gets the parts the PM Package Builder would suggest for it: one per
instrument, a channel split where its instrument changes, listed by kind of instrument with the
drums last.

A **lane** is a place on the Stage where notes fall onto keys of their own. Each part is on one
lane, or on none:

- **A part on a lane** falls there, onto that lane's keys.
- **A part on no lane** is heard, and nothing of it falls. A song opens with every part on no
  lane, so you hear it whole before you take a part.

The lanes are lettered **A** to **F**, six at most. A lane's letter is always drawn on a small
badge in the lane's own color, never as a bare letter, so it is not read as a note name: lane A is
green, and a letter has the same color in every song. A lane keeps its letter, its name and its
settings for as long as it is there, and when another lane goes, the others keep their letters.

A lane shows one of three things:

- **Notes**: the notes of the parts on it.
- **Chords**: the song's chords, from its chord chart, detected from its parts, or from its chord
  part, and drawn as keys, as a guitar's or a ukulele's neck, on a staff, or as the chords' names
  alone (see [lanes of chords](#lanes-of-chords)).
- **Lyrics**: the words, large, as a karaoke screen shows them (see [Lyrics](#lyrics)).

A lane of notes has three switches; a lane of chords or of lyrics makes no sound, so it has Hide
alone:

| Switch | Picture | What it does |
|---|---|---|
| **I play** | ▶ play, lit in yellow while on | Its parts fall and are silent, so you carry them yourself. Off, they fall and sound: play along with a guide. |
| **Solo** | headphones | While any lane is soloed, only the soloed lanes' parts are heard (and any part soloed on its own). |
| **Hide** | an eye, lit while the lane shows | Takes the lane off the Stage, keeping its parts and settings, until you show it again. A view keeps it. |

A new lane starts with I play off, so a part put on a lane falls and is still heard; turn I play on
when you are ready to carry it. To keep another part in view as a guide beside the one you learn,
put it on a lane of its own and leave that lane's I play off.

**A lane of notes is there while a part is on it.** When its last part leaves, the lane goes, its
place on the Stage closes up, and its letter is free. A new lane takes the lowest free letter; if
that letter's lane has just gone and the new one is the same kind, it comes back with its name and
settings (shown, and not soloed), until **Reset** or the song closes, so a lane taken away by
mistake is put back by making it again. A lane of chords drawing its parts' chords goes with its
last part too, and comes back the same way. A lane of the song's chords or of the lyrics stays
until you remove it.

**The song's chords and the lyrics have dedicated lanes.** A lane made with **Chords** or
**Lyrics** (from **New lane**, or the rows under **Not on a lane**) holds no parts, and what it
shows never changes: it has no **+**, no part's lane chip lists it, the number keys and **Alt**
pass it over, and its settings have no **Shows** row. Its card says what it is: after its letter
badge, the blue square with stacked notes or the pink square with a speech bubble, and, while it has
no name of its own, **Song chords** or **Lyrics** in place of the dim **Lane**. For a lane of
chords that draws the chords of your parts, turn a lane of notes to **Chords** instead.

### The Lanes panel

**Lanes**, the first panel in the title row, opens the Lanes panel at the right of the falling notes, and
closes it; so do **Tab** and **F3**. A song opens with no panel open, so the Stage and its
[parts band](#the-parts-band) have the whole screen; clicking a row of the band opens this panel on
its part. It is where a song is played:
every lane is a card, and under the cards are the parts on no lane.

A lane's card has, from the left: a stripe in the lane's color down its edge; on a lane with parts,
a chevron (**>**) that unfolds the card to show them, and folds them away again; the lane's letter
badge, and a light lit while any part on it sounds; its name (see [naming a
lane](#where-the-lanes-stand)), or a dim **Lane** while it has none; a badge saying what it shows, such as **Notes**, **Chart · Guitar**,
**Detected · Keys** or **Lyrics**, which opens [the lane's settings](#a-lanes-settings); and its
switches, **I play**, **Solo** and **Hide**. While **Edit** (below) is on, a **+** before the
switches opens a list of the parts not on the lane; pick one to put it there. It is dimmed when
every part is on the lane already.

Click a lane's letter badge to give it another lane's letter: a list of the other lanes opens, and
picking one swaps the two letters. Each lane keeps its name, settings and parts and takes the
other's color and place on the stage, so picking **C** for lane **A** moves it to where C stood,
and what was C becomes A, where A stood.

Unfolded, a lane with parts lists them, each drawn as on the Parts panel and indented to start
where the lane's letter ends, so a part reads as its lane's: its number in its color, its light,
its kind of instrument's picture, its name, and its **lane chip**.

After the cards come:

- **New lane**, led by the lane it would make: an outlined square in that letter's color with a
  **+** in it, not a filled badge, since the lane is not there yet. It opens a list: the song's
  parts (pick one to put it alone on a new lane of notes), then **Chords** (a lane of chords, on a
  blue square with stacked notes), then **Lyrics** (a lane of lyrics, on a pink square with a
  speech bubble, for a song with lyrics while no lane shows them). With six lanes it is dimmed.
- **Not on a lane**, a row for each part on no lane, with its lane chip, so any part goes on a lane
  without leaving the panel. Under the parts come **Chords** while no lane shows them, and
  **Lyrics** for a song with lyrics while no lane shows them, each on its square; the **–** at the
  right of either makes a lane showing it.

With no lane yet, the panel says so, above New lane.

**Edit**, the pencil in the panel's header, shows or hides what makes and fills lanes: each lane's **+**, **New lane** and **Not on a lane**. Lit, they show; off, the panel holds the lanes
and their parts alone, for playing. A part's lane chip still moves it. With no lane yet they show
whatever Edit says, since there is nothing else to do. It is on at first, and the app remembers it.
On a phone the pencil is beside close, and **Shape** stays while Edit is off.

**A part's lane chip** is its lane's letter badge, or a dim **–** while it is on no lane, and is
the same on the Lanes panel and the Parts panel. A click opens a list: first **No lane**, which
takes the part off its lane so it is only heard; then the lanes, each by its badge and its name (or
what it shows, while it has none), the part's own lane checked, and a lane of the song's chords or
of the lyrics left out, since parts do not go there; and last **New lane**, led by the same outlined
**+** in the color of the letter it would take,
which puts the part alone on a new lane (dimmed with six lanes, or while the part is already alone on its
lane). Under a line, the list ends in **Set as chord part**, which makes the part the song's
[chord part](#parts); it is ticked while the part is the one, and picking it then goes back to
**Auto**. It is dimmed for a part that names no chords, and left out on a phone. **Right-click** the chip, or **long-press**
it on a touch screen, to put the part alone on a new lane at once, on either panel.

A lane made or filled from the Lanes panel, with **New lane**, a lane chip's list or its
right-click, is unfolded there, so you see the part on it.

**Every choice among named values opens a list**, here and in every panel: a lane's settings, a
part's lane, the chord part. The list opens under the button that asked for it, the current value
checked; a click, or a tap, picks a value and closes it, and a click anywhere off it closes it as
it was. A list longer than the window scrolls. Numbers stepped up and down, such as the speed or
the transpose, keep their **−** and **+**, and choices that already show every value, such as the
colors, stay as they are.

Clicking a part's row picks it, as clicking its notes on the screen does, and clicking its number
[finds its notes](#parts) for two seconds. The header holds **Arrange** (a box split in three, see
[Where the lanes stand](#where-the-lanes-stand)), **Edit** (a pencil, see above), **Views** (a bookmark, see
[Views](#views)), a pair of chevrons that unfolds every lane of notes, or folds them all once all
are open, the double arrow that makes the panel **slim** (narrower, its switches pictures
alone) and back, and close. The app remembers slim or whole for the next time it starts.

### A lane's settings

The badge saying what a lane shows opens the lane's settings as a list. A row with a **›** opens
its values in the list's place, the current one checked:

| Row | Values |
|---|---|
| **Shows** (a lane with parts) | **Notes** or **Chords**, keeping the lane's parts. A dedicated lane, of the song's chords or of the lyrics, has no Shows row: what it shows is fixed, and a lane of lyrics is made from **New lane** alone. |
| **From** (the song's chords, and a [chord sheet](#the-chord-sheet)) | **Chart** (dimmed unless the song has a chord chart), **Detected** or **Chord part**. A new lane of chords, or a lane turned to chords, takes the chart when the song has one, else **Detected** |
| **Drawn as** | Chords: **Keys**, **Guitar**, **Ukulele**, **Staff** or **Names**. Notes: **Keys** or **Staff** ([a staff lane](#a-staff-lane-of-notes)). Lyrics: **Karaoke** or **Sheet** ([the chord sheet](#the-chord-sheet)) |
| **Bass** (chords on keys or a staff) | **Auto**, **On** or **Off** |
| **Clef** (on a staff) | **Auto**, **Treble** or **Bass**, and on a lane of notes **Grand** |
| **Capo** (chords on a guitar, a ukulele or as names, and the lyrics) | **None**, or the fret it is on, **1** to **7**, with the key you then play in: **3, plays in G** ([a capo](#a-capo)) |
| **Simplify** (notes) | **As written** (the default), or **Repeats and octaves merged**: a key struck again and again in the same chord falls as one long note, a dark cut across it at each strike, and of a chord's keys of one letter only the lowest is drawn. For an accompaniment that strums or picks a chord over and over, or doubles it in octaves: the same chords, with far fewer notes to read. The sound is untouched; a lane with the tune is best left as written, as its repeated notes would merge too |
| **Simplify** (a chord sheet) | **Whole chords** (the default), or **No sevenths or basses**: `G7/B` is written `G`. A detected seventh or bass is wrong more often than the rest of the chord |
| **Drums** (notes, with a drum part on the lane) | **By drum** (the default), six tracks: every hi-hat on one, every tom on one, and so on; or **Every sound**, a track for each of the thirteen drum sounds |
| **Rename** | Type the name, then **Enter** |
| **Remove lane** | Takes the lane away; the parts on a lane of notes go on no lane, where they are heard. A lane with parts on it, or of chords or lyrics, asks first: the row reads **Sure? Remove lane**, and a second click removes it |

**Click the ⋯ at the top right of a lane on the Stage**, or right-click anywhere on the lane (a
long press on a touch screen), to change it without opening the panel: a menu opens where you
clicked, headed by the lane's letter and name. It holds
**I play**, **Solo** and **Hide**, ticked while on (a lane of chords or of lyrics has **Hide**
alone), then the rows above, each opening its values in the menu's place. A click on a row does
it and closes the menu, and a click anywhere off it, or **Esc**, closes it as it was. A right-click
on a part's picture in the lane's label still solos the part, and one on a drum pad still solos
the drum.

### Lanes of chords

A lane of chords with parts on it draws the chords of their notes in place of the notes: turn a
lane of the parts you play to **Chords** to see their chords. The parts sound as on a lane of
notes, with **I play** and **Solo**, and more go on it from a part's lane chip. When its last part
leaves, it goes, as a lane of notes does.

A lane of chords with no part is the song's chords, a dedicated lane: it takes no parts and stays a
lane of chords (see [Lanes](#lanes)). **Chords** under **New lane** or **Not on a lane** makes one,
and it draws the chords from one of three places (**From**, offered only on it):

- **Chart**: the song's own chord chart, dimmed in the list unless the song has one.
- **Detected**: the chords found in the notes of the song's parts, all of them together, so a bass
  line under a tune is enough. A song where it finds none says *No chords*.
- **Chord part**: the chords of the song's [chord part](#lyrics).

Each chord falls as a little keyboard diagram of just the keys around it, its keys lit and its
name over it, lined up with the keys below; it falls on into the keys as a note does, and as it
reaches them those keys light until the next chord. A thin bar rises from each lit key of a
diagram, as long as the chord lasts, like a held note. The keys are lit in the notes' colors, by
whichever way the notes are colored (Shift+F1, Shift+F2, Shift+F4: by pitch, by part, the lane's
first part's, or by octave) and softer with Softer colors, so each key matches the same key's
notes on the other lanes. Turn off **Chord keys in note colors** in the View panel
(`--chord-note-colors off`; on at first) to light every chord key in one blue instead. With note
names on, each lit key of a diagram carries its letter, larger than a falling note's where the
diagram has room for it: the taller the diagram and the wider its keys, the larger, all of one
chord's letters at one size. The chords sit in the octave under middle
C, each in the inversion nearest the one before, so the hand moves as little as it can. A chord
over another bass (`E/B`, E with B in the bass) has that bass as one more key under the chord. To
light only the chord's own keys, turn off **Slash chord bass** in the View panel (`--chord-bass
off`); a lane's **Bass** setting (Auto, On, Off; `--lane-bass C:off`) sets it for that lane alone,
say for a right hand that leaves the bass to the left. The name keeps the bass either way. Chords
follow the song's transposition. Put the melody on one lane and its chords on another to practice
both hands, or play the chords into a keyboard's accompaniment style. Lanes of chords can be as
many as there are free letters, so the same chords can fall as keys on one lane and as a guitar's
neck on the next.

A lane of chords can be drawn for a **guitar**, a **ukulele**, or a **staff** instead of keys
(**Drawn as**; `--lane-instrument C:guitar`). The lane's keys give way to the instrument's
strings: each chord falls as a row of fret numbers across them, as a line of tab writes it (`x 3 2
0 1 0` for C, `x` a string not played, `0` an open one), with a bar up each string it sounds for
as long as it lasts (hollow for an open string, as its ring on the neck is), onto a neck at the
foot of the lane. The neck shows the chord sounding as a chord box does, its frets dotted and its
name beside it, an `x` over a string left out and a ring over an open one, and the first fret's
number beside it when the shape sits higher up the neck. Turn on **Note names on the neck** in the
View panel (`--neck-names on`; off at first, and apart from the note names on the falling notes)
to letter each dot with its note where it has room; each open string's ring then grows nearly to a
dot's size to carry its own, so every note of the chord is named, and a note played on two
strings, an octave apart, shows the same letter on both. Each chord is held the easiest way, the
same way each time: the open shapes chord charts print, and a barre past them (F as `133211`); on a
guitar the lowest string played is the chord's bass, so `C/E` starts on its E, and the lane has no
Bass setting.

On a **staff** (`--lane-instrument C:staff`), each chord falls as a framed mini-staff card with a
clef and stacked noteheads whose shape (whole, dotted half, half, quarter, or eighth) reflects its
length in beats, with a subtle card-width hold band rising from its top to the next chord, onto a
stationary staff at the foot of the lane showing the chord sounding. The lane's **Clef** (Auto,
Treble, Bass; `--lane-clef C:bass`) chooses the clef: Auto picks bass when the parts the chords
come from (the chord part, or the song's parts for Detected) sit below middle C, and treble
otherwise or for a chart; treble shifts chords up an octave so they sit inside the treble staff.
The **Bass** setting stays for slash chords, **Staff notes in note colors** in the View panel
(`--staff-note-colors on`; off at first, separate from *Chord keys in note colors*) colors the
noteheads, and **Note names on the staff** in the View panel (`--staff-names on`; off at first)
draws note letters beside the noteheads.

With **Names** (`--lane-instrument C:names`), a lane of chords shows just the chords' names: each
falls large and centered, over a thin bar as long as the chord lasts, and the foot of the lane
names the chord sounding in big letters, with the next one after an arrow. Turn on **Chord names
in root colors** in the View panel (`--chord-name-colors on`; off at first) to write each name in
its root note's color, so an F chord is F's blue and an A minor A's magenta.

A lane's settings are saved in the song's views.

### A capo

If you play with a capo, set the fret it is on as the lane's **Capo** (`--lane-capo C:3`). The lane
then shows the shapes you hold, not the chords that sound: with a capo on fret 1, an F is shown as an
E. The sound does not change, and neither do the other lanes, so a pianist beside you still reads F.
To move the song itself to another key, transpose it instead. The capo then stays on its fret, and
the shapes follow the new key.

- **On a guitar or a ukulele**, the names and the fret numbers are those of the shape, its frets
  counted from the capo. The neck shows the capo in place of the nut, its fret at the left and the
  chord that sounds at the right: **sounds F**, or **= F** where there is less room. The colors and
  the letters on the neck stay those of the notes that sound, as on the other lanes.
- **With Names**, the names are those of the shapes, and the foot of the lane says **Capo 1 · sounds
  F**.
- **On [the chord sheet](#the-chord-sheet)**, the chords are the shapes, and the line at the top gives
  both keys: **Capo 3, key of G, sounds in Bb**.
- **On a karaoke lane**, [the chords over the words](#chords-over-the-lyrics) are the shapes, and the
  foot of the lane says **Capo 3**. The song's own chart is then read rather than shown as the file
  writes it: `LA-` becomes the name of a shape, such as `F#m`, it follows a transposition, and a mark
  that is not a chord is left out.

The lyrics above the notes are for everyone, so their chords ignore the capo. A lane of notes, or of
chords on keys or a staff, has none.

### Where the lanes stand

The lanes stand on the Stage in **boxes**: the Stage is one box, split side by side or one over
the other, and each half is a lane or is split again. Nobody has to arrange anything: **a new lane
halves the largest box**, along its longer side, so a second lane stands beside the first on a
wide window, and a third under the second. A new lane takes its letter's place, read left to
right and top to bottom, as the shapes in **Shapes** stand the lanes. A hidden lane's box closes up
and the others take its room; shown again, it comes back where it was. A lane that goes keeps its
place too, for when it comes back.

A box keeps its size while the song plays. Its lane's keys stretch to fill its width, until a
white key is a little under half as wide as the keys are tall: the notes fall as wide as their
keys, and wider ones would run into each other, a chord's notes one block of color. Past that the
keys are centered in the box, dark on either side, so auto-fit changing the keys never slides the
lanes about. However short the keys, a note stays wide enough for its letter. Each lane shows only the keys of the parts on it. If a lane's
keys get too narrow to read, it says **Too narrow** across its top until you widen the window,
widen its box, or put parts on fewer lanes (the **All parts** side skips the warning). A lane of
drums keeps its tracks and pads, stretched to fill its box as keys are.

**Drag the room between two boxes** to share the room between them differently, with the mouse
or a finger: it snaps to a quarter, a third, a half, two thirds and three quarters as it passes
them, and keeps either side from closing up. Over that room the mouse pointer turns into a
two-way arrow.

**Arrange**, the button with a box split in three in the [Lanes panel](#the-lanes-panel)'s header, turns
the Stage into a place to rearrange the lanes (it needs two lanes shown). The notes dim, each box
shows its lane's badge and name large in its middle, and a bar across the top of the Stage says
what to do:

- **Drag a lane** by its box onto another lane's box. Dropped near an **edge**, it docks there,
  the two sharing that box; dropped on the **middle**, the two lanes swap places. Where it would
  land is lit in its color while you drag; dropped anywhere else, nothing changes.
- **Shapes** opens a list of the shapes the lanes shown can stand in, each pictured in the lanes'
  colors, the one they stand in now checked: one row, one column, and every way to group them, up
  to four lanes; for five or six, rows and columns of them. Pick one to stand the lanes so. Each is
  named beside its picture: **Side by side** and **Stacked** for one row and one column, and the
  others by their rows or columns and the boxes in each, top or left first: **Rows: 2 · 1** is two
  lanes over one. A row split again shows its own boxes in brackets, as **Columns: 1 · (1 · 2)**.
  A click on a shape stands the lanes in it and keeps the list open, so you can try one shape
  after another. **Right-click** a shape, or **long-press** it on a touch screen, to stand the
  lanes in it and be done: the list closes and arranging ends, as **Done** does.
- **Done**, **Arrange** again, or **Esc** ends arranging; **Esc** first closes the list of shapes
  when it is open. Arranging also ends on All parts, when fewer than two lanes are shown, and when
  the song closes.

On a narrow window, or a tablet, where the Lanes panel lies over the Stage, Arrange closes the
panel, since it is done on the Stage. A [view](#views) keeps where the lanes stand.

At its top left each lane has its letter badge, its name after it, and the pictures of the parts
on it, each in its own part color, so you can tell them apart however you have the notes colored.
A part's lane chip is in its lane's color too. With more than one lane shown, the lane of the part
picked is framed in blue, keys and all, as a box of the all-parts grid is, so you see which lane it
falls on; so is the lane of chords or lyrics while the Chords or Lyrics line is picked. Picking a part of drums
frames a lane only where the drums have one of their own. A lane of drums shows their tracks, as
[Drums](#drums) says.

**A lane is named after its parts** until you name it: with one part, it is called by that part's
name, as the Parts panel shows it, such as **Electric Bass (pick)**; with more, while every part on
it is of one instrument family, it is called by that family, such as **Keys**, **Bass** or
**Strings**; with parts of two families, by both, as **Keys+Bass**; with three or more it has no
name. The name follows as parts come and go.
**Name a lane** yourself, such as "Right hand": click its name at the top of the lane, pick
**Rename** in its settings, or press **Alt+N** for the lane of the part picked, then type the name
and press **Enter**; **Esc** leaves it as it was, and an empty name takes it away, so the lane is
named after its parts again. Your name always wins over the part's name or the family. The name shows at the top of
the lane, after its letter, in its box while you arrange the lanes, on its card, and in the lists
of lanes. A view keeps the name you gave it.

### The keys for lanes and parts

The keys work with the panels closed too:

| Key | What it does |
|---|---|
| the part's number | Put it on a lane, or take it off its lane. A part goes back on the lane it was last on, or on a new lane when that one has gone |
| **Shift** + number | Mute it or unmute it (its own Mute, as on the Parts panel) |
| **Ctrl** + number | Solo it or unsolo it (its own Solo) |
| **Alt** + number | Move it to the next lane of notes, then to a new lane, and round |
| **Alt+Shift** + number | Put it alone on a new lane |
| **0** | Take every part off its lane, as the song opens; lanes of chords and of lyrics stay |
| **Shift+0** | Unmute all |
| **Ctrl+0** | Unsolo all (a soloed lane stays soloed) |
| **Alt+N** | Name the lane of the part picked: type, then **Enter** |
| **R**, or **Reset** in the Parts panel | Put everything back as the song opened: All parts, no lanes (of chords and lyrics too), nothing muted or soloed, every part in its automatic color, the chord part back to the song, every drum sounding. Press or click it twice: the first asks "Sure?" |
| **Tab** (or **F3**) | Open or close the Lanes panel |
| **F4** | Open or close the Parts panel |
| **Ctrl+Tab**, or **right-click Lanes or All parts** (a long press on a touch screen) | Hide any open panel and All parts so only the Stage remains, or restore what the previous one closed (opens the Lanes panel if none) |

Lanes have no keys of their own: a lane's switches are one click on its card. **Alt+0**, **Alt+[**
and **Alt+]** do nothing.

### More than nine parts

Every part, including those past 9, can be reached with the panels' cursor:

| Key | Does |
|---|---|
| **Page Up** / **Page Down** | Move the cursor. With the Lanes panel open, the part is selected there and its lane's card unfolds; otherwise the Parts panel opens on it |
| **Enter** | Put the part under the cursor on a lane, or take it off |
| **Shift+Enter** | Mute it |
| **Ctrl+Enter** | Solo it |
| **Alt+Enter** | Move it to the next lane |
| **Alt+Shift+Enter** | Put it alone on a new lane |

The part under the cursor is lit and outlined, on either panel, and the panel scrolls to keep it in
view.

### A staff lane of notes

A lane of notes can be drawn on a staff instead of keys (**Drawn as** **Staff**; `--lane-instrument
A:staff`): every note of its parts sits on the staff by its pitch, and they move right to left
past a dashed green **play line**, as notes fall on the other lanes. Play a note as its head
crosses the line. Right of the line is what is coming, left of it what was just played. Where a
note stands says when it is played, so the rhythm reads as distance, as on the falling notes, and
its note value says how long it lasts (below). Notes moving sideways move as many
pixels a second as the notes fall on the other lanes, so every lane keeps one speed, and a staff
lane can stand beside lanes of keys, each player reading their own.

- **Clef** (`--lane-clef A:grand`): **Auto** picks the treble clef when nine notes in ten of the
  lane's parts fit it with three ledger lines at most (F3 and up), the bass when they fit the bass
  (G4 and down), the one nearer the middle of the notes when both do, and the **Grand** staff,
  treble over bass joined by a brace and split at middle C, when neither does. It is chosen for
  the whole song, so the staff never changes while it plays. **Treble**, **Bass** and **Grand** fix
  it.
- **Guitars and basses are written an octave above where they sound**, as their printed music is, with
  a small **8** under the clef: a lane of guitars alone on the treble clef, a lane of basses alone on
  the bass. The sound does not change, and the keys you hold are written the same way. With other
  instruments on the lane, or a guitar and a bass together, every note is written where it sounds. To
  have that on a guitar's or a bass's lane too, pick a clef instead of **Auto**.
- **The key**: the clef and the key signature stay at the left, the notes sliding under them. The
  key is the file's key signature, moved with the song's transposition. Most files played in by
  hand write none, or write C major whatever the key; for a song with none, or with C major alone,
  the key is worked out once from the lane's notes over the whole song, so a song in D gets two
  sharps rather than a sharp on every F and C. C major beside another key, or A minor, is kept as
  written. A minor key is written with its relative major's signature, as printed music is. It is
  an estimate: where the notes name no key, the staff is in C. Each note that differs from the key
  has its sharp, flat or natural, every time, as nothing carries through the bar; which of the two
  names a black key takes follows the key, so D minor has C♯ and not D♭. Where the key changes a
  thin double bar crosses the staff, and the signature at the left changes as the double bar reaches
  the play line.
- **The time signature** (4/4, 3/4, 6/8…) stands after the key signature, and changes as the
  song's does when it reaches the play line. Where the play line stands near the left of the lane,
  its numbers are drawn smaller, down to half their size, so the line stays where you put it.
- **Bar lines** cross the staff at every bar; with **Beat lines on the lanes** in the View panel,
  fainter ones mark the beats. As in printed music a line never crosses a note: where the bar's
  first note would sit on it, the line stands in the gap just before that note. The notes keep
  their places, so the line can be a little ahead of the bar's exact moment.
- Notes starting within 40 ms of each other stack as one chord, so a chord played in by hand
  reads as one. The staff is as tall as the notes of the song need, its lines no farther apart
  than a line of text and no closer than half of one; a note past the lane's edge is cut off.
- **Note values on the staff** in the View panel (`--staff-durations on|off`; on at first)
  writes each note as a whole, half, quarter, eighth, sixteenth or thirty-second note, dotted where
  it is, from how long it lasts in the song's beats. A note played up to the next one, or held a
  little into it (up to a quarter of a beat, or of the time between them), takes the value of the
  time to the next note on its staff; a note held longer over the next ones, or let go well before,
  takes the value of how long it sounds. Notes of one chord
  with different values are written as voices, the highest stemmed up and the others down. Eighths
  and shorter in one beat are joined by beams, and eighths with nothing shorter among them by the
  half bar in 4/4 and the whole bar in 3/4, as printed music writes them; a longer note held under
  or over them does not break the beam. A short note alone keeps its flag. A beat played in thirds
  is a triplet: its notes and rests stand under a small **3**, with a bracket where no beam joins
  them all, and so do swung eighths, a quarter and an eighth of a triplet. Where a staff is silent,
  its rests are written: from where the last note's value ends to the next note, split at every bar
  line and on the beats, as printed music splits them, each rest standing at the moment it starts
  (two and a half beats from beat two of 4/4 are a quarter rest, a quarter rest and an eighth rest).
  A gap shorter than three quarters of a sixteenth has none, so a note let go a little early is not
  followed by a tiny rest; on the grand staff each staff has its own. There are no ties. The values
  are as good as the file's timing: a file played in by hand without a click track has beats that do
  not match the music, and odd values and rests. Off, a note's length is a bar along its line or
  space, its tail, and there are no rests: the gap shows the silence.
- The heads are blue, or in the notes' colors with **Staff notes in note colors**, carry their
  letters with **Note names on the staff**, and go dark once they sound with **Darken struck
  notes**, as on the chord staff.
- **Staff play line** in the View panel (`--staff-line 25|33|50`; 25% at first) stands the play
  line a quarter, a third or half of the way across the lane, always clear of the clef and key.
- **The keys you hold** on a MIDI instrument show as hollow heads just left of the play line, in
  the held keys' color, with their sharps, flats or naturals against the key, so your note stands
  beside the one to play. On the grand staff each goes on the staff it belongs to, middle C and up
  on the treble.
- **The loop's A and B** are vertical lines across the staff, lettered, as they are lines across
  the falling notes.
- **Clicking a note** on the staff picks its part, as clicking a falling note does.
- **The chords' names** run along the top of the staff, each where the chord starts, as chords go
  over the lyrics and in their colors (a chord over goes dimmer; the one sounding stays at the
  left edge until the next comes). They are the lane's own, with **Chords on the lanes** on and
  chords found in its parts, or else the chords over the lyrics, with **Chords over the lyrics**
  on, so a staff of the melody alone still names what the band plays. With neither, none.
- A staff lane has no keys, so auto-fit, the lane's keyboard and the played chord's names leave it
  out. Drum parts on it are not drawn on the staff (they light the pads); a lane with only drums
  stays a lane of drums. A lane of chords set to a guitar, ukulele or names, turned to notes, draws
  keys.

Give a staff lane a wide box to read further ahead, such as the full width across the top of the
layout.

### Lanes on the command line

Lanes are named by their letter on the command line too:

| Option | Does |
|---|---|
| `--lane B:3,4` | Puts parts 3 and 4 on lane B |
| `--lane-name "A:Right hand"` | Names lane A |
| `--lane-type C:chart` | What lane C shows: `notes`, `chords` (the chart when the song has one, else detected), `chart`, `detected`, `chord-part`, or `lyrics` |
| `--lane-instrument C:guitar` | What a lane is drawn as: of chords, `keys`, `guitar`, `ukulele`, `staff` or `names`; of notes, `keys` or `staff`; of lyrics, `keys` (karaoke) or `sheet` |
| `--lane-bass C:off` | A lane of chords' slash chord bass: `auto`, `on` or `off` |
| `--lane-clef C:bass` | A lane's clef on a staff: `auto`, `treble` or `bass`, and on a lane of notes `grand` |
| `--lane-capo C:3` | A lane's [capo](#a-capo), on chords drawn on strings or as names and on the lyrics: `none`, or a fret from `1` to `7` |
| `--lane-simplify A:on` | Whether a lane of notes draws them simplified, repeats and octaves merged: `off` (the default) or `on`. On a chord sheet, whether its chords are written without sevenths and basses |
| `--lane-drums D:sounds` | How a lane of drums splits its hits: `drums` (one for each drum, the default) or `sounds` (a track for each sound) |
| `--i-play A,B` | Turns I play on for lanes A and B |
| `--lane-solo A` | Solos lane A |
| `--lane-hide C` | Hides lane C |
| `--layout "A|(B/(C|D))"` | Where the lanes stand: `|` puts two side by side, `/` one over the other, brackets group, and a share as a percent follows a box, as in `A:40|B` (A takes 40% of the width). Letters only, each lane made by the other options once |

`--part 1,3` puts parts 1 and 3 on lane A, unless `--lane` places them. A lane given as a number,
as in `--lane 2:3,4`, is refused with a message giving the letter form, and `--lyrics-lane` is
refused too: use `--lane-type D:lyrics` for a lane of lyrics.

### Views

A **view** puts the lanes and parts back as you set them, in one pick: which lanes there are, by
letter, with their names, what each shows and its settings, I play, Solo and Hide; where they
stand on the Stage; which lane each
part is on; which parts are muted or soloed, and their colors; curated or by channel; the chord
part; and the drum tracks muted or soloed. Save as many as you like for a song, such as "Right
hand" or "Bass and drums".

- **V**, or the **Views** button in the [Lanes panel](#the-lanes-panel)'s header, opens the song's
  views. Click one, or press its number, to put it back. **Save as new view** saves the lanes and
  parts as they are now, as "View 1", "View 2" and so on.
- Once you change a part after putting a view back, an asterisk follows its name in the list, and the list offers **Save changes
  to** that view. Nothing asks you to save: pick another view or carry on as you like.
- **F2** renames the view picked: type the name and press **Enter** (**Esc** keeps the old one).
- **Delete**, or a right-click on a view, deletes it; press or click it again to confirm.
- Renaming and deleting need a keyboard, so on a tablet the list says only what a tap does: a tap
  applies a view, a tap away closes the list.
- A view belongs to the song's file, wherever it is: the same file in another package, or opened
  on its own, has the same views. If the song's parts have changed since, the view puts back the
  parts it still finds and says how many it did not.
- A view saved before lanes had letters puts its parts back on lanes lettered A, B, C… in the order
  of its old lane numbers, with their names and settings, so the song sounds as it did: a lane
  whose parts were all played by you becomes a lane with I play on, a part that was off goes on no
  lane and is muted, and the chords and the lyrics become lanes of chords and of lyrics. Lanes past
  the sixth leave their parts on no lane. The shape the lanes stood in is not kept: they stand as
  new lanes do, and you can [arrange](#where-the-lanes-stand) them and save the view again.
- A song opens [as you left it](#a-song-opens-as-you-left-it), not as its last view: a view puts
  its setup back only when you pick it. The speed, the transpose and the loop are not part of a
  view.
- Views are yours, never in the package: a file per song in your **views folder**,
  `PianoMachine\Views` in your Documents. The **Settings** list shows it; pick that line to
  choose another. If the old folder has views, you are asked whether to bring them along. On a
  tablet the views stay in the app's own folder, and Settings does not show the line.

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

**To send one song's views to an iPad, an iPhone or an Android device**, pick **Show these views as a QR code…** at
the end of the list (it shows once the song has a view). Point the other device's **Camera app**
at the code and tap the link it offers, which opens it in PianoMachine: a view of the same name
there is replaced by yours, your other views are added, and none of its own views are taken
away. The song must be the same packaged song on both.

**To receive views on a computer**, pick **Scan a QR code with the camera…** at the end of the
list. The camera's picture shows in its place, as in a mirror: hold the other device's code up to
it, about a hand's width away, until the picture closes and says what was added. **Esc** or
**Cancel** stops. Any PianoMachine code reads here, a favorites folder's too (which asks which
folder its songs go into; to scan one straight into a folder, use that folder's menu, see
[Songs and packages](#songs-and-packages)), and it is received as above. On a Mac the system asks once whether PianoMachine may use the camera.

## Parts

The **Parts** panel is the song's configuration: what each part sounds like, its color, and the
lane it is on. **Parts**, beside Lanes in the title row, opens and closes it, as does **F4**. Each
part has a row with:

- its **number** on a square in the part's color. Click it to find the part's notes on the
  screen: for two seconds every other part's notes fade back into the background, on every lane
  and in the parts band's lines, while this part's are left exactly as they are. Right-click it (or **long-press** it on a touch
  screen) to open a color picker and choose another color for that part, or **Default** to put
  back its automatic color; custom colors are saved in [views](#views) and cleared by **Reset**;
- a **light**, lit while the part sounds (see [below](#activity-lights-and-colors));
- a picture of its kind of instrument, and its **name**, with a small pink note after the part
  that plays the tune of the words, and a small blue chord after the
  [chord part](#lyrics) while something shows its chords;
- **Solo** and **Mute**, the part's own switches: Solo makes only the soloed parts heard, Mute
  silences it. They are for finding which part makes a sound, or hearing one alone; whether you
  play a lane's parts yourself is the lane's **I play**. Right-click either one, or long-press it
  on a touch screen, to switch it for the part's whole instrument family (every guitar, say): on
  for them all, or off for them all when every one of them was already on;
- its **lane chip**, which opens the same list of lanes as on the [Lanes
  panel](#the-lanes-panel).

A click anywhere else on the row picks the part. The panel fits the window: with many parts it
changes to a denser layout, one line a part with Solo and Mute as pictures, and when even that does
not fit, the list scrolls with the mouse wheel or by dragging it.

The double arrow beside its close button makes it **slim**, and back: a narrower panel where each
row keeps its lane chip and ends in a **⋯** button, lit while the part is soloed and red while it
is muted. It opens a small list with **Solo** and **Mute**, each ticked while on; pick one to switch
it. Right-click the **⋯**, or long-press it on a touch screen, to turn Solo on or off at once. On a
tablet or a phone the slim panel is the one that opens, since the whole one takes a third of
the screen.

**Color by**, the palette left of the double arrow, opens a list of the ways the notes can be
colored, **Pitch**, **Part** and **Octave**, the one in use ticked: pick one to color the notes so.
It is the View panel's **Colors**, one click away while you set the parts up.

**G**, or **Part timelines** in the View panel (in **Lanes and grid**), shows each part's
**timeline** under its name, in the color its notes fall in, as its number is: a bar over every stretch of the song where the part
plays, as high as how busy it is there, with a faint green line where the song is now, once it has started. The buttons stay where
they are, and every part's timeline lines up with the others. The Lanes panel's part rows show
them too, the same way. They are on at first; press it again to hide them, on both panels.
PianoMachine remembers which you chose.

Under the parts are **Chord part**, a list of the parts that play chords with **Auto** first (see [the chord part](#lyrics)),
and **Reset**. **All parts**, which shows every part, is in the title row, left of **Lanes**, so
it is in reach with the panels closed too.

### Curated parts or parts by channel

A song, from a package or a loose file, can have its parts by channel: press **C**, or switch
**Parts by channel** in the View panel's **Lanes and grid**, and again to switch back. By channel, the song has one part per MIDI
channel, named after its instrument, and carries on from where it was, so you can pick out a line
the curator, or the suggestion, merged into another part. The song's fixes and transpose still
apply. Switch back to get the curated parts again.

### Activity lights and colors

A light beside each part's name glows while that part has a note sounding, so you can see which
parts are playing, in the Parts panel, the slim one, and the Lanes panel. On the Lanes panel each
lane has a light too, after its letter, lit while any part on it sounds. The lights are always on.
When notes are colored by part, each name is drawn in its part's color.

A part's color is its kind of instrument's, so a bass is the same red and a piano the same blue in
every song: bass red, guitar green, keys blue, strings gold, synth cyan, winds violet, voice pink
and brass orange. The three kinds a player reads off the screen least take quieter colors instead:
mallets mauve, effects brown, and the drums khaki, since a drum part's hits take each drum's own
color and only its name and its chip ever carry this one. Where a song has more than
one part of a kind, the second and later ones take that color a step paler or deeper, so three
pianos are plainly three pianos and still tell apart. You can override any part's color by
right-clicking (or long-pressing) its number in the Parts panel; custom colors are saved with a
song's [views](#views).

## Drums

Drums show as a row of **drum pads** across the foot of the screen, a band one line of text tall.
Each pad carries its drum's name, or the drum's picture where the name would not fit across it, and
lights up while that drum is being hit, so you can see what the kit is doing without giving it a
quarter of the screen. Nothing falls into the pads.

- In the [all-parts grid](#one-part-at-a-time) the drums are a box of their own, their hits
  falling as on a lane of drums, and no row of pads shows under it; with **Drums in the grid** off
  (**Shift+D**), they are the row of pads under the grid instead, because it costs the boxes
  almost no room. **D** (or `--drums`) keeps the row shown whenever the song has drums and no
  drums' box or lane of drums shows them already, with the drums of parts you are not playing lighting it, to keep
  time by. With the grid and **Drum pads always** both on, the row is drawn once across the whole
  width, never twice.
- The row has a pad for each of the six tracks, however wide the screen: hi-hat, snare, kick, toms,
  cymbals and other drums.
- **To watch the hits coming**, give the drums a lane of their own. That lane shows no keys:
  it is split into six tracks, one for each drum: hi-hat, snare, kick, toms, cymbals and other.
  The lane's **Drums** setting (or `--lane-drums D:sounds`) splits them into thirteen tracks
  instead, for closed, pedal and open hi-hat, side stick, snare, clap, kick, high, mid and floor
  tom, crash, ride and other. Each drum has its color, and its sounds are shades of it, lighter
  to darker left to right: the three hi-hats are all yellows, the three toms all greens, so you
  can tell them apart and still see which drum they belong to. The hits fall down
  the tracks onto that lane's own pads. Put the drums on a lane of their own to see them like
  this beside a melody on another. Drums put on a lane that already has a melody fall in the
  drum row instead, so in the Lanes and Parts panels their lane chip is crossed out in red and
  their name struck through. When the drums are the only thing
  on the screen, they take the whole width.
- Hits on a lane with **I play** on keep their full color, so you can read the part you play; they
  light no pad, since the app does not play them.
- A falling hit is edged in white while it sounds, its box waiting at the hit line until it stops,
  and its pad lights at the same moment. A strong hit falls lighter, with a white triangle pointing
  down across the top of the box; a soft one falls darker.
- **Click a pad** to mute that drum in every part. **Right-click** it to solo it: while any drum is
  soloed, the others are silent. A silent pad is dark, and so are its falling hits; a soloed pad is framed in blue. A pad of the
  six-track row mutes or solos its whole track (every hi-hat, for one).

Drums are not only on MIDI channel 10. When a song turns another channel into a drum part (with
Roland GS's "Use for Rhythm Part" message), those drums play as a drum kit and show on the pads too.

## Practicing

| Key | Does | Start with |
|---|---|---|
| **-** / **=** | Slow down or speed up, in 5% steps from 25% to 150% | `--speed 75` |
| **A** / **B** | Mark the start and end of a loop | `--loop 30,45.5` (0:30 to 0:45.5) |
| **Alt+A** / **Alt+B** | The same, at the exact moment you press | |
| **Backspace** | Clear the loop | |
| **Up** / **Down** | Transpose a semitone up or down, up to an octave either way | `--transpose -2` |
| **M** | Turn the metronome on or off | |
| **Shift+M** | Turn the count-in on or off | |
| **[** / **]** | Make the click quieter or louder, from 10% to 200% | `--click-volume 60` |

- **Speed**: the notes fall at the same pace as the sound. The speed is shown at the top right.
  Each song keeps its own: it opens at the speed it was left at.
- **Loop**: the song goes back to A each time it reaches B, and **Home** goes to A. Press close to the
  beat you mean, a little late is fine: A goes to the nearest beat, and B makes the loop a whole number
  of bars, or of beats where you press far from that. You can start on a pickup, such as beat 4. Where a
  note is played just ahead of the beat, the loop starts just ahead too, so you hear it. In a song whose
  beats do not match its music, as when it was played in without a click, each end goes to the nearest
  note instead. **Alt+A** and **Alt+B** mark the exact moment, and `--loop` takes exact times.
- **Transpose**: the notes fall onto the keys they now sound on. Drums stay as they are.
- **Count-in**: playing from the start, or from A, counts in one bar of clicks first.
- **Metronome**: clicks every beat, the first of each bar higher. The metronome and count-in follow
  the song's own tempo and time signature, at the speed you set.

### Wait mode

With a MIDI keyboard connected as the input, the song can wait for you: at each note of one lane,
or of two with **Both hands**, it stops until you play that note, then goes on. Turn it on with **Wait for me** in the Practice
panel, or **Shift+W**; `--wait` opens the song named with it on. Each song keeps its own, as it
keeps its speed. It needs a MIDI input ([Playing over MIDI](#playing-over-midi)): with none, the
switch is greyed and says so, and **Shift+W** says one is needed and changes nothing. A copy of
PianoMachine built without MIDI has no switch at all.

- **The lane it waits on.** While wait mode is on, every lane of notes has a small hourglass after
  its letter, on the Stage and in the Lanes panel's cards. It is lit, in the lane's color, on the
  lane the song waits on, and dim on the others: click or tap a dim one to wait on that lane
  instead. **Wait on this lane**, in a lane's menu (its **⋯** on the Stage, or its badge in the
  Lanes panel), does the same, and so does **Wait on** in the Practice panel, under **Wait for
  me**, which picks the lane by its letter. One lane of notes is always the one waited on, the first one unless you pick another;
  lanes of chords and lyrics never are. A view keeps the lane it waited on, and so does the song's
  last setup.
- **Both hands.** Turn on **Both hands**, in the Practice panel under **Wait for me**, and the song
  waits on two lanes, one for each hand, going on only once you have played both hands' notes.
  **And on**, under **Wait on**, picks the second lane; both hourglasses are lit, and clicking a
  dim one (or **Wait on this lane**) moves the wait from the lane you picked longer ago. Each
  hand's notes are its own: a C in the left hand and a C an octave up in the right are two keys
  to play, and **Doubled notes** looks only inside one hand's chord. A key both hands play is
  played once. Each lane's keys light on its own keyboard, in its color. A view keeps the switch
  and both lanes.
- **Which notes.** The notes of the lane's parts, as the lane shows them: with **Simplify** on,
  only the notes it keeps. A lane of drums waits for its hits, on the pads.
- **The keys it waits for** pulse in the lane's color on that lane's keyboard, or on its drum
  pads, and turn solid as you strike them. Each key still wanted also carries a ring and glows
  up from the keys behind its note, so you can count them however many notes are falling; its
  ring turns to a solid dot once you have struck it. Once you have struck some of a chord, the
  keys still missing glow lighter, and a key you hold whose note is not in the chord at all
  glows red.
- **The notes already played go dark** while wait mode is on, on every lane, as **Darken struck
  notes** draws them, and the notes it waits for stay bright: the notes you struck before, still
  falling past the hit line, are not taken for the ones to play.
- **Which octave.** At first a note counts played in its own octave or one above or below, since
  a keyboard's octaves are not always the song's (a small keyboard, or its octave buttons
  pressed). **Octaves**, under **Wait for me** in the Practice panel, sets it: **Its own** for
  the very key, **±1 octave**, or **Any** octave; `--wait-octaves exact|near|any` at the start.
  It is your keyboard's, so it stays as you set it for every song. Each key you strike counts for
  one note only: where a chord has the same note in two octaves beside other notes, strike two
  keys of it (unless **Doubled notes**, below, says one is enough). A note alone in two or more octaves (a C under a C, and nothing else) is one note:
  any one key of it is enough. A key
  counts for the note it was played with: play the upper notes of a chord an octave low, and the
  key you struck counts for the upper note, not for the same note in the bass. Drums are
  always their own pad.
- **Bent notes.** A note the song bends to another key (a B bent up to C, drawn with **Show
  bends**) counts played on its own key or on the key it bends to, in the same octaves. The ring
  is on its own key; the key it bends to has a fainter, thinner ring while the note is still
  wanted. It is still one note: one key of the two is enough.
- **A chord's doubled notes can be left out.** **Doubled notes**, under **Wait for me**, says
  which keys a note needs when the chord has it in more than one octave; `--wait-doubles
  all|no-bass|one` at the start. It stays as you set it for every song.
  - **All** (at first): every key of the chord.
  - **No bass**: the song goes on without the chord's lowest note when the same note is in the
    chord higher up (a bass A♯ under an A♯ above), once you have struck the rest.
  - **One**: one key of each note is enough, in whichever octave. In A♯3, D♯4, G4, D♯5, G5,
    strike an A♯, a D♯ and a G, with either hand's keys.
- **How it waits.** At a chord, every note of it must be struck; a key still held from the note
  before must be struck again. You may strike them one at a time, but each within a second of
  the one before: wait longer and the ones you struck are forgotten, so play the chord again.
  **Chord time**, under **Wait for me**, gives you **1 s**, **2 s** or **3 s** between the keys;
  `--wait-chord 1s|2s|3s` at the start. It stays as you set it for every song. Wrong keys are ignored: the song just keeps waiting. What was
  already sounding rings on while it waits, and the metronome and lyrics wait with it.
- **Playing in time, it never stops.** A note struck as it reaches the keys, or a little early,
  lets the song go straight on, so you can play along and it waits only where you hesitate.
- **If the MIDI input goes** while the song waits, the song pauses and says so; with no input it
  plays through, and waits again once one is connected.

### The panels

The **Practice** panel has the same aids: speed and transpose − and + (right-click, or long-press
on a touch screen, speed − or + to step by 10% instead of 5%), **Wait for me** and its **Octaves**,
**Chord time** and **Doubled notes** (with MIDI only), the [hit line](#the-keyboard) and **Darken
struck notes** (the View panel's own, here too),
the metronome, the count-in, the click volume, and the loop, with **Start here**, then **End here**, then **Clear**.
The bottom bar's **Loop** button does the same three steps. Last come the aids to reading the
notes, also the View panel's own: **Note names**, **Note names on the staff**, **Staff notes in
note colors**, **Note values on the staff** and **Note names on the neck**.

The **View** and **Settings** panels are in sections, each headed by its name and a line saying
what it holds. Click a heading to fold the section away, and again to open it; the button beside
the panel's close button folds every section, or, with any folded, opens them all. Which sections
are folded is remembered. A setting that only matters with another one on shows only then: the
repeated note names with the note names, the last chord with chords on the lanes, the split with
the chord you play, and your keyboard's size with your keyboard shown.

The **View** panel has what the screen shows:

| Section | Holds |
|---|---|
| **Lyrics** | Show the lyrics, two lines above the notes, chords over the lyrics (off, the chart or the chord part), the size of a chord sheet's letters |
| **Falling notes** | Note names, name repeated notes, color by pitch, part or octave, the color guide, softer colors, note strength, darken struck notes |
| **Chords** | Chords on the lanes, the last chord in the corner, chord keys in note colors, chord names in root colors, note names on a guitar's neck, the slash chord bass, and the chord you play and its split (with MIDI only) |
| **Keyboard** | Fit to what is playing, and your own keyboard and its size (with MIDI only) |
| **Lanes and grid** | The hit line, the staff play line, beat lines, all parts as a grid, the grid at full speed, the drums in the grid as a box, the drum pads always, the timeline under the seek bar, the part timelines, a packaged song's parts by channel |

The **Settings** panel has what you change least:

| Section | Holds |
|---|---|
| **Sound** | The sound bank playing (**Choose…** another, and how its download is going), and the **Note timing** of the falling notes against the sound, earlier for a television's picture delay |
| **MIDI out** | The device the song is sent to (**Change** opens the list), the volume sent, and fewer messages for a slow link |
| **MIDI in** | The device you play on, the channels heard, MIDI thru, and Bluetooth MIDI pairing on a tablet or phone |
| **Language** | The language, and the instrument names translated or in their original English |
| **General** | Keep the screen on (on a tablet or phone), the views folder (not on a tablet), and **Playing from outside**: off, this device, or the home network, with the address and code ([Playing from outside](#playing-from-outside)); and the **Song library** in use, which **Change** chooses ([A song library for the house](#a-song-library-for-the-house)) |
| **Updates** | **Look for new versions** on its own (on until you switch it off), and **Check now**, under the version you have |
| **About** | **Licenses**: what the app contains and the license of each, and the sound bank it downloads. Click a line to read its text |

**A newer version** is offered over the song list, a few seconds after PianoMachine starts and at
most once a day: **Download it** (the setup program on Windows, the package on macOS, the `.apk` on
Android, the `.ipa` on an iPhone or iPad, which you sign before installing), or **Open the release
page** on Linux, where you pick your file; **Skip this version**, which says no more of
it; or **Later**. It opens in your browser, and you install it as you installed this one:
PianoMachine downloads and installs nothing itself. While a song is open the offer waits for the
song list. **Check now** looks at once, even with looking switched off or the version skipped, and
says what it found. A copy installed from Google Play is updated by Google Play: it does not look,
and has no Updates. Its About also opens the [privacy policy](PRIVACY.md).

**Ctrl+,** opens and closes the Settings panel, and **Esc** closes any panel, and does nothing
more: **Shift+Esc** is the key back to the song list. The keys for each
setting still work as before, and every change is remembered.

## Rehearsing with a band

A band can read one song from one screen, while PianoMachine plays the parts nobody in the room
plays. Use a screen everyone can see, such as a television or a computer connected to a projector,
and loud enough speakers.

**Set the song up once:**

1. **Give each player a lane.** In the [Lanes panel](#the-lanes-panel), pick each player's part in
   **New lane**. There are six lanes at most, and three on a phone.
2. **Show each lane as its player reads it**, in [the lane's settings](#a-lanes-settings): **Keys**
   or **Staff** for notes, and **Guitar**, **Ukulele** or **Names** for chords. Drums on a lane of
   their own fall in [a track for each drum](#drums). A lane of [lyrics](#lyrics) is for the singer.
3. **Turn on I play** on the lane of every player who is there. Those parts fall in silence, and
   the rest of the song sounds. A lane of the song's chords or of lyrics has no **I play**: to
   silence the part its player takes over, **Mute** it in the [Parts panel](#parts).
4. **Name the lanes** after the players, and [arrange them](#where-the-lanes-stand) as you stand.
5. **Save a [view](#views)**, such as "Full band". Save another for each lineup you often have: with
   "No bass", the bass lane has **I play** off, so the bass is heard.

**In the rehearsal:**

- **Start together** with the count-in (**Shift+M**): one bar of clicks before the start of the
  song, or before A when you press play there. The loop goes back to A with no count-in. The
  metronome (**M**) keeps clicking all through the song.
- **Repeat a passage** with the loop (**A** and **B**), slower at first (**-** and **=**). See
  [Practicing](#practicing).
- **Find the singer's key** with **Up** and **Down**. The falling notes and the lanes of chords
  follow it. Chord names taken from the file's chart, over the lyrics or across the lanes, stay in
  the original key: choose the **chord part** for them instead. The key is not kept with the song or
  a view: set it again each time you open the song.
- **Hear one part alone** with **Solo**, when someone is unsure of a line.
- **Run the song from a phone** or a tablet, with [the page in a browser](#the-page-in-a-browser) or
  [the app as a remote](#controlling-another-pianomachine). Both need the devices on one network.

**Before the rehearsal**, each player can practice their own part on their own device, with the same
song package. [Send them the song's views as a QR code](#views) to give them the same lanes.

Two PianoMachines do not play in time with each other. In the rehearsal, play the song on one, and
use the others only to control it.

## Lyrics

A KAR or MIDI file with lyrics shows them on a line of their own above the falling notes, never over
them. The line being sung and the next one alternate between the left and right halves of the
screen (a line too long for half the screen is shown alone), and the words turn amber as they are
sung. Turn on **Two lines above the notes** in the View panel (or start with `--lyrics-lines 2`) to stack the
two lines one above the other instead, each centered across the full width and shrunk only when too
long for the window. **L** hides and shows that line, giving its space back to the notes; `--lyrics off` starts
with it hidden.

**The lyrics can have a lane of their own**: pick **Lyrics** in **New lane**'s list on the
[Lanes panel](#the-lanes-panel), or turn a lane's **Shows** to Lyrics, or start with `--lane-type
D:lyrics`. There is one lane of lyrics at most. It holds no parts: the words are drawn there as a
karaoke screen shows them, two lines, one above the other, large, each shrunk only when too long
for the lane, and the line above the notes goes away while the lane shows them. So the words sit
beside the part you play, on a lane of their own. With no other lane, the whole Stage is the
karaoke screen. Like any lane, it has **Hide**, and **Remove lane** in its settings takes it away;
a view keeps it, and **Reset** takes it away.

So the lyrics show while **L** is on, or while a lane of lyrics is shown on the Stage: a lane of
lyrics shows the words whatever **L** says, and **L** is then only for the line above the notes
where the lane is not drawn. **All parts** shows the instruments across the whole stage on its
own; the lane of lyrics shows only on the Stage, and while it is hidden or All parts shows, the
words are on the line above the notes if **L** is on, and nowhere if it is off.

A lane chip is struck with a red cross while what it names is not drawn on that lane: a part of
drums alone on a lane where a melody is, whose hits show on the drum pads instead.

### The chord sheet

**The lane of lyrics can be a chord sheet**, the page a band rehearses from: set its **Drawn as**
to **Sheet** (`--lane-type D:lyrics --lane-instrument D:sheet`). The whole song stands in place,
the chords over the letters they are played on. The line being sung is highlighted where it
stands, its words turning amber as they are sung, and the chord sounding is lit.

- **It is one long page**, in a typed page's letters, which are all as wide, with a blank line
  between lines. It rolls up steadily as the song plays, keeping the line being sung in the
  middle, from the first to the last. It always follows the song: a click, the wheel or a finger
  does not move it.
- **Chord sheet letters** in the View panel (`--sheet-size small|medium|large`; medium at first)
  sets how large the letters are. They also grow with the lane, and shrink where the song's lines
  would not fit across: in a song of long lines, *large* may be little larger than *medium*.
- **Chords with no words** are there too: a turnaround after its line's last word, and an intro, a
  solo or an ending as rows of chords.
- **The line at the top** says the song's key, where its chords come from and, for detected
  ones, how far to trust them: **mostly right**, **check them by ear**, or **often wrong in this
  song**. A chord in a **dimmer color** is a guess: check it first. A key marked *estimated* is
  worked out from the notes, as most files write none.
- **Chords come from** the song's own chart when it has one, and are detected from the notes of
  all its parts otherwise. **From** in the lane's settings picks another source. They follow a
  transposition, and are spelled as the key writes them (`Ab` in F, `G#` in E).

Detected chords are a start, not a chart. Against the chord charts in about 5,000 files, they had
the right root and major or minor 86% of the time. In songs the sheet calls **mostly right** it
was about nine times in ten; in those it calls **often wrong**, about two in three.

### Chords over the lyrics

**Chords over the lyrics** (the View panel; off at first) writes the song's chords above the
words, each over the letter being sung when it starts, and the chord already sounding at the
start of each line. It takes them from one of two places:

- **Chart**: some files mark the song's chords among their lyrics. They are shown as the file
  writes them: a file in solfège shows `LA-` for A minor, and a transposed song still shows the
  chords of the original key. Start with `--chords chart`.
- **Chord part**: the chords found in the song's chord part, below, in English and following a
  transposition, for the many songs with no chart. Offered when a part plays chords. Start with
  `--chords part`.

**The chord part** is the part whose chords the lyrics, the lanes' **Chord part** choice and a
lane of chords from the chord part show. At first it is the part that plays chords longest (the
Parts panel's **Chord part** reads *Auto* with its name); pick another there from the list of the
parts that play chords, or press **Shift+C** to make the part under the parts cursor the chord part, and again
to give the choice back to the song. While something shows its chords, the Parts panel marks it with a small blue
chord beside its name. A view keeps it, and Reset gives it back to the song.

**Chords on the lanes** (the View panel; off at first, or `--roll-chords
off|chart|part|detected|struck`) draws a faint line across a lane where each chord starts, falling
with the notes, with the chord's name above it, always at the far left of the lane and always
the same size, however long the name is. Each name sits on a faint, half-clear plate, so it reads
over the notes falling under it; where a note would show its own letter under a chord's name, the
note keeps its box and loses the letter. A name never covers the notes you are about to play,
though: as its chord reaches the moment to play, the name stops just above their letters and waits
there, while wait mode waits too, until the next chord's name comes down to it. **The song's chart** shows the chords the
file marks, as written, on every lane, and **the chord part** shows the chord part's chords on
every lane. **Detected per part** names the chords each part plays
from its own notes (`Am7`, `F#`, `C/E`, following a transposition), on the lane of the part that
holds the most chords: a part that plays one note at a time, such as the tune or the bass,
gets none. Once a part has played chords through half the song, it is named wherever it plays, so
a bar or two where it thins out to two notes still says what the chord is. A **power chord**, a
root and its fifth alone (`A-E-A`, as a rock guitar plays it), is named with a 5 (`A5`), and a part
that plays them is named as one that plays chords. A detected chord keeps its name through a
rest of up to a bar when the part plays on after it; a longer rest, or one where the part stops,
shows no name, so nothing is named where nothing is played.
A detected chord's line falls at the beat it is named from, or, with **detected per
part, where struck**, where the chord's notes are played, so a chord played a little early or late
lines up with its notes. A chord held for a long time is named again, with no line, at a bar line
about half a lane further up, so its name stays in sight while it lasts. Detected chords agree with
a human chart about three beats in four.

**Last chord in the corner** (the View panel; off at first, or
`--last-chord on`) names, in the top-right corner of each lane, the last chord to reach the
keyboard, in larger letters on a dark plate, until the next one does: what is sounding, without
looking down the lane. After a chord ends with none after it, as in a break, it goes away two
seconds later. It shows the chords the lanes show, so it needs **Chords on the lanes** on; a lane
of chords, as keys or as a guitar's or ukulele's neck, names the chords it plays itself.

**Name the chord you play** (the View panel; off at first, or `--played-chord on`) names the chords you
are holding on the MIDI instrument: the keys below **Left hand below** (middle C at first,
`--chord-split KEY`) name the left-hand chord, and the keys from that key up name the right-hand
chord independently, so a single-note melody in one hand does not change the other hand's chord.
When **Your own keyboard** is shown, the two chord names sit to the left and right of that piano;
otherwise they sit just above the left and right ends of the lanes' keys. Keys that spell no chord
the app knows are left unnamed rather than guessed at, and the lowest key you hold names the bass,
so an inversion reads as one (`C/E`). It needs a MIDI instrument chosen under **MIDI in**.

**Show your keyboard** (the View panel; off at first, or `--input-keyboard on`) draws every key
your instrument has as a band across the foot of the screen, under the lanes' keys and over the
row of drum pads, lighting the keys you hold in their pitch-class color. The lanes' keys fit the
parts you play, so a key you press outside them is not marked there: this band is where every press
of yours lands, in its true octave. It is drawn only while a MIDI instrument is chosen under
**MIDI in**, and it goes when the window is too short to leave the notes room to fall.

Set it to your instrument with **Your keyboard**, under the switch: it steps through the usual
sizes, 25, 37, 49, 61, 76 and 88 keys, each from the note a keyboard of that size starts on, such
as *61 keys, C2 to C7*. `--input-keys C2:C7` sets any range at all at the start, by note name or
by key number (`--input-keys 36:96`), for an instrument that is none of the usual sizes.

**Hit line** (the View panel; off at first, or `--hit-line on`) moves the moment to play from the
top of the keys to a thin dashed green line a little above them: play as a note crosses the line,
when its key lights up. The note goes on falling to the keys after, so a late press still has it in sight, and so do the
chord lines on the lanes; a chord's name waits above the line instead. The boxes of the all-parts grid keep their notes falling all
the way to their keys: a box is small and is not there to play from.

**Staff play line** (the View panel; 25% at first, or `--staff-line 33`) stands a [staff
lane](#a-staff-lane-of-notes)'s play line a quarter, a third or half of the way across the lane.
The line is always shown there, drawn as the hit line is.

**Note values on the staff** (the View panel; on at first, or `--staff-durations off`) writes a
[staff lane](#a-staff-lane-of-notes)'s notes as half, quarter, eighth notes and so on, and its
silences as rests; off, each note's length is a line along the staff as long as it lasts.

**Beat lines on the lanes** (the View panel; off at first, or `--beat-lines on`)
draws a faint gray line across the lanes at every beat, falling with the notes, and an amber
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
| **Shift+W** | Wait mode: the song waits for your notes ([Wait mode](#wait-mode)) | `--wait` |
| **Shift+[** / **Shift+]** | Send the song quieter or louder to the device | `--midi-level PERCENT` |

A device name can be given in part and in any case. The top right says where the song plays,
as long as the song's title and artist keep room to show whole: in a narrow window the names are
cut short, then the input's is left out, then the output's.
In the device list, pick one with the arrows and **Enter**, or click it; **Esc** closes the list.

**One keyboard, both ways.** In the list of outputs, a device the system also offers as an input
carries a second line under its name, "… and light the keys played on it". Pick that line and the
device becomes the output and the input at once, so the song plays on your keyboard and the keys
you press light up, with no second trip to the input list.

**Output.** Timing, mutes, speed, loop and transpose work the same as on the built-in synthesizer.
The count-in and metronome play as a wood block on the drum channel. **O** skips the system's own
software synthesizers and loopback ports; pick those from the list. The device is put in General
MIDI mode when it opens and again for every new song, so a Yamaha or Roland keyboard plays channel 10
as drums and no song inherits the effects, tuning or drum settings of the one before.

**How loud the song plays on the device.** A song file sets each of its parts near the top of its
range, so on a keyboard the song can drown out the keys you press yourself. **Shift+[** sends it
quieter, down to 10%, and **Shift+]** back up to 100%; **Volume sent** under MIDI out in the Settings panel does the
same, and the top right says the level while it is below 100%. It turns the song's parts down, not
the dynamics of their playing, and it changes nothing on the built-in synthesizer. If the song is
too quiet instead, turn the device up: the app only lowers. The level is remembered, so a keyboard
you play every day is balanced once; `--midi-level 60` sets it for one run without changing what is
remembered.

**Input.** The keys you press are marked on the on-screen keyboard with an outline and a bar, over
the color of the note the song plays there. Nothing grades what you play. Those keys fit the parts
you play, so a press outside them is not marked there; **Show your keyboard** in the View panel
draws your whole instrument across the foot of the screen, where every press of yours shows. `--midi-in-channels 1-4`
reads only those channels: on a Yamaha arranger keyboard, channels 1 to 4 are your hands, so its
accompaniment style does not light keys.

**Thru** plays what you play on the input through the output, with the song's instrument on the
channel your keyboard sends. It is useful with a keyboard that has no sound of its own. When the
input and output are the same keyboard, it already sounds its own keys, so thru holds back and says
"Thru (same device)".

**Slow links.** Over Bluetooth MIDI, busy songs can fall behind. **W**, or **Fewer messages** in the Settings
panel, leaves out repeated controller values and pitch bends that change nothing audible, so the
song keeps time.

**On a tablet or phone.** A keyboard plugged in over USB (through a USB-C adapter on a phone) shows
in the lists like any other; on Android, plugging one in also offers to open the app. A **Bluetooth
MIDI** keyboard is connected from **Pair…** under MIDI in, in the Settings panel. On an iPad or an
iPhone that opens the system's Bluetooth MIDI screen. On Android it opens a list of the Bluetooth
MIDI keyboards nearby (the first time, allow **Nearby devices** when asked): tap one to connect it,
tap it again to disconnect. It stays connected while the app runs, and shows under MIDI out and in.
A keyboard paired there within three minutes of **Pair…** is chosen as the MIDI output and the MIDI
input at once; choose another under MIDI out or in at any time.

**Unplugging.** If the output is unplugged, or is a keyboard that sends Active Sensing and is
switched off, the song carries on with the built-in synthesizer and switches back when the device
returns. If the input is unplugged, its keys stop being marked and the notes it was playing through
thru are ended, until it returns.

## Songs and packages

When started without a song, PianoMachine opens on the song list: every song of every `.pmpkg`
package it finds. Each song shows its title, its artist, how long it plays and how many parts it
has, side by side in as many lanes as the window has room for. The two buttons at the right of
the filters switch between that grid and a **table**: a line a song, with a column each for the
title, the artist, the two scores, the length and the parts. PianoMachine remembers which you chose.
On a phone in portrait the table gives each song two lines, the title over the artist, the length
and the parts; in landscape the search field moves up into the title row, so more songs fit.

- **Type** to search titles and artists; case and accents do not matter. On a tablet, tap the
  search field first to bring up the keyboard. The **×** in the field, or **Esc**, clears the
  search; with no search, **Esc** quits on a computer, does nothing on an iPad, an iPhone or a
  computer run with `--tv`, and on Android (a television too) puts the app in the background, as
  **Back** does. **Backspace** takes the last letter
  off; **Ctrl+Backspace** or **Alt+Backspace** (**Cmd+Backspace** on a Mac) takes the whole
  search, and the same keys clear a name being typed: a favorites folder's, a lane's, a view's.
- The filters under the search show **All** the songs, the **Recent** ones (the songs you opened
  last, most recent first), the songs of one package, the songs of the
  [folder](#playing-from-a-folder-of-files) you opened, or, last after a thin line, the songs of
  one **favorites folder** (the chips with a star). **Ctrl+Left** and **Ctrl+Right** step
  through them.
- When the chips would take more than two lines, as on a phone with several packages, the
  packages share one **Packages** chip, and if that is still too many, the favorites folders one
  **Favorites** chip. Tap or click it to pick the package or folder from a list; the chip then
  shows its name, lit. **Ctrl+Left** and **Ctrl+Right** still step through every one.
- Each song shows its **scores**, 0 to 10: **Play**, how well it suits playing along, and
  **Sing**, how well its words serve singing along. They are the same scores
  [Open a file](#opening-a-midi-or-kar-file) shows. A packaged song shows what its curator scored
  it; a loose file from a folder is scored in the background soon after the app starts, so its
  scores appear a moment later. A song with no words shows no Sing score.
- **Chords**, 0 to 10, is how good the song's [chord sheet](#the-chord-sheet) would be: **9** and
  **10** mostly right, **8** to be checked by ear, **7** and under often wrong. A song with a
  chord chart of its own gets **10**. The app works it out for every song, packaged or not, soon
  after it starts.
- The **Language** button after the packages lists the languages the songs are sung in, each
  with how many songs, and shows only the songs in the one you pick, under whichever filter is on;
  **Every language** shows them all again. **Ctrl+Up** and **Ctrl+Down** step through the
  languages. PianoMachine remembers your choice. The button shows once a package says the language
  of at least one song; a song whose package does not say it shows only under Every language.
- Favorites are kept in **folders**, one level deep, and a song can be in as many as you like.
  Click the **star** on a song, or press **Ctrl+D**, to open the list of folders: the folders the
  song is in are marked, and picking one puts the song in it or takes it out. **New folder…** at
  the bottom makes a folder, named as you type, with the song in it. That is all the star does:
  everything done to a folder is in the folder's own menu (below). While the list shows one
  folder, the star opens the list on that folder, so picking it takes the song out, and a song
  taken out stays in view until the list changes.
- A song opened from the list has the same star after its name in the title row, filled while it
  is in any folder. Recent and the favorites are kept on each computer, tablet or phone, beside
  your other settings. Two PianoMachines open at once on a computer share them: a song you star or
  open in one is starred, or first in Recent, in the other (it shows when you go back to the song
  list or click into the window). There is always a first folder, **Favorites** (**Favoritas** in Portuguese),
  named in the language PianoMachine speaks, even after you change it, until you rename it. The
  songs starred before folders came are in it.
- **Each folder has a menu of its own.** While a folder's songs are shown, its chip ends in a
  **⋯**: click or tap the ⋯ to open the folder's menu. A right-click on any folder's chip opens
  its menu too, as does a long press on a tablet or a phone, and the **menu key** or
  **Shift+F10** opens the menu of the folder shown. In it:
  - **Show as a QR code** shows the folder as a code. Point an iPad's, an iPhone's or an
    Android device's **Camera app** at it and tap the link it offers, which opens it in PianoMachine: it asks which folder
    to put the songs in, with the folder of the same name chosen, or a new folder of that name
    first if there is none. Pick another folder to put them there instead, or press **Esc** to
    add none. Only songs the folder lacks
    are added, and nothing is removed. Songs must be in a package on both devices; songs from a
    folder of files are left out, and you are told how many. A code holds about 350 songs.
  - **Scan a QR code into this folder…** (on a computer) opens the camera: hold the other
    device's code up to it, and the songs of the folder it shows go straight into this one. A
    code of a hundred songs reads off a phone's screen; a much larger one may need a larger
    screen. On a Mac the system asks once whether PianoMachine may use the camera.
  - **Export this folder to a file…** writes the folder and its songs into a file you choose,
    and **Import a file into this folder…** puts every song of a favorites file into this
    folder, whichever folders it had them in, adding only those it lacks.
  - **Rename** (**F2**) types a new name, and **Delete** (also the **Delete** key), chosen twice,
    deletes the folder: its songs only leave it, and the last folder stays.
  - Last, for a backup of them all: **Export all folders to a file…** writes every folder and its
    songs into a file you choose, and **Import folders from a file…** adds a file's folders to
    yours: a folder of the same name gets the songs it lacks, any other is added, and nothing you
    have is removed or replaced. The first folder's songs go into your first folder, whichever
    language either was in.

  A song whose package is not on this device is kept, and shows once you add it.
- The **arrows**, **Page Up** / **Page Down** or the mouse wheel move through the list. On a
  tablet, drag it: the songs follow your finger, and let go while it moves they keep scrolling
  for a moment, as every list does. A trackpad scrolls it smoothly too.
  In a list that opens over the screen, such as a folder's menu, dragging moves the chosen line
  along with your finger.
- To go far at once, drag the **scroll bar** at the right of the list, or click it where you
  want to be; it shows only when the songs do not all fit.
- **Enter**, or a click, opens a song. With a song open, **Back to the song** at the top right
  returns to it, as **Tab** does.

### Opening a MIDI or KAR file

**Open a file** at the top right of the song list, or **Ctrl+O**, shows your system's file dialog
for a `.mid`, `.midi` or `.kar` file. Before the song opens, PianoMachine shows two scores for it:

- **Playing along**, from 0 to 10: how well it suits PianoMachine, worked out as the PM Package
  Builder works out a song's [suitability](#the-pm-package-builder), with the parts it opens with
  (the ones the Builder would suggest) and no curator's rating.
- **Singing along**, from 0 to 10: how well its words serve singing along, the Builder's lyrics
  suitability; or **no words** when the file has none.

**Open it** plays the song, on its own, as a dropped file does; **Choose another file** shows the
dialog again, and **Esc** or a click outside puts the scores away. The dialog starts in the folder
of the file you chose last. On an iPad or an iPhone, open a file from the Files app instead; on
Android, open it with the app from Downloads or a file manager.

### Playing from a folder of files

If your songs are loose `.mid`, `.midi` or `.kar` files rather than packages, **Folder** at the top
right of the song list, or **Ctrl+Shift+O**, opens them all at once. It shows a short list:

- **Choose a folder…** shows your system's folder dialog. Everything in the folder you pick, and in
  the folders under it, joins the song list: each song is titled by its file name without the
  extension, and searches, sorts, stars and opens like any other. They also get a chip of their
  own, named after the folder, beside the packages' chips.
- Under it, the **folders you opened before**, most recent first, to open one again. Ten are kept.
- **Close the folder** takes the folder's songs out of the list. The folder stays in the list above,
  to open again whenever you like.

**The folder you opened last opens again the next time you start PianoMachine**, so a collection you
play from is simply there. Opening a folder is quick however many files it holds: only the names
are read at first, and each song's length, parts and scores are worked out in the background, along
with whether it plays.

A song from a folder has no curated parts, so it opens with the parts PianoMachine suggests for it,
exactly as a file you open on its own does.

Songs that cannot be played (a damaged file, or one with no notes) are found in the background after
the app starts. They are shown dimmed and marked unplayable, with the reason when selected.

Packages are read from:

- the `packages` folder in PianoMachine's data folder:
  - Windows: `%APPDATA%\PianoMachine`
  - macOS: `~/Library/Application Support/PianoMachine`
  - Linux: `~/.local/share/pianomachine`
- any folder given with `--packages DIR`;
- the folders listed in the `PM_PACKAGES` variable.

**Install** at the top right of the song list, or **Ctrl+I**, adds packages: choose one or more
`.pmpkg` files in your system's file dialog, which starts in your downloads folder. On an iPad or
an iPhone it shows the system's file browser instead, where you can choose packages from the device itself, iCloud
Drive, or any cloud drive whose app you have installed, such as Google Drive, Dropbox or OneDrive;
on Android, the same from the device's Downloads.

On an iPhone, an iPad or an Android phone or tablet with no songs yet, **Add sample songs** in the
middle of the empty list installs 18 short, well-known tunes to try the app with. **Remove** in
Settings' **About** section takes them away again.

A package you install, double-click, drop on the window or open from the Files app (or, on
Android, open with the app) is copied into the `packages` folder, named after the package. Adding a
newer version of a package you already have replaces the older one. A file that is neither a
package nor a MIDI or KAR file is refused by its name.

### Playing from outside

Another device can send PianoMachine songs and work it: the PM Package Builder's ▶ on the same
computer, and a browser or a program on your home network. **Playing from outside**, under General
in the Settings panel, says who may:

- **Off**: nothing reaches the app. This is where it starts, except on a television.
- **This device**: programs on the same computer or tablet, such as the Package Builder. They need
  no code.
- **Home network**: also phones, tablets and computers on your Wi-Fi or network. A television
  starts here, since songs reach it no other way.

On the home network, **Address and code** shows a card with the address to open, its QR code for a
phone's camera, and a six-digit **code**. Beside the page's QR code stands a second one, for
PianoMachine on a phone or a tablet to control this app as a remote: the words under each say
which is which. Point the phone's camera at the second and open its link in PianoMachine. It
carries the address and the code, so nothing needs typing. The second code is left out when the
device has no address on the home network. The same card opens from **From a phone** in the song
list's title row (and in a phone's folding menu) and from the QR button in the song screen's title
row on any platform whenever **Home network** is on; on a television the remote reaches both, and
the song list's **From a phone** stays shown even while off, turning the setting to the home
network first if it was not. Every device on the network gives the code once; a program on this
device never does. The code is made the first time the app starts and kept, so a device that has it
keeps working. Esc, Enter or a click outside closes the card.

You can choose a **password of your own** instead, on the page's **Settings** tab (below). The card
then says a password of your own is in use, without showing it, and leaves out the remote's QR code.
**New code**, the card's last line (press Down, then Enter, or click it), drops the code or your
password for a new six-digit code: the way back in if you forget your password. Every other browser
and remote asks again after either change.

The app listens on port 7370. For one run, `--api` listens on this device, `--api-network` on the
home network, `--no-api` not at all, and `--api-port N` on another port; none of them changes the
setting.

#### The page in a browser

Open the address in any browser on the network (or `http://127.0.0.1:7370` on the same computer)
for PianoMachine's page. On a computer, **F11** opens it on the same computer in the system's
browser (**Ctrl+F11** on a Mac, where F11 shows the desktop), whenever **Playing from outside** is
on; when it is off, F11 says so. It asks for the code the first time and remembers it in that browser. It
speaks the app's language, but never shows the notes: those stay on the app's screen.

The page is a settings window, like KaraokeMachine's: a sidebar of tabs (a bar across the top on a
phone), **Song**, **Songs**, **View** and **Settings**, each a list of settings with what it is on
the left and its control on the right. A switch changes at one press, and what the app answers
shows for a moment at the foot of the page. The address keeps the tab, so a reload comes back to it.

- **Song**: the song open, with **‹ Songs**, its title and its ☆. In a build with MIDI, the MIDI
  ports under the title, as the app's title row shows them: the dot, green while a port is open,
  and **Out: built-in** or the device's name; a click on it opens the Settings tab at that
  device's list, to choose it there. Then the Stage's map with **All parts**, **Parts band** and
  **Shapes** beside it, and a strip of the song's panels, **Lanes**, **Parts**, **Practice** and
  **Views**, the one chosen under it. With no song open, it says to pick one on the Songs tab.
- **Songs**: sending songs and packages, the song library, and the song list.
- **View** and **Settings**: the app's panels, with or without a song open. **Settings** ends with
  **Password**: whether the page asks for the code PianoMachine shows or a password of your own,
  and a place to type a new one twice (at least 4 letters, digits or signs, with no space). The
  browser that changes it stays in; every other browser and remote asks for the new one.

The page follows the app between the song and its list. **‹ Songs** takes the app back to its song
list too, the song paused and still open, and shows the Songs tab; there, **Back to the song ▶**
returns both to it, and so does a song tapped in the list. When the app goes back and forth from
its own window or a remote, the page follows, unless it shows View or Settings. While the app's
screen shows the list over the song, the Song tab says so, with **Back to the song ▶**.

- **The song list**: search, All songs, Recent, each favorites folder and each package, and the
  language. A tap on a song opens it on the app's screen. Its ☆ lists the favorites folders, each
  with a box to put the song in or take it out, and **New folder**; with a folder shown, **Rename
  the folder** and **Delete the folder** (the last folder stays). **Download the favorites** and
  **Add a favorites file** take them out and in. Packages and MIDI or KAR files picked with **Send songs
  or packages**, or dropped on the page, go to the app as files dropped on its window do.
- **The Stage**, with a song open: a small map of the app's Stage, in its screen's proportions,
  each lane a box where the Stage stands it, with its letter and its name where they fit, never
  its notes. Drag the gap between two boxes to resize them, and the app's boxes follow as you drag:
  a press up to a fingertip's width either side of the gap grabs it, and a short grip marks each
  one. Boxes are not dragged on the map: **Shapes** stands them, and the app's Arrange moves them
  one by one. **Shapes** stands the lanes in one of the shapes Arrange offers. **All parts** and
  **Parts band**, beside the map, only switch the app's screen: the map stays the Stage's either way, and moving a lane
  on it while the app shows All parts switches the app to the Stage, as Arrange does. With no
  lanes yet, the map says to add one with **New lane** in the Lanes tab.
- **Lanes**: laid out as the app's Lanes panel. A line for each lane: the arrow that unfolds it to
  list its parts, its letter (pressed, it finds the lane's notes on the app's screen as a part's
  number does: for two seconds every part on other lanes fades), its light (lit while any of its parts sounds), its name, what it shows (**Notes**, pressed to open the lane's
  settings, **Rename**, a letter to swap with and **Remove lane** under it, and pressed again to
  close them), **+** to put a part on it, and the app's pictures for **I play** (a triangle),
  **Solo** (headphones) and the eye, lit while the lane is shown and pressed to hide it. An
  unfolded lane lists its parts, indented past its letter, each as on the Parts panel. Folding a
  lane folds all of it: its parts, and its settings and tools if they are open. The double chevron
  by the title folds every lane while any is unfolded, or with none unfolds every lane with parts,
  and the page remembers which are open. Under the lanes come **+ New lane**, with a part, chords or the lyrics, and **Not on a
  lane**: each part on no lane, then **Chords** and **Lyrics** while no lane shows them, each with
  **+** to give it a lane.
- **Parts**: laid out as the app's Parts panel. Each part's number, in its color: pressed, it
  [finds the part's notes](#parts) on the screen for two seconds, as in the app; right-clicked or
  held, it opens the color to choose, and **↺** then puts the part's own back. Then its light, lit
  while a note of the part sounds, as the app's, so the part you hear is the one that lights; its name,
  **Solo** and **Mute** in the app's pictures (headphones, a circle struck through), and its
  [lane chip](#lanes): its lane's letter in its color, or **–** on no lane, whose list names the
  lanes by letter (no lane, a lane or a new one). Under the parts, the chord part and **Reset**. **Parts by channel** is in the View tab, as in the app.

  **Remove lane**, **Reset**, and **Delete** for a view or a folder ask twice, as on the app's
  screen: the first press lights the button, which reads **Sure? Remove lane**, **Sure?**, **Sure?
  Delete** or **Sure? Delete the folder**, and a second press within a few seconds acts; otherwise
  it goes back. An empty lane of notes is removed at once.

  A name is typed where it shows: **Rename**, **New folder**, **Rename the folder** and **Save as a
  new view** open a field in its place, the name in it chosen. **Enter** or **OK** keeps it, **Esc**
  or **Cancel** keeps the old one. A view or a folder needs a name; a lane left without one shows
  what it holds, and a new view left without one takes the next number.
- **Practice**, **View** and **Settings** show the app's panels with the same rows, and each
  change works the app at once, and nothing opens on the app's screen: the language and MIDI out
  and in are lists to pick from on the page, and the address card, the color guide, Bluetooth
  pairing and Check now are only on the app. Nothing on the page picks a file or a folder on
  the app's machine: the views folder and **Choose…** for a sound bank are only on the app's own
  screen, and
  **Playing from outside** is shown but changed only there, so a phone can neither cut the page
  off nor open the app to the network.
- **Views**, with a song open: each view with **Put back**, **Rename** and **Delete**, **Save
  changes** to the view put back once changed, **Save as a new view**, and the views taken out and
  put in as a file (**Download the views**, **Add a views file**). **Clear all lanes**, pressed
  twice, takes every part off its lane, as **0** does in the app, for a clean start to a new view.
- **The bottom bar**, while a song is open, on every tab: Restart, Play/Pause, the time and the
  seek bar, the loop and the speed.

Whatever changes on the app, from its keys, its remote or another page, shows on the page at once;
when two change the same thing, the last one wins.

A program can do all the page does, and the same way: send packages and songs, list and search the
songs and open one, go back to the song list and to the song, make and fill favorites folders, take the favorites and the views out and in,
save and put back views, play, pause, restart and seek, read and set the Practice, View and
Settings panels, and arrange the Stage and set up the lanes and the parts. The routes are described for programmers in the source's
`docs/architecture/api.md`.

#### Controlling another PianoMachine

The app on a phone, a tablet or a computer can work another PianoMachine on the home network, a
television's across the room for one: it shows that app's song screen with its title row and its
bottom bar, and an empty space where the notes fall. **Remote**, in the song list's title row
(everywhere but on a television), lists the PianoMachines it finds on the home network, each by
its device's name and address (a television by its model, a computer by its name), while the
other app has *Playing from outside* on **Home network**. Pick one: the first time, type the
**code** its **From a phone** card shows, or the password chosen on its page; after that the app is
connected to at once, even when the network has given it another address. If that app's code or
password changes, the remote forgets the old one and asks again. An app it does not find, on a network that keeps
devices apart, is reached by typing its **address** and **code** instead (the address may be
typed as the card shows it, or just `192.168.1.5`, the port then 7370), or by pointing a phone's
camera at the card's second QR code. Choose **Connect**, and the screen becomes the other app's: Play and Pause, Restart, the seek bar, the loop and the title row's *All parts*,
*Stage* and parts band buttons work that app, and what it does, from its own screen or anyone
else's, shows here as it happens. *All parts* switches the other app's screen alone: the remote
keeps its Stage, so the lanes stay at hand.

While the other app shows its song list, so does the remote, and it works as your own: type to
search, choose a filter (All, Recent, a package, a favorites folder, the songs' language), switch
between the grid and the table, and tap a song to open it on the other app, whose screen then shows
it here too. A song's star puts it in one of that app's favorites folders or takes it out, or makes
a new folder for it; a folder's chip, held or its **⋯**, renames or deletes the folder. The songs and
the folders are the other app's: what you change shows on its screen and on every page and remote
following it, and what changes there shows here. Nothing that reads or writes files is offered:
opening a file, a folder of songs, installing packages, a folder's QR code and importing or
exporting favorites are done on that app, or on its page. **Back to the song** returns it to the
song open, and **Leave** in the title row stops controlling it.

While it controls another app, the remote speaks that app's language, all of it, and changes
with it; leaving brings your own language back, unchanged.

**Practice**, **View** and **Settings** are the other app's panels, as it has
them: at the side on a computer or a tablet, and on a phone a sheet at a time from the menu, as on
the app. Each switch, choice and button sets that app at once. A section folded, or the panel
scrolled (the wheel, or a finger dragged from a place no control takes), stays as you leave it
here, and the other app's own panels are not changed. A **right-click** on a panel's tab (Lanes,
Parts, Practice, View, Settings) opens or closes it here and on the other app's screen too, to
show it there. A choice the app picks from a list (its
**Language**, **MIDI out** and **MIDI in**, and the title row's MIDI tags) opens the list here,
never on the other app's screen. What only the other app's own screen does (choosing a bank file
or the views folder, who may reach it, Bluetooth, its address card) is left out, or shown with
nothing to press. **V** opens the song's **Views**, as on the app: a view picked is put back, its changes
saved, or a new one saved; **F2** renames the view selected and **Delete** (or a right-click),
pressed twice, deletes it.

While it controls another app, this one plays nothing. An app switched off or out of reach is said
on the screen, and the remote keeps trying until it answers. Esc, or a phone's Back, closes what
is open and then leaves, back to your own song list. The app controlled last is filled in the next
time. On the same computer the address is `127.0.0.1:7370` and needs no code.

An app on the home network says it is there, with its device's name, its version and an id, but
never its code, which only its own screen shows. On an iPhone or an iPad, the first look asks
whether PianoMachine may find devices on your local network: allow it, or the list stays empty.

The Stage shows the other app's lanes where it has them, each box with its letter, its name, its
parts' pictures and a light lit while they sound, and under them what the lane is set to (I play,
Solo, *Shows*, *Drawn as*, *Simplify* and the rest, as its **⋯** lists them): the notes are on the
other screen. Drag the gap between two boxes to resize them; the pointer shows the arrow over it. **Lanes** and **Parts** open the
same panels as on that app and set up its lanes and parts: I play, Solo, Hide, each lane's
settings, names, new lanes, which lane a part plays on, Mute, Solo, colors and the chord part. A
part picked in either panel, or a lane's parts unfolded or folded, is picked or unfolded on the
other app's panels too.
Remove lane and **Reset** ask for a second press, as on the app. Where that app lets its boxes be
arranged, **Arrange** in the Lanes panel moves them here: drag a box onto another's edge or middle,
or pick a shape. A right-click on a part's number opens its color
picker. A phone's screen, small, has the Lanes panel as a sheet, with **Shape** for the shapes.

For one run, `--remote ADDRESS` (with `--remote-code CODE` for one on the network) starts the app
controlling that one, without remembering it.

### A song library for the house

A **song library** is one computer in the house that keeps packages for every PianoMachine on the
home network: put a package there once, and every phone, tablet, television and computer that uses
the library lists its songs. The library is a program of its own, **PM Library** (`pm-library`),
with no sound; it runs on a computer that stays on. The Windows setup program and the macOS package
install it (the **PM Library** component), and the portable copies and the Linux tarball hold it
beside the other programs. On Debian, Ubuntu and Raspberry Pi OS it is a package of its own,
`pianomachine-library`, which needs no screen and none of the app:
`sudo apt install ./pianomachine-library_<version>-1_amd64.deb` (`arm64` on a Raspberry Pi).

**On Windows and macOS it lives in the icon bar**: the notification area on Windows, the menu bar on
macOS. Started from the Start menu or Applications, it puts its icon there and opens its page in a
window of its own. **Closing the window leaves the library running**, since the devices in other
rooms depend on it; click the icon (or choose **Show window** from its menu) to bring the window
back. The icon's menu shows the address the home network reaches it at, and has **Open in browser**
and **Quit**, which stops the library. On Linux it has no icon and no window: it runs in the
background, and its page is opened in a browser.

**The library's page.** Started, `pm-library` prints its address and a six-digit **code** (and
writes them to its log). Open the address in a browser: on the same computer the page needs no code,
and from another device it asks for it once, as PianoMachine's page does. It is drawn in the same
window as PianoMachine's page, its two tabs in the sidebar. **Songs** lists the
library's packages: **Send packages** (or drop `.pmpkg` files on the page) adds them, a newer
version of a package replacing the older, and **Take away**, pressed twice, removes one from every device.
**Library** shows its name, which you can change, its address and code, and how many packages and
songs it holds. The PM Package Builder can send its packages there too
([Sending packages to a song library](#the-pm-package-builder)). It listens on port 7372; `--port N` picks another, and `--data-dir DIR` keeps its
packages and settings somewhere other than the usual place.

**A password of your own.** Under **Who may change it**, on the Library tab, you can choose a
password (4 to 64 letters, digits or signs, with no space or accent) to be asked for instead of the
six-digit code. The library then stops printing the code, and never shows the password. This browser
stays in; every other browser, and the Package Builder, is asked for the new password. If you forget
it, open the page on the library's own computer, which asks for none, and choose another; or run
`pm-library --reset-password` there, which prints a new six-digit code, and start the library again.

**Starting when you sign in.** A library that has to be started by hand is off on the evening it is
needed, so it can start by itself when you sign in to its computer, to its icon and with no window.
The Windows setup offers it as **Start the song library when I sign in**, unticked; on macOS the
library asks once, at its first start. After that, **Start when I sign in** on the Library tab of its
page switches it on and off, and so does `pm-library --autostart on` or `off`, typed. It is the
operating system's own setting, so turning the library off in Task Manager's Startup tab or in
macOS's Login Items shows on the page too; macOS asks you to allow it there the first time.
Uninstalling takes it away.

**On Linux the library starts with the computer instead**, as a service, and the page says so. The
`pianomachine-library` package installs the service **switched off**, since installing a package
should not by itself open a port on the network:

    sudo systemctl enable --now pm-library     # start it now, and at every boot
    sudo systemctl disable --now pm-library    # stop it, and stop starting it

It runs as its own system user, `pm-library`, and keeps its packages, settings and log in
`/var/lib/pm-library`; `journalctl -u pm-library` shows the code it printed. To replace a forgotten
password:

    sudo -u pm-library pm-library --data-dir /var/lib/pm-library --reset-password
    sudo systemctl restart pm-library

Removing the package,
even with `purge`, keeps that folder and the user, since the folder holds the home's packages:
`sudo rm -r /var/lib/pm-library && sudo userdel pm-library` removes them too. From the tarball or a
portable copy, `./pm-library` serves until it is stopped, from `~/.local/share/pianomachine-library`
unless given `--data-dir`.

**A read password**, set on the Library tab, keeps devices that do not know it from copying the
library's packages; a device asks for it once, when it is chosen, and keeps a token rather than the
password. Only the library's page sets or changes it, and **Open reading again** takes it away. A
device chosen before the password changed stops copying until it is chosen again with the new one.

**Using a library.** On a device, open PianoMachine's [page](#the-page-in-a-browser) and, on the
song list, open **Song library**. **Find libraries** lists those on the home network; pick one, or
type its address (`192.168.1.20`, the port then 7372) and choose **Use this library**. A library
with a read password asks for it then.

**Or on the device's own screen**: in **Settings**, under General, **Change** beside **Song
library** lists the libraries found on the home network while it is open. Pick one (a click, a
tap, or the arrows and Enter) and it is asked, then used. A library with a read password is marked
*read password* and is not chosen there: choose it on the page, where the password is typed. The
list's first line, **Stop using** the library in use, leaves it. A television's remote does not
reach Settings, so a television chooses its library on the page.

From then on the device copies the library's packages, whole, into its own data folder, and its
song list shows them beside its own: a package the device has itself, by the same id, is shown
once, the device's own. The copy is brought up to date when the device starts and every five
minutes after, so a package sent to the library shows on every device a few minutes later; songs
already copied keep playing while the library's computer is off. The packages filter on the page
marks a library's packages with *library*, and **Settings** on the device's own screen shows,
under General, which library it uses.

A device uses one library at a time; choosing another replaces it. **Stop using it** on the page,
or the list's first line on the screen, deletes the copy, and the library's songs leave the list
(favorites keep them, and show them again if they come back). A library whose address changes is
found again on the home network by its id.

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
| **Settings** | Language, where songs play, the song library packages are sent to, and importing from KaraokeMachine. |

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

**A song's page.** Clicking a song opens its page, in tabs: **Details** (its title, artist, notes
and facts, and its suitability), **Parts** (its parts, fixes and transpose), **Files** (where it is
on disk, and its other versions), **Filing** (its favorites and packages) and **Lyrics** (its lyrics
suitability, the sung line, its chords and its words).

**Suitability.** Each song is rated from 0 to 10 for how well it suits PianoMachine. Beside it is a
separate **lyrics suitability**: how well its words serve singing along, rated as KaraokeMachine
rates them. It never counts toward the main score. A backing track, whose words no part plays, is
flagged and can be filtered. A song's page also says which channel plays the sung melody and marks
the part that plays it.

**Chords.** The scan also measures how a song's chords would show on PianoMachine's lanes:
how much of the song its chords are named over, and, when the file carries a chord chart, how often
the detected chords agree with it. Filter the Songs list by **Chords** (shown over 90% of the
song, the file has a chart, detection agrees with the chart, shown under half of it) or sort by
**Chords shown** to
find songs to play chords along with. The scan also says how far to trust the chords of a song's
[chord sheet](#the-chord-sheet), as a confidence up to 100%: filter by **chord sheet: mostly
right** (85% or more) to find songs for a rehearsal, or **chord sheet: often wrong** (under 75%).
It is only shown, and changes no score.

**Editing a song's parts.** The parts are what a package plays of the song, and what a player picks
from. A song's page shows its parts, fixes and transpose as they stand, and any fix the Builder suggests
for it; **Edit the parts** there, or
♫ in the song list, opens its parts page, where you can:

- rename a part, or give it another instrument;
- under **Change…**, split it by key (typed as C4 or 60), by time (from where the song is playing)
  or by track; merge it into another; change which channel, track, keys and seconds it takes; or
  delete it;
- add a part for a channel;
- go back to the suggested parts with **Suggest again**, or with **Back to the suggestion**, which
  also restores the automatic fixes;
- edit the song's **fixes** (such as silencing a channel or playing it as another instrument) and
  its **transpose**. The page also suggests fixes the file seems to need, each added with a click:
  such as recentering a pitch bend a part leaves off center, which would play every later note on
  that channel out of tune;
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
or ▶ PianoMachine). **PianoMachine does not listen until you turn it on**: in its Settings panel,
set **Playing from outside** (under General) to **This device** or **Home network**, which it
remembers ([Playing from outside](#playing-from-outside)). It listens on port 7370; `--api-port N`
moves it (type that port in Settings' "PianoMachine's port"), `--api` turns it on for one run and
`--no-api` off.

**Sending packages to a song library.** A package's page can send it to a
[song library](#a-song-library-for-the-house), which then has it for every PianoMachine that uses
the library. Choose the library once, on Settings under **Song library**: type its **code** (the six
digits `pm-library` prints when it starts and shows on its page on its own computer) or the password
you chose there (a library on the same computer needs neither), then pick it from the libraries found on the home network, or type
its address (`192.168.1.20`, the port then 7372) and choose **Use this library**. The Builder asks
the address first: an app or anything else that is not a song library is refused, and so is a
wrong code or password, which it asks for again. The choice is kept with the folder. Then, on a package's
**Build** tab, **Send to …** beside **Build** builds the package into the file shown and sends it;
the line under it says what the library did (added, or replaced an older version). A library whose
address changes is found again on the home network. Packages go to a library only: ▶ plays on this
computer, here or in PianoMachine, and never on a library. **Stop sending to it** forgets the
library.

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
| **Shift+Esc** | Back to the song list (Esc alone does, on a tablet or a phone, with no panel open) |
| **Esc** | End Arrange, or close the panel at the right |
| **Ctrl+L** | Choose the language (on the song list too) |
| **Ctrl+Shift+L** | Instrument names translated or in their original English |
| **Ctrl+,** | Settings |
| **F10** | Open the packages folder (on the song list too) |
| **F11** | Open [the page](#the-page-in-a-browser) in a browser, when Playing from outside is on (on the song list too; **Ctrl+F11** on a Mac) |
| **1**–**9** | Put a part on a lane or take it off (with **Shift**: mute; **Ctrl**: solo; **Alt**: next lane; **Alt+Shift**: alone on a new lane) |
| **0** | Take every part off its lane (with **Shift**: unmute all; **Ctrl**: unsolo all) |
| **Alt+N** | Name the lane of the part picked |
| **Page Up** / **Page Down**, **Enter** | Move the parts cursor (on the Lanes panel when it is open, else on the Parts panel), put the part under it on a lane or take it off |
| **R** | Reset the parts and lanes (press twice to confirm) |
| **F** | On All parts, show each family of parts alone in turn, then every part again |
| **C** | Curated parts or parts by channel (packaged songs) |
| **Shift+C** | Make the part under the cursor the chord part, or give it back to the song |
| **V** | The song's views: save, rename, delete, export to or import from a folder; **1**–**9** in the list apply one |
| **F1** | The parts band over the Stage, shown or hidden |
| **F2** | All parts on or off |
| **F3**–**F7** | Open or close the Lanes, Parts, Practice, View, Settings panel |
| **Tab** | Open or close the Lanes panel |
| **Ctrl+Tab** | Hide or restore open panels and All parts, leaving only your lanes |
| **G** | The parts' timelines under their names, or none |
| **D** | Always show the drum pads |
| **Shift+D** | The drums in the all-parts grid as a box with their hits falling, or as a row of pads |
| **-** / **=** | Slower, faster |
| **A** / **B** / **Backspace** | Loop start, loop end, clear the loop |
| **Alt+A** / **Alt+B** | Loop start, loop end, at the exact moment |
| **Up** / **Down** | Transpose |
| **M** / **Shift+M** | Metronome, count-in |
| **[** / **]** | Click quieter, louder |
| **L** | Lyrics on or off (a lane of lyrics shown on the Stage shows them either way) |
| **K** / **Shift+K** | Note names, repeated names |
| **Shift+A** | All parts as a grid |
| **Z** | Auto-fit the keyboard |
| **Shift+F1** / **Shift+F2** / **Shift+F4** | Color by pitch, by part, by octave |
| **Shift+F3** | Softer note colors |
| **Shift+H** | The color guide |
| **O** / **I** | Next MIDI output, input |
| **Shift+O** / **Shift+I** | List of MIDI outputs, inputs |
| **T** | MIDI thru |
| **W** | Thin the MIDI stream |
| **Shift+W** | Wait mode on or off (with a MIDI input) |
| **Shift+[** / **Shift+]** | The song quieter, louder on the MIDI device |
| **Ctrl+Backspace** / **Alt+Backspace** | While typing a search or a name, clear it all |
