# Using PianoMachine

Everything PianoMachine does, section by section. For what it is and how to install it, see the
[README](../README.md).

## Contents

- [Getting started](#getting-started)
- [The screen](#the-screen)
- [Parts](#parts)
- [Drums](#drums)
- [Practicing](#practicing)
- [Lyrics](#lyrics)
- [Playing over MIDI](#playing-over-midi)
- [Songs and packages](#songs-and-packages)
- [Making packages](#making-packages)
- [PianoMachine Pocket](#pianomachine-pocket)
- [Keyboard reference](#keyboard-reference)

## Getting started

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
| **Esc** | Close the panel open at the right; it never leaves the song |

**H** (or **?**) opens a sheet of
every key over the song, grouped by what they are for; **H** or **Esc** closes it. When the window
is too small for all of it, the sheet has pages: **Left** and **Right**, or a click on the sheet, turn them. `pianomachine --help`
lists every command-line option.

On a computer the window's title bar says **PianoMachine** and the version you are running, such as
**PianoMachine 0.11.0**, which is what to quote when you report a problem.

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
once. This is the same on a computer, an iPad and an Android tablet. `--no-download` turns the download off. If
the download fails, start it again with **Download** in the Settings panel.

To use another General MIDI bank, pick its `.sf2` file with **Choose…** in the Settings panel;
**Default** goes back to Colombo. For one run, give it with `--soundfont bank.sf2` or the
`PM_SOUNDFONT` variable instead.

The screen stays on while a song plays, and may sleep while it is paused. On a tablet, **Keep the
screen on** in the Settings panel chooses instead: **Never**, **While a song plays** or **Always**.
On a tablet the song also pauses when you leave the app.

If the audio device changes (headphones plugged in or out), the sound moves to the new one. If no
device opens, the song waits where it was; press **Space** to try again.

A falling note reaches the keys when you hear it: the screen allows for the time the sound takes to
leave the speakers, as the audio device reports it. Some delays no device reports, such as a slow
display's or some Bluetooth headphones'. If the notes still seem to land before or after the sound,
move **Note timing** in the Settings panel, 10 ms a step: later if the notes arrive first, earlier
if the sound does. It is remembered; `--note-timing MS` sets it for one run.

## The screen

The song fills the window between two bars. The **title row** at the top has **‹ Songs** (back to
the song list), the song's title and artist, the MIDI instruments in use, and five tabs: **Parts**,
**Lanes**, **Practice**, **View** and **Settings**. Each tab opens a panel at the right and closes it again;
one is open at a time. In a narrow window, the tabs show as pictures alone when their names don't fit, as on
a touch screen, and narrower still **‹ Songs** shows only its arrow. Where the MIDI instruments do not all fit, the output stays, its name cut short, and the others give way. The panels sit beside the notes, which narrow to make room; **Pin** in
the Parts or Lanes panel's header (a pin picture, lit while pinned) moves every panel over them and back. Over the notes, a panel ends
under its last row, so the notes still fall below it. A panel taller than the window scrolls. The **bottom bar** has
**Restart** (back to the start, or to the loop's start), **Play**/**Pause**, the time, a seek bar
you click or drag along, **Loop**, and the speed, which opens Practice. On a tablet, the battery
shows at the right end of the bottom bar, and at the bottom right of the song list: its level in
percent, green with a bolt while plugged in, and red at 20% or less, since the tablet's own status
bar is hidden. On Android its navigation bar is hidden too: swipe in from the top or bottom edge to
see both for a moment, and from the left or right edge for **Back**. Messages, such as a sound
problem, show at the top of the notes, with a button when there is something to do about it.

Each key and each falling note is labeled with its note name (C, D, E…). Where the name is too wide,
it is stacked (C over #). Every C on the keyboard also shows its octave number in small digits, so
middle C reads C4. The number is written in that octave's color, as notes are colored by octave, a
darker or lighter shade of it as needed to stand out on whatever color the key lights up in.

A note keeps its color while it sounds, edged in white. A part that is muted, or left out
of a solo, lights no keys.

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
- **Timeline under the seek bar** in the View panel draws a combined activity chart of all parts on the
  lanes directly under the seek slider in the bottom bar, aligned with the playhead and loop
  markers, so you can see where your parts play even with the Parts panel closed. Clicking or
  dragging on the chart seeks the song. Off at first; start with `--seek-timeline on` to have it
  on.

### One part at a time

The screen shows the parts you play. A song opens with none played and **All parts** on (below),
so you see the whole song first, as a grid of its instruments across the whole window. No panel is
open, whatever panel was open over the last song; **Tab** opens the Parts panel. **Reset** puts the
parts back as the song opened.
Clicking a part's row in the Parts panel, one of its falling notes, or its picture in a lane's
label (or a box's of the grid, below), selects it. Clicking anywhere else inside a lane, or
inside a box of the grid, selects the parts falling there one after another, a part a click.
A part selected on the screen opens the Parts panel on its row; while the Lanes panel is open it
is selected there instead, its lane unfolded to show it, and Parts shows it selected when you
switch to it. In All parts, a part you play or show has a small square in its picture's corner,
in the color of its lane, so you can see which parts are on the Stage and where.
**Right-click** a part's picture in a lane's label
to solo it, or unsolo it, as its Solo button does. To keep another
part in view, play it on [another lane](#more-lanes), beside the one you learn. Every song
lists its parts by kind of instrument: the keyboards first, then the tuned percussion, the
guitars, the basses, the strings, the voices, the brass, the reeds and pipes, the synths and the
rest, and the drums always last, wherever they start; a package's parts too, whatever order it
was saved in, by channel or not. Parts of one kind sit together, so the same picture never comes
back further down the list. Within a kind, parts keep the order they first play in (a package's,
the order its curator gave them). So every song's list reads the same way.

You can take every part off the screen: the lanes then stand empty, with their keyboards and no
notes. To watch the whole song instead, switch to **All parts** (below), which then has the
screen to itself.

A small picture before each part's name says what kind of instrument it is: keys, mallets,
guitar, bass, strings, voice, brass, winds, synth, drums or effects. The whole panel shows it with
a mouse, and a long name is shortened to leave it room. The slim panel leaves it out, and so does
a touch screen, where the room goes to the name instead.

A small pink note after a part's name marks the part that plays the tune of the words, when the
song has lyrics and the tune can be told apart from the rest (the same detection as
KaraokeMachine's). Songs where it cannot tell show no note.

The screen has two views, switched in the title row with **All parts | Stage**, left of **Parts**
past a thin rule, or with **F1** and **F2**. **All parts** shows every part of the song falling at
once; the **Stage** shows your own lanes, the parts you play and show. The side showing is lit
in yellow, and while All parts shows the whole screen is edged in yellow on a warm brown
background, where the Stage is a cool dark blue-gray, so you can tell them apart at a glance.
Where the window is narrow the switch drops its pictures (four squares for All parts, a box over a
row of keys for the Stage), then its words, and in the narrowest window it is the four squares
alone, lit while All parts shows.

Clicking the side that is already showing puts away the side panel open at the right, so the
notes take the whole screen; clicking it again brings the same panel back.

While All parts shows, your own lanes are hidden, with your roles kept for when you switch back.
A song opens on **All parts**, and giving parts **I play** or **Shown** never closes it: pick as many
as you like, then switch to the **Stage** (F2) when you are ready. All parts always colors its
notes by part, so you can tell the parts apart; the **Colors** you choose color only your own
lanes, and All parts leaves that choice as it is.

All parts can be shown as a **grid** instead: turn on **All parts as a grid** in the
View panel, or press **Shift+A**. Each kind of melodic instrument gets a box of its own (all the
pianos in one, all the basses in another, the guitars, the strings, the voices and so on), each
named at its top left with its parts' pictures, and each with its own keyboard fitted to what it
plays, so the bass and the strings are not squeezed onto one wide keyboard. A box's keyboard is
shorter than the one under a lane of your own, and its falling notes narrower, so that most of
the box is the notes coming down; where a key or a note is too small for its letter, it is drawn
without one. In a grid of many small boxes the keyboards shrink further, down to a thin strip, so
that the notes keep the room. A box is only as wide as its own keys, and the grid only as wide as
its boxes, centered on the stage, arranged to fill the width without packing boxes so tightly that
they lose the notes coming over their keys. The drums are a box of their own, last in the grid:
the hits fall down thirteen tracks, one per drum sound, as on [a lane of drums](#drums), onto a row
of pads at the foot of the box, so a drummer can read the groove coming as a pianist reads the
keys. A pad shows its drum's name, or the drum's picture where the name would not fit. While the
drums have their box, there is no other row of drum pads under the grid, even with **Drum pads
always** on. With
**Drums in the grid** off (the View panel, **Shift+D**, or `--grid-drums off`), the drums take no
box and no tracks: they are a row of **drum pads** across the foot of the grid, a band one line of
text tall, each pad lighting up while its drum is being hit, so you can see what the kit is doing
without giving it a box. Nothing falls into them. Where the grid is wide enough, that row has a pad
for each of the thirteen drum sounds; narrower, it has the six tracks. Either way, clicking a pad
mutes that drum and right-clicking solos it, as anywhere else. The row is there whatever **Drum
pads always** says, since it takes so little room; with that switch on the row is drawn once
across the whole width instead. A song with a single kind of melodic instrument stays one lane,
which shows the same, unless it has drums and they have their box: then the grid is that kind's
box and the drums'. While the Parts panel is open, the box
holding the selected part is framed in blue, as a lane is, and every box is framed in gray, keys
and all, so the boxes read apart. With **Grid at full speed**
(the View panel; on at first, or `--grid-speed off`), notes in a box, or in a
[row of lanes](#more-lanes), fall as fast as on the whole screen, each showing a little less of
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
speed, the transpose, the loop and the parts belong to the song, and start afresh with each one;
to keep a setup of the parts, save it as a [view](#views).
They are kept in `settings.json`, in `%APPDATA%\PianoMachine` on Windows,
`~/Library/Application Support/PianoMachine` on macOS and `~/.config/pianomachine` on Linux;
delete it to go back to the defaults. A switch given on the command line is for that run only.
Recent and your favorites folders are in `song-lists.json` in the same folder, shared with
PianoMachine Pocket; delete it to start them afresh.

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
package. A loose MIDI or KAR file gets the parts the PM Package Builder would suggest for it: one per
instrument, a channel split where its instrument changes, listed by kind of instrument with the
drums last.

The **Parts** panel opens at the right of the falling notes, beside them. **Tab**, or the
**Parts** button, opens and closes it. A song opens with it open. The double arrow beside its
close button makes it **slim**, and back: a narrower panel with each part's
name after a chevron (**>**, which opens the part's controls under it, as a lane's does on the Lanes panel), the header's buttons, with one more that opens or closes every part's controls at once (as the
Lanes panel's header does for every lane), and Reset and Rotate as pictures. On a tablet or a
phone the slim panel is what a song opens with, since the whole one takes a third of the screen.
A part's row ends in a button drawn as its **role**, with its **lane** chip at its left; a part
soloed is marked with a small pair of headphones beside its light. Click that button to open a
line under the part with the four roles and Solo, and again to close it; open as many as you like.
**Hold** that button, or **right-click** it with a mouse, to turn the part's **Solo** on or off
without opening the line: the headphones beside the light say it is on.
A click anywhere else on the row picks the part, as in the whole panel. The first picture under the parts, a pair of chevrons, opens every part at once,
and closes them all once all are open. The app remembers slim or whole, and the pin, for the next time it starts.
Each part has a row with its
number in the part's color, a light, its name, and its **role**:

| Role | Picture | What it does |
|---|---|---|
| **Play** | ▶ play | Its notes fall on the screen and it is silent, so you carry it yourself. |
| **View** | an eye | Its notes fall and it sounds: play along with a guide. |
| **Hear** | a loudspeaker | It sounds, but its notes do not fall. |
| **Off** | a circle struck through | It neither falls nor sounds. |

Click a role to give it to the part. Clicking **Play** or **View** on a part that has not been
placed on a lane yet opens the 4 × 4 lane picker so you choose which cell it lands in; once placed,
toggling it to **Hear** or **Off** remembers its cell so clicking **Play** or **View** puts it
straight back there in one click (and switching between **Play** and **View** stays one click).
Every part can be taken off the screen, the last one with
Play or View included: the screen then shows no notes. **Right-click** Play to make that part the
only one falling on its lane: it takes Play, and every other part on the same lane stops
falling (a part with View goes to Hear, one with Play to Off), while the other lanes stay as they
are. **Right-click** View (or the part's lane chip) to put that part alone on the lowest empty
lane and play it. The role chosen lights up in its own color: Play in yellow,
View in blue and Off in red; Hear in gray. The
headphones after the roles are **Solo**: they make only the soloed parts heard. **Right-click**
(or **long-press** on a touch screen) a part's Solo button to solo or unsolo every part of the same
kind of instrument at once. A square chip
before them shows the number (1–16) of the [lane](#more-lanes) the part falls on, in the lane's color;
click it (or click the active **Play**/**View** button again) to open the 4 × 4 lane picker and choose another cell. A part you neither play nor view has a
blank chip, the gray of the roles bar: choosing a cell from it also turns the part's **View** on.
Songs with lyrics also show a **Lyrics** row, and songs with a chord chart show a **Chords** row
with **View / Off** and a 4 × 4 lane chip so you can place a standalone chord chart lane directly.

Click a part's **number** to find its notes on the screen: for two seconds every other part's
notes fade back into the background, on every lane, while this part's are left exactly as they
are. Right-click a part's **number** (or **long-press** it on a touch screen) to open a color
picker and choose another color for that part, or **Default** to put back its automatic color;
custom colors are saved in [views](#views) and cleared by **Reset**.

The panel fits the window. With many parts it changes to a denser layout: a single row per part
with the roles as pictures only. When even that does not fit, the list scrolls with the mouse wheel
or by dragging it; the four roles are on every row whatever the layout.

**G**, or the bars button beside **Pin**, shows each part's **timeline** under its name, in the
color its notes fall in, as its number is (dimmer for a part off): a bar over every stretch of the song where the part plays, as
high as how busy it is there, with a line where the song is now. The roles and the other buttons stay where they are, and every part's
timeline lines up with the others. They are on at first; press it again to hide them.
PianoMachine remembers which you chose.

Under
the parts are **Reset** and **Rotate**, and at the foot **By channel**, which switches to the parts
by channel (see below). **All parts**, which shows every part, is in the title row, left of
**Parts**, so it is in reach with the panel closed too.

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
| **Alt+0** | Put every part back on the first lane |
| **Alt+N** | [Name the lane](#more-lanes) of the part picked: type, then **Enter** |
| **Alt+]** / **Alt+[** | [Rotate the lanes](#more-lanes) right / left |
| **R**, or **Reset** in the Parts panel | Put everything back as the song opened: nothing played, muted or soloed, one lane, every drum sounding. Press or click it twice: the first asks "Sure?" |
| **Tab** (or **F3**) | Open or close the Parts panel |
| **Ctrl+Tab**, or **long-press Parts** on a touch screen | Hide any open panel and All parts so only the Stage remains, or restore what the previous one closed (opens the Parts panel if none) |

### Curated parts or parts by channel

A song, from a package or a loose file, can have its parts by channel: press **C**, or switch **By
channel** in the Parts panel, and again to switch back. By channel, the song has one part per MIDI
channel, named after its instrument, and carries on from where it was, so you can pick out a line
the curator, or the suggestion, merged into another part. The song's fixes and transpose still
apply. Switch back to get the curated parts again.

### More than nine parts

Every part, including those past 9, can be reached with the panel's cursor:

| Key | Does |
|---|---|
| **Page Up** / **Page Down** | Move the cursor, opening the Parts panel |
| **Enter** | Play the part under the cursor |
| **Shift+Enter** | Mute it |
| **Ctrl+Enter** | Solo it |
| **Alt+Enter** | Move it to the next lane |
| **Alt+Shift+Enter** | Put it alone on a new lane |

The part under the cursor is lit and outlined. The panel scrolls to keep the cursor in view.

### Activity lights and colors

A light beside each part's name glows while that part has a note sounding, so you can see which
parts are playing, in the full Parts panel and the slim one. In the Lanes panel each lane has a
light too, after its number, lit while any part on it sounds. The lights are always on. When notes
are colored by part, each name is drawn in its part's color.

A part's color is its kind of instrument's, so a bass is the same red and a piano the same blue in
every song: bass red, guitar green, keys blue, strings gold, synth cyan, winds violet, voice pink
and brass orange. The three kinds a player reads off the screen least take quieter colors instead:
mallets mauve, effects brown, and the drums khaki, since a drum part's hits take each drum's own
color and only its name and its chip ever carry this one. Where a song has more than
one part of a kind, the second and later ones take that color a step paler or deeper, so three
pianos are plainly three pianos and still tell apart. You can override any part's color by
right-clicking (or long-pressing) its number in the Parts panel; custom colors are saved with a
song's [views](#views).

### More lanes

A part with many notes can crowd the others. You can have several lanes side by side, each
with its own keyboard, and put each part on the one you want.

- **Lanes** in the title row opens the Lanes panel, with the **Views** button (a bookmark) among
  its header's buttons and a **Layout** bar directly beneath for row heights and **Equal boxes**.
  The Layout bar's button is a small map of the 4 × 4 grid, as far as the lanes in use reach: each
  lane in use in its color, every other cell dark (lane 6 alone shows the first 2 × 2). It lists only active lanes (cells with at least one played part, standalone Lyrics, or a Chords
  chart), each with buttons to **Show/Hide** (hiding the lane on the stage without deleting it or
  its parts, saved in views), **Mute**, and **Solo** all parts on that lane. Click a lane row to
  unfold or fold it: unfolded, it shows a line of the lane's settings (a lane of chords' **Bass**,
  what it shows, and a pencil to rename the lane), each click stepping one, then the parts on it
  with full part controls (roles, 4 × 4 lane chip and Solo); the header button unfolds or folds
  every active lane at once. The double arrow beside the close button switches the Lanes panel
  between **slim** and whole, remembered across runs: in slim mode unfolded part rows show a single
  role button that opens the four roles and Solo on a line under the name (right-click or hold that
  button to toggle Solo directly).
- **A lane can show chords instead of notes.** The button left of the pencil in the unfolded lane says what it
  shows, and each click steps it (a lane of chords says so after its name): **Notes** (its parts' notes), **Chart** (the song's own chord
  chart, offered only when the song has one), **Chords** (the chords found in the notes of the
  parts on the lane, all of them together, so a bass line under a tune is enough; a lane that finds
  none says *No chords*) and **Chord part** (the chords of the song's chord part, below, whatever
  parts are on the lane). On a lane of chords each chord falls as a little keyboard diagram of just
  the keys around it, its keys lit in blue and its name over it, lined up with the keys below; it
  falls on into the keys as a note does, and as it reaches them those keys light in blue until the
  next chord. A thin bar rises from each lit key of a diagram, as long as the chord lasts, like a
  held note. **Chord keys in note colors** in the View panel (`--chord-note-colors on`) lights
  them in the notes' colors instead of blue. With note names on, each lit key of a diagram carries its letter. The
  chords sit in the octave under middle C, each in the inversion nearest the one before, so the
  hand moves as little as it can. A chord over another bass (`E/B`, E with B in the bass) has
  that bass as one more key under the chord. To light only the chord's own keys, turn off **Slash
  chord bass** in the View panel (`--chord-bass off`); a lane of chords' **Bass** button in the
  Lanes panel (auto, on, off; `--lane-bass 2:off`) sets it for that lane alone, say for a right
  hand that leaves the bass to the left. The name keeps the bass either way. Chords follow the song's transposition. Put the melody on one lane and its chords on
  another to practice both hands, or play the chords into a keyboard's accompaniment style. The
  type is saved in the song's views; `--lane-type 2:chart` sets lane 2 at the start
  (`notes`, `chart`, `parts` or `chord-part`).

  A lane of chords can be drawn for a **guitar**, a **ukulele**, or a **staff** instead of keys: its
  instrument button, beside the type (Keys, Guitar, Ukulele, Staff, Names; `--lane-instrument 2:guitar`),
  steps through them. The lane's keys give way to the instrument's strings: each chord falls
  as a row of fret numbers across them, as a line of tab writes it (`x 3 2 0 1 0` for C, `x`
  a string not played, `0` an open one), with a bar up each string it sounds for as long as it
  lasts (hollow for an open string, as its ring on the neck is), onto a neck at the foot of the
  lane. The neck shows the chord sounding as a chord box
  does, its frets dotted and its name beside it, an `x` over a string left out and a ring
  over an open one, and the first fret's number beside it when the shape sits higher up the
  neck. Turn on **Note names on the neck** in the View panel (`--neck-names on`; off at
  first, and apart from the note names on the falling notes) to letter each dot with its note
  where it has room; each open string's ring then grows nearly to a dot's size to carry its own,
  so every note of the chord is named, and a note played on two strings, an octave apart, shows
  the same letter on both. Each chord is held the easiest way, the same way each time: the open shapes chord
  charts print, and a barre past them (F as `133211`); on a guitar the lowest string
  played is the chord's bass, so `C/E` starts on its E, and the Bass button is not offered.
  The instrument is saved in the song's views with the type.

  A lane of chords can also be drawn on a **musical staff** (step the instrument button to
  **Staff**, or `--lane-instrument 2:staff`): each chord falls as a framed mini-staff card with
  a clef and stacked noteheads whose shape (whole, dotted half, half, quarter, or eighth) reflects
  its length in beats, with a subtle card-width hold band rising from its top to the next chord,
  onto a stationary staff at the foot of the lane showing the chord sounding. A **Clef** button
  on the lane (`Auto`, `Treble`, `Bass`; `--lane-clef 2:bass`) chooses the clef — `Auto` picks
  bass when the lane's melodic parts sit below middle C and treble otherwise, and treble shifts
  chords up an octave so they sit inside the treble staff. The **Bass** button stays available
  for slash chords, **Staff notes in note colors** in the View panel (`--staff-note-colors on`;
  off at first, separate from *Chord keys in note colors*) colors the noteheads, and **Note names
  on the staff** in the View panel (`--staff-names on`; off at first) draws note letters beside
  the noteheads. Both instrument and clef are saved in the song's views.

  With **Names** (`--lane-instrument 2:names`), a lane of chords shows just the chords' names:
  each falls large and centered, over a thin bar as long as the chord lasts, and the foot of the
  lane names the chord sounding in big letters, with the next one after an arrow. Turn on
  **Chord names in root colors** in the View panel (`--chord-name-colors on`; off at first) to
  write each name in its root note's color, so an F chord is F's blue and an A minor A's magenta.

- **Fixed 4 × 4 reference grid, no setup needed.** Every lane chip opens the same 4 × 4 grid of
  16 cells (row 1 is 1–4, row 2 is 5–8, row 3 is 9–12, row 4 is 13–16). Occupied cells light up
  bright in their lane color; empty cells are dimmed; the item's current cell is ringed in white.
  Only lanes that have at least one played part (or standalone Lyrics or Chords) appear on the
  stage and in the Lanes panel — empty cells and empty rows close up automatically. Placing parts
  in cells 1 and 4 produces one row of 2 boxes (identical to cells 1 and 2); cells 1 and 9 produce
  two rows of 1 box (identical to cells 1 and 5).
- Each part's lane chip in the Parts panel shows which cell (1–16) it falls on, in that cell's
  color. A part you neither play nor view has a blank chip; picking a cell from it also turns the
  part's **View** on. Clicking **Play** or **View** on a part that has not been placed on a lane
  yet opens the 4 × 4 picker so you choose its cell; once placed, toggling it to **Hear**/**Off**
  remembers that cell so clicking **Play** or **View** restores it in one click. Clicking a part's
  already-active **Play** or **View** button re-opens the 4 × 4 picker to move it.
  Press **Alt** + number (or **Alt+Enter** on the selected part) to step the part through the
  active lanes and the first empty cell without opening the picker.
- **Alt+Shift** + number, or a **right-click** (a **long press** on a touch screen) on a part's
  lane chip or View button, puts that part alone on the lowest empty cell and plays it.
- **Alt+]**, or **Rotate** under the parts in the Parts panel (dimmed with fewer than two active
  lanes), rotates the active lanes in place: each active cell trades places with the next active
  cell (wrapping around), carrying its parts, name, and lane settings with it. **Alt+[** rotates
  them the other way.
- Only the parts you play fall, on whichever cell they are placed on. Each lane shows only the keys
  of the parts you play on it, so its keys are as wide as possible, and keeps its cell number
  (1–16) and color at its top left, with the pictures of its parts beside the number. If a lane's
  keys get too narrow to read, it says **Too narrow** across its top until you widen the window or
  move parts to fewer boxes per row (the **All parts** side skips the warning).
- Each lane has its own color, always the same for the same lane: its
  number at the top is in that color, and so is the lane chip of every part on it. Beside the
  number are the pictures of the parts you play on that lane, each in its own part color, so you
  can tell them apart however you have the notes colored.
- With more than one lane shown, the lane of the part picked in the Parts panel is framed where its
  notes fall, so you see which lane it falls on, while that part is played. Picking a part of
  drums frames a lane only where the drums have one of their own.
- **Name a lane**, such as "Right hand": click its number at the top of the lane or its
  **Rename** in the Lanes panel, or press
  **Alt+N** for the lane of the part picked in the Parts panel, type the
  name and press **Enter**; **Esc** leaves it as it was, and an empty name takes it away. The name
  shows at the top of the lane, after its number. It moves with the lane's parts when you rotate
  the lanes, and a view keeps it. If you take a lane away by mistake, the next lane you add gets
  its name back (until you reset the parts or close the song).
- **Rows of lanes.** Putting parts on different rows of the 4 × 4 picker stacks them into rows on
  the stage (up to 4 rows, up to 4 lanes per row). Each row is a stage of its own, with its own
  keyboard, and the rows share the height evenly at first; the lyrics stay one row across the top.
  With more than one row each lane is framed, keys and all, since a lane of one row meets a
  different one on the row under it. A lane keeps its cell number, its color and its name whichever
  row it falls on.
  A lane of drums takes a place in the rows like any other, its tracks falling in it. The rows are
  shorter than the whole screen, so with **Grid at full speed** (the View panel, on at first) each
  shows a little less of what is coming and the notes fall at the speed you are used to.
  PianoMachine remembers the choice.
- **How tall each row is.** Drag the dark line between two rows up or down to give one more of
  the height and the other less; the pointer changes over it. Or open **Layout** at the top of the
  **Lanes** panel: when two or more rows are shown, each row has its height in percent with **−**
  and **+** (5% a step, the other rows making room), and **Even** puts every row back to the same
  height. A row keeps at least 10%. PianoMachine remembers the heights, and a view saves them.
- **Equal boxes.** A lane is normally as wide as its keys need, so lanes on a row can differ
  and a lane narrows or widens as **auto-fit** changes its keys. Turn on **Equal boxes** in the
  **Layout** popup of the **Lanes** panel to make every lane a box of the same width, as the boxes
  of **All parts** are: each takes a cell of the widest row, its keys stretched to fill it, and a
  short row's boxes are as wide as a full row's. The boxes then keep their width while the song
  plays; row heights still change as above. PianoMachine remembers it, and a view saves it.
- Start with `--lane 2:3,4` to put parts 3 and 4 on cell 2 (or `--lane 5:3` for row 2, column 1;
  cells 1–16); `--lane-name "2:Left hand"` names cell 2; `--lyrics-lane 4` places lyrics on cell 4.

### Views

A **view** puts the parts back as you set them, in one pick: which parts you play, which are muted
or soloed, curated or by channel, how many lanes, the shape they stand in, their names and which
lane each part is on, and the drum tracks muted or soloed. Save as many as you like for a song, such as "Right hand" or "Bass and drums".

- **V**, or the **Views** button in the [Lanes panel](#more-lanes)'s header, opens the song's views.
  Click one, or press its number, to put it back. **Save as new view** saves the parts as they
  are now, as "View 1", "View 2" and so on.
- Once you change a part after putting a view back, an asterisk follows its name in the list, and the list offers **Save changes
  to** that view. Nothing asks you to save: pick another view or carry on as you like.
- **F2** renames the view picked: type the name and press **Enter** (**Esc** keeps the old one).
- **Delete**, or a right-click on a view, deletes it; press or click it again to confirm.
- Renaming and deleting need a keyboard, so on a tablet the list says only what a tap does: a tap
  applies a view, a tap away closes the list.
- A view belongs to the song's file, wherever it is: the same file in another package, or opened
  on its own, has the same views. If the song's parts have changed since, the view puts back the
  parts it still finds and says how many it did not.
- A view saved before this version stands its lanes on one row; save it again to keep the shape
  you have now.
- A song still opens as it always has; nothing changes until you pick a view. The speed, the
  transpose and the loop are not part of a view.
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

**To send one song's views to an iPad or an iPhone**, pick **Show these views as a QR code…** at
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

## Drums

Drums show as a row of **drum pads** across the foot of the screen, a band one line of text tall.
Each pad carries its drum's name, or the drum's picture where the name would not fit across it, and
lights up while that drum is being hit, so you can see what the kit is doing without giving it a
quarter of the screen. Nothing falls into the pads.

- In the [all-parts grid](#one-part-at-a-time) the drums are a box of their own, their hits
  falling as on a lane of drums, and no row of pads shows under it; with **Drums in the grid** off
  (**Shift+D**), they are the row of pads under the grid instead, because it costs the boxes
  almost no room. **D** (or `--drums`) keeps the row shown whenever the song has drums and no
  drums' box shows them already, with the drums of parts you are not playing lighting it, to keep
  time by. With the grid and **Drum pads always** both on, the row is drawn once across the whole
  width, never twice.
- Where the screen is wide enough, the row has a pad for each of the thirteen drum sounds; narrower,
  it has the six tracks: hi-hat, snare, kick, toms, cymbals and other drums.
- **To watch the hits coming**, give the drums a lane of their own. That lane shows no keys:
  it is split into thirteen tracks, each always in its own color, for closed, pedal and open hi-hat,
  side stick, snare, clap, kick, high, mid and floor tom, crash, ride and other. The hits fall down
  the tracks onto that lane's own pads. Put the drums on a lane of their own to see them like
  this beside a melody on another, or beside **Show every part**. When the drums are the only thing
  on the screen, they take the whole width.
- A falling hit is edged in white while it sounds, its box waiting at the hit line until it stops,
  and its pad lights at the same moment. A strong hit falls lighter, with a white triangle pointing
  down across the top of the box; a soft one falls darker.
- **Click a pad** to mute that drum in every part. **Right-click** it to solo it: while any drum is
  soloed, the others are silent. A silent pad is dark; a soloed pad is framed in blue. A pad of the
  six-track row mutes or solos its whole track (every hi-hat, for one).

Drums are not only on MIDI channel 10. When a song turns another channel into a drum part (with
Roland GS's "Use for Rhythm Part" message), those drums play as a drum kit and show on the pads too.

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

The **Practice** panel has the same aids: speed and transpose − and + (right-click, or long-press
on a touch screen, speed − or + to step by 10% instead of 5%), the metronome, the
count-in, the click volume, and the loop, with **Start here**, then **End here**, then **Clear**.
The bottom bar's **Loop** button does the same three steps.

The **View** and **Settings** panels are in sections, each headed by its name and a line saying
what it holds. Click a heading to fold the section away, and again to open it; the button beside
the panel's close button folds every section, or, with any folded, opens them all. Which sections
are folded is remembered. A setting that only matters with another one on shows only then: the
repeated note names with the note names, the last chord with chords on the lanes, the split with
the chord you play, and your keyboard's size with your keyboard shown.

The **View** panel has what the screen shows:

| Section | Holds |
|---|---|
| **Lyrics** | Show the lyrics, two lines above the notes, chords over the lyrics (off, the chart or the chord part) |
| **Falling notes** | Note names, name repeated notes, color by pitch, part or octave, the color guide, softer colors, note strength, darken struck notes |
| **Chords** | The chord part, chords on the lanes, the last chord in the corner, chord keys in note colors, chord names in root colors, note names on a guitar's neck, the slash chord bass, and the chord you play and its split (with MIDI only) |
| **Keyboard** | Fit to what is playing, and your own keyboard and its size (with MIDI only) |
| **Lanes and grid** | The hit line, beat lines, all parts as a grid, the grid at full speed, the drums in the grid as a box, the drum pads always, the timeline under the seek bar |

The **Settings** panel has what you change least:

| Section | Holds |
|---|---|
| **Sound** | The sound bank playing (**Choose…** another, and how its download is going), and the **Note timing** of the falling notes against the sound |
| **MIDI out** | The device the song is sent to (**Change** opens the list), the volume sent, and fewer messages for a slow link |
| **MIDI in** | The device you play on, the channels heard, MIDI thru, and Bluetooth MIDI pairing on a tablet or phone |
| **Language** | The language, and the instrument names translated or in their original English |
| **General** | Keep the screen on (on a tablet or phone), the views folder, and **Package Builder control**, which lets the PM Package Builder play songs here (off until you switch it on; neither row is on a tablet) |
| **Updates** | **Look for new versions** on its own (on until you switch it off), and **Check now**, under the version you have |

**A newer version** is offered over the song list, a few seconds after PianoMachine starts and at
most once a day: **Download** (the setup program on Windows, the package on macOS), or **Open the
release page** elsewhere, where you pick your file; **Skip this version**, which says no more of
it; or **Later**. It opens in your browser, and you install it as you installed this one:
PianoMachine downloads and installs nothing itself. While a song is open the offer waits for the
song list. **Check now** looks at once, even with looking switched off or the version skipped, and
says what it found.

**Ctrl+,** opens and closes the Settings panel, and **Esc** closes any panel, and does nothing
more: **Shift+Esc** is the key back to the song list. The keys for each
setting still work as before, and every change is remembered.

## Lyrics

A KAR or MIDI file with lyrics shows them on a line of their own above the falling notes, never over
them. The line being sung and the next one alternate between the left and right halves of the
screen (a line too long for half the screen is shown alone), and the words turn amber as they are
sung. Turn on **Two lines above the notes** in the View panel (or start with `--lyrics-lines 2`) to stack the
two lines one above the other instead, each centered across the full width and shrunk only when too
long for the window. **L** hides and shows the lyrics, giving their space back to the notes; `--lyrics off` starts
with them hidden.

**The lyrics have a line of their own in the Parts panel**, first, before the parts, with three
buttons and a lane chip:

- **View** puts the lyrics on a lane of their own, the one its chip says, whatever **L** says.
- **Default**, how a song opens, leaves them to **L** and the View panel: the line above the notes
  while those show lyrics, and nothing while they hide them.
- **Off** draws no lyrics at all, whatever **L** says.

Clicking the Lyrics line's row puts the parts list's cursor on it, as clicking a part's row does:
the row lights up and the screen frames the lane the lyrics have, if they have one. The part you
play is left as it was.

A lane chip is struck with a red cross while what it names is not drawn on that lane: the
lyrics on **View** whose lane a part you play has taken, and a part of drums alone played where
a melody is, whose hits show on the drum pads instead.

**All parts** shows the instruments across the whole stage on its own; the lyrics lane appears only
on the selected lanes view (lyrics still show in the row above the stage when enabled).

With **View** chosen, while no part you play falls on their lane, the lyrics have it to
themselves and are drawn there as a karaoke screen shows them: two lines, one above the other,
large, each shrunk only when too long for the lane, and the line above the notes goes away. So to
read the words beside the part you play, **right-click** the Lyrics line's lane chip: they move
alone onto a new lane at the right. Click the chip to open the same lane picker a part's chip
opens, and pick the lane they go to, or press **View** again to step them to the next lane; on
a lane with a part you play, they go back to the line above the notes. With no part
played at all, the whole screen is the karaoke screen. A view keeps their lane and which of the
three buttons is chosen, Reset puts them back on Default and the first lane, and
`--lyrics-lane 2` starts with them on lane 2, on View.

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
lane of type Chord part show. At first it is the part that plays chords longest (the View
panel's Chord part reads *Auto* with its name); step it there through the parts that play
chords, or press **Shift+C** to make the part under the parts cursor the chord part, and again
to give the choice back to the song. While something shows its chords, the Parts panel marks it with a small blue
chord beside its name. A view keeps it, and Reset gives it back to the song.

**Chords on the lanes** (the View panel; off at first, or `--roll-chords
off|chart|part|detected|struck`) draws a faint line across a lane where each chord starts, falling
with the notes, with the chord's name above it, always at the far left of the lane and always
the same size, however long the name is. Each name sits on a faint, half-clear plate, so it reads
over the notes falling under it; where a note would show its own letter under a chord's name, the
note keeps its box and loses the letter. **The song's chart** shows the chords the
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
chord names and lines on the lanes. The boxes of the all-parts grid keep their notes falling all
the way to their keys: a box is small and is not there to play from.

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
| **Shift+[** / **Shift+]** | Send the song quieter or louder to the device | `--midi-level PERCENT` |

A device name can be given in part and in any case. The top right always says where the song plays.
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

- **Type** to search titles and artists; case and accents do not matter. On a tablet, tap the
  search field first to bring up the keyboard. The **×** in the field, or **Esc**, clears the
  search; with no search, **Esc** quits on a computer, does nothing on an iPad or an iPhone, and on
  Android puts the app in the background, as **Back** does. **Backspace** takes the last letter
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
- Each song shows its two **scores**, 0 to 10: **Play**, how well it suits playing along, and
  **Sing**, how well its words serve singing along. They are the same scores
  [Open a file](#opening-a-midi-or-kar-file) shows. A packaged song shows what its curator scored
  it; a loose file from a folder is scored in the background soon after the app starts, so its
  scores appear a moment later. A song with no words shows no Sing score.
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
  is in any folder. Recent and the favorites are kept on each computer or tablet, beside your
  other settings, and on a computer PianoMachine and PianoMachine Pocket share them: a song you
  star or open in one is starred, or first in Recent, in the other, even with both open (it shows
  when you go back to the song list or click into the window). On an iPhone, an iPad or Android each
  app keeps its own. There is always a first folder, **Favorites** (**Favoritas** in Portuguese),
  named in the language PianoMachine speaks, even after you change it, until you rename it. The
  songs starred before folders came are in it.
- **Each folder has a menu of its own.** While a folder's songs are shown, its chip ends in a
  **⋯**: click or tap the ⋯ to open the folder's menu. A right-click on any folder's chip opens
  its menu too, as does a long press on a tablet or a phone, and the **menu key** or
  **Shift+F10** opens the menu of the folder shown. In it:
  - **Show as a QR code** shows the folder as a code. Point an iPad's or an iPhone's **Camera
    app** at it and tap the link it offers, which opens it in PianoMachine: it asks which folder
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
  tablet, drag it; let go while it moves and it keeps scrolling for a moment, as every list does.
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
of the file you chose last. On an iPad, open a file from the Files app instead; on Android, open it
with the app from Downloads or a file manager.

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
`.pmpkg` files in your system's file dialog, which starts in your downloads folder. On an iPad it
shows the system's file browser instead, where you can choose packages from the iPad itself, iCloud
Drive, or any cloud drive whose app you have installed, such as Google Drive, Dropbox or OneDrive;
on Android, the same from the device's Downloads.

A package you install, double-click, drop on the window or open from the Files app (or, on
Android, open with the app) is copied into the `packages` folder, named after the package. Adding a
newer version of a package you already have replaces the older one. A file that is neither a
package nor a MIDI or KAR file is refused by its name.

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

**Chords.** The scan also measures how a song's chords would show on PianoMachine's lanes:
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
or ▶ PianoMachine). **PianoMachine does not listen until you turn it on**: in its Settings panel,
switch on **Package Builder control** (under General), which it remembers. It then listens on `127.0.0.1:7370`, from
this computer only; `--api-port N` moves it (type that port in Settings' "PianoMachine's port"),
`--api` turns it on for one run and `--no-api` off.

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

## PianoMachine Pocket

PianoMachine Pocket is a second, simpler app for picking a song and playing along at once: the
whole song in one lane (**All parts**), or one or two lanes of the parts you choose (the
**Stage**), as PianoMachine's two views. It is made for a phone's
screen and runs on the computer too, in a window you can make as small as a phone. Every installer
puts it beside PianoMachine (as **PianoMachine Pocket** in the Start menu, Applications or your
desktop's menus; `pianomachine-pocket` to type).

![PianoMachine Pocket on a phone-sized window: the tune in lane 1 over the bass in lane 2, the lyrics and the bar](images/pocket.png)

It reads the same songs as PianoMachine: the packages you added there, your folder of MIDI and KAR
files, and the downloaded instrument bank. On a computer it shares Recent and the favorites
folders with PianoMachine too. Its own settings (window, language, the switches below) are kept
apart from PianoMachine's, so both can be open at once.

It chooses the instrument bank as PianoMachine does: with no other bank set, it plays the bundled
GeneralUser GS while it downloads Colombo (262 MB) into the shared data folder, and switches to it
once it is ready, mid-song too. This is the same on a computer and on an iPhone.
`--no-download` turns the download off; **Download** in the menu's MIDI and sound panel starts it
again after a failure.

### Its screens

- **The song list** is PianoMachine's own (search, filters, the song language, **Open a file** and
  **Folder**, Recent and Favorites), laid out for the window's width. A song you pick opens in All
  parts.
- **All parts** is the whole song in one lane, every pitched part in its color over keys fitted
  to the song, and the whole song heard, on the same warm background as PianoMachine's All parts.
  Tap or click the notes (or press **F**) to cycle through the
  song's part families (Keys, Guitars, Bass, Drums, and so on) and back to every part. The lyrics'
  strip sits at the top by default (configurable to top or bottom in **View**), and the bar (play
  and pause, the time and the seek bar) sits at the foot. Play starts at once, with no count-in.
- **The Stage** is for playing a part yourself: one lane, or two while a part is in lane 2 (or
  lane 2 shows the song's chord chart), stacked when the window is taller than wide and side by side
  otherwise, each filling the whole width it has (half of it, side by side), its keys widened to the
  part's range. Its lanes start empty; the Parts dialog fills them, and **Lanes** configures each
  lane's mode (notes, chart chords, detected chords) and instrument (keys, guitar, ukulele, staff).
  Each song's lanes and their settings are remembered and opened again the next time.

### The Parts dialog

**P**, or **Parts** in the menu, opens it over the Stage. Each part has three places, **1**, **2**
and **None**, and a button with its role:

- A part in a lane is shown and heard (**View**); its button mutes it (**Play**) for you to play.
- A part in None is heard and not shown (**Hear**); its button turns it **Off**.

Moving a part between a lane and None makes it heard again. The lyrics' switch heads the dialog
when the song has lyrics. A tap beside the dialog, or **Esc**, closes it.

### The menu

The button at the left end of the bar (or **Tab**) unfolds the menu over the notes: the song's
title, then **Songs**, **All parts**, **Stage**, **Parts**, **Lanes**, and the panels of
PianoMachine's own controls, one at a time at the right:

- **Lanes** (**C**): show/hide, mute, or solo each lane, and set its mode (Notes, Chart, or
  Chords) and, for chord lanes, its instrument (Keys, Guitar, Ukulele, or Staff), slash chord bass,
  and staff clef.
- **View** (**V**): lyrics (show, top or bottom position, two lines, chords over lyrics), falling
  notes (note names, repeated names, color scheme, softer colors, note strength, darken struck
  notes), chords (chords on the lanes, last chord, chord/staff note colors, neck/staff names, slash
  chord bass), keyboard (fit to what is playing), and lanes (hit line, beat lines, all parts as a
  grid, grid speed, drum pads always, seek bar timeline).
- **Speed and loop**: slower and faster, the loop's start and end.
- **Transpose**.
- **Metronome and count-in**, and the click's volume. The count-in plays on the Stage only.
- **MIDI and sound**: the MIDI output and input, thru, the volume sent and fewer messages, and the
  instrument bank (choose a file, the bundled bank, or download Colombo).
- **Language**: the language Pocket speaks, and whether General MIDI instrument names are
  translated or kept in English.
- **Updates**: looking for new versions on its own, and **Check now**. A newer version is offered
  over the song list, as in PianoMachine; on a phone or tablet it opens the release page.

The switches are remembered; the speed, the loop and the transpose belong to the song and start
again with each song, as in PianoMachine.

### Pocket's keys

| Key | Does |
|---|---|
| **Space** / **Enter** | Play or pause |
| **Home** | Go to the start |
| **Left** / **Right** | Back or forward five seconds |
| **1**–**9** | Step a part through None, lane 1 and lane 2 (with **Shift**: mute it); from All parts, shows the Stage |
| **P** | The Parts dialog |
| **C** | Lanes (chord mode, guitar/ukulele/staff, bass, clef) |
| **V** | View settings (colors, chords, lyrics position, note names, guides) |
| **F** | Cycle part families on All parts (also a click or tap on the notes) |
| **E** | Between All parts and the Stage |
| **Tab** | Unfold or fold the menu |
| **Ctrl+R** | Toggle portrait and landscape on desktop (on any screen) |
| **-** / **=** | Slower, faster |
| **Up** / **Down** | Transpose |
| **A** / **B** / **Backspace** | Loop start, loop end, clear the loop |
| **M** / **Shift+M** | Metronome, count-in |
| **[** / **]** | Click quieter, louder |
| **L** | Show or hide the lyrics |
| **O** / **I**, **Shift+O** / **Shift+I**, **T** | Next MIDI output, input; their lists; MIDI thru |
| **Esc** / **Backspace** | Close what is open, then back to the song list (the song pauses) |
| **Ctrl+L** | Choose the language (on any screen) |
| **Ctrl+Shift+L** | Instrument names translated or in their original English |

### Pocket's command line

```sh
pianomachine-pocket                      # the song list
pianomachine-pocket --play song.kar      # open a MIDI or KAR file in All parts and play it
pianomachine-pocket --phone portrait     # a window an iPhone's size, with a finger's sizes
```

- `SONG`: a MIDI or KAR file (or a package, its first song) to open in All parts; `--play` plays it.
- `--packages DIR` (repeatable) and `--song-folder DIR`: other places to read songs from.
- `--soundfont BANK.sf2`: an instrument bank for this run. `--locale pt-BR` (or `en`): a language.
- `--window WxH`, `--touch on|off`, `--phone portrait|landscape`: the window's size and touch sizes.
- `--speed PERCENT`, `--transpose N`, `--loop A,B`, `--metronome`, `--no-count-in`,
  `--click-volume PERCENT`: the practice aids for the run.
- `--lane L:N,N` puts parts N in lane L and opens the Stage; `--mute N,N` mutes parts.
- `--midi-out NAME`, `--midi-in NAME`, `--midi-thru`: the MIDI ports, by part of their names.
- `--register` / `--unregister`: on Linux, puts Pocket in the menus (or takes it out) for a
  tarball or a portable copy. Pocket opens no file type of its own.

### Pocket on an iPhone

On an iPhone Pocket is **PM Pocket** on the home screen, installed from its own `.ipa` (see the
README). It has no **Open a file** or **Folder** there; songs come in three ways:

- **Install**, at the top right of the song list, opens the system's file browser: choose `.pmpkg`
  packages from the iPhone, iCloud Drive or any cloud drive whose app you have installed.
- **The Files app**: Pocket's folder is under **On My iPhone**; copy packages into its
  `packages` folder.
- **Open in**: share a package or a MIDI or KAR file from another app (Mail, Safari, Files) to
  PM Pocket.

A package added any of these ways is copied into `packages`, as on a computer. The screen stays
on while a song plays, and the song pauses when you leave the app.

### Pocket on an Android phone

On Android Pocket is **PM Pocket** in the app drawer, installed from its own `.apk` (see the
README); the full app for an Android tablet is **PianoMachine**, from the other. Android asks once
to allow installing apps from the browser or file manager that opened the file, and each release
installs over the last, keeping your settings and songs. Pocket has no **Open a file** or
**Folder**; songs come in two ways:

- **Install**, at the top right of the song list, opens the system's file browser: choose `.pmpkg`
  packages from the phone's Downloads or any cloud drive whose app you have installed. A MIDI or KAR
  file chosen there is played.
- **Open with**: open a package or a MIDI or KAR file from Downloads, a file manager or the
  browser's download notification, and choose PM Pocket. Android has no type for `.pmpkg`, so Pocket
  is offered for any file it does not know; anything but a package or a MIDI or KAR file is refused
  with a line saying so.

A package added either way is copied into Pocket's `packages` folder, as on a computer; Android
keeps that folder from file managers, so it cannot be copied into by hand.

- **Back** closes what is open, as **Esc** does: the keyboard, a search, a list or panel, then the
  song, back to the song list. On the song list with nothing open, it puts Pocket in the
  background, where it waits as you left it.
- The song **pauses when you leave the app**, when another app starts playing, and for a phone
  call, after which it plays on by itself. A notification's chime only lowers it for a moment.
- The screen stays on while a song plays.
- **A MIDI keyboard** plugged in over USB, or connected over Bluetooth from **Pair…** in the
  Settings panel, lights the keys you play and can play the song
  ([Playing over MIDI](#playing-over-midi)).

### Pocket's console twin

On Windows, `pianomachine-pocket-console` is the same program printing to the terminal, for
`--help` and the log, in the portable copy. `pianomachine-pocket --help` lists every option.

## Keyboard reference

| Key | Does |
|---|---|
| **Space** | Play or pause |
| **Left** / **Right** | Back or forward five seconds |
| **Home** | Go to the start, or to the loop's start |
| **Shift+Esc** | Back to the song list (Esc alone does, on a tablet or a phone, with no panel open) |
| **Esc** | Close the panel at the right |
| **Ctrl+L** | Choose the language (on the song list too) |
| **Ctrl+Shift+L** | Instrument names translated or in their original English |
| **Ctrl+,** | Settings |
| **F10** | Open the packages folder (on the song list too) |
| **1**–**9** | Play a part (with **Shift**: mute; **Ctrl**: solo; **Alt**: next lane; **Alt+Shift**: a new lane) |
| **0** | Play only the part under the cursor (with **Shift**: unmute all; **Ctrl**: unsolo all; **Alt**: all on lane 1) |
| **Page Up** / **Page Down**, **Enter** | Move the parts cursor, play the part under it |
| **R** | Reset every part (press twice to confirm) |
| **C** | Curated parts or parts by channel (packaged songs) |
| **Shift+C** | Make the part under the cursor the chord part, or give it back to the song |
| **V** | The song's views: save, rename, delete, export to or import from a folder; **1**–**9** in the list apply one |
| **F1** / **F2** | All parts, Stage |
| **F3**–**F7** | Open or close the Parts, Lanes, Practice, View, Settings panel |
| **Tab** | Open or close the Parts panel |
| **Ctrl+Tab** | Hide or restore open panels and All parts, leaving only your lanes |
| **G** | The parts' timelines under their names, or none |
| **D** | Always show the drum pads |
| **Shift+D** | The drums in the all-parts grid as a box with their hits falling, or as a row of pads |
| **-** / **=** | Slower, faster |
| **A** / **B** / **Backspace** | Loop start, loop end, clear the loop |
| **Up** / **Down** | Transpose |
| **M** / **Shift+M** | Metronome, count-in |
| **[** / **]** | Click quieter, louder |
| **L** | Lyrics on or off |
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
| **Shift+[** / **Shift+]** | The song quieter, louder on the MIDI device |
| **Ctrl+Backspace** / **Alt+Backspace** | While typing a search or a name, clear it all |
