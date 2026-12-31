# The interface

> Product decisions, each with the reasoning that produced it: what the product must do, and why
> it is that way. Part of [`docs/decisions/`](README.md); how the thing is built is in
> [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md).

## One layout for the mouse and for touch

*Amended by [one app laid out for its screen](foundations.md#one-app-laid-out-for-the-screen-it-is-on-pocket-becomes-the-full-apps-compact-mode) (2026-12-12): a small screen gets a compact form of this layout, chosen by the screen and never by a switch; the mouse and the finger still share each form.*

**The song screen and the song list are redesigned as one layout that serves a desktop and a
tablet alike** (2026-12-02). The screen had grown into two rows of about thirty text buttons of
equal weight, a parts list of small unlabeled boxes whose meaning changed with the mouse button,
and key hints and command-line text in the notices. It worked with a mouse and keys, but it looked
like a developer's tool, and a finger could not use it: a finger has one button, and the targets
were sized for a pointer. Fitting that screen to touch one item at a time (a long-press menu for
each right-click, a "More" button for what does not fit) would have kept the clutter and added
gestures. One redesign, for both kinds of screen, replaces it. It was built the same day, from a clickable
mockup. The entries further down that describe the control strip, the status line, the parts
list's boxes and their mouse buttons, Tab's views of the list and the Settings list are marked
replaced; they are kept for their reasoning, and their keys still work unless an entry says
otherwise.

- **The falling notes and the keyboard take the screen.** A bar along the bottom holds only what
  is used all the time: back to the start, play and pause, the time, the seek bar with the loop on
  it, the loop button and the speed. Playing is what everything else waits on, so it is the
  largest button.
- **Everything else is in four labeled panels**, opened from buttons in the title row: **Parts**,
  **Practice** (speed, transpose, metronome, count-in, the loop), **View** (lyrics, chords, note
  names, colors, lanes, drum tracks, beat lines, song views) and **Settings** (the sound bank, MIDI,
  the language). A panel groups its controls under plain names, with a short line saying what each
  does where the name is not enough. Settings becomes a panel and replaces the Settings list over
  the song.
- **The title row names the song and its artist**, never the file, with **‹ Songs** before them to
  go back, and the MIDI port's state beside the panel buttons.
- **The keys stay, but leave the screen.** Every key keeps working as a shortcut. Key hints are no
  longer drawn on the screen or in the song list's footer; the keys sheet lists them, and a
  button's tooltip names its key.
- **Notices use the person's words, with a button for what to do next**: "Playing with the
  built-in sound bank. Colombo sounds better (237 MB)." with *Download* and *Not now*, never an
  option or an environment variable.

> The four roles, and what this decision says of them below (the role buttons and their clicks
> and right-clicks, the slim panel's role button, the roles as pictures, a lane chip's number and
> its blank patch, any part's role changed, and Rotate), are replaced 2026-12-12 by [a lane, or none, and the lane's I play](parts.md#a-part-goes-on-a-lane-or-on-none-and-the-lane-says-who-plays-it), on
> [the Lanes panel](#the-lanes-panel-is-where-a-song-is-played-parts-is-its-configuration). The play and mute switches stay; Pocket's Parts dialog showed the
> roles until [its own lanes followed the full app's](#pockets-lanes-follow-the-full-apps-one-lanes-dialog-up-to-three-lanes-in-a-shape) (2026-12-12).

**Each part has one of four roles, picked with one tap or click: *I play*, *Shown*, *Heard* and
*Off*** (2026-12-02). The roles are the four combinations of the play and mute switches
([separate switches](parts.md#playing-a-part-and-muting-it-are-separate-switches)), named for what
the person wants: *I play* is played and muted (the notes fall and the person plays them),
*Shown* is played and heard (the notes fall as a guide), *Heard* is not played and heard
(accompaniment), and *Off* is neither. The switches underneath do not change, nor do their keys.
What goes is the meaning tied to each mouse button: a right-click that plays a part alone and a
middle-click that plays and mutes together were quick but could not be guessed, and a finger has
neither. Solo stays a button of its own on each part, as it changes only what sounds. A part whose
notes fall has a **lane chip** in its lane's color, which a click opens [its lane
picker](display.md#a-lane-chip-opens-a-picker-of-the-lanes-rather-than-stepping-one-on)
under. *I play*
notes are drawn bright and *Shown* notes dimmer, so the part to play stands out.

**A right-click on a part's *I play* or *Shown* role makes it the only part falling on its lane**
(2026-12-03). Switching from one part to another on a lane took a click on the new part and
another on the old one; the right-click does both. The other parts on that lane stop falling and
keep whether they are heard (*Shown* becomes *Heard*, *I play* becomes *Off*); the other lanes
are left alone, so a hand set up on one lane is not undone by a change on another. It is a
shortcut only: everything it does can still be done by clicks, so the mouse and touch layout loses
nothing for a finger having one button. *Heard* and *Off* take no right-click, as they put nothing
on a lane.

**A click on a part's *I play* or *Shown* role it already has moves it to the next lane**
(2026-12-03). Clicking a role already set did nothing, and the
click now has a use, without moving the hand to the chip. It is the one step-one-lane-on a mouse
has, now that [the chip opens a
picker](display.md#a-lane-chip-opens-a-picker-of-the-lanes-rather-than-stepping-one-on)
(2026-12-04), so the next lane over is still one click away. (The dense layout's single role button stepped the role instead, a click there always
meaning the next role; that layout is gone, 2026-12-03.)

**The Parts panel always fits its parts on the screen, down to a limit** (2026-12-02). It takes
the roomiest of three layouts whose rows all fit: **full** (the name on one line, the four roles
below it), **compact** (one line a part, the roles inline and shortened) and **dense** (a color
strip, the name, and one role button that steps to the next role on each tap). The panel widens a
little in the denser layouts so the names stay readable. Past dense the list scrolls: on a tablet
a row never drops below the 44-point touch size, so a song of two dozen parts scrolls there. A song
is set up in this panel, and seeing every part at once while doing it is worth more than room for
the notes; a list that scrolls hides parts that matter.

**A denser Parts layout is taken only when its rows are lower** (2026-12-02). On a tablet a dense
row is as tall as a compact one, since neither drops below the touch size, so dense saved nothing
there: it hid the four roles behind one button and the list scrolled all the same. Where dense
gains no room, the panel stays compact and scrolls; on a desktop, where dense rows are lower, it
is unchanged.

**The dense layout is gone: the panel stops at compact and scrolls** (2026-12-03; replaces the
dense layout in the two entries above, on a desktop as on a tablet). A window of ordinary height
reached it easily, sixteen parts being enough, and where it was reached the panel stopped saying
what each part was set to: one picture shows the role a part has now, not the four it could take,
and giving a part a role took up to three taps with the panel changing under each. Seeing every
part at once is worth less than seeing, and setting, what every part is. So the roles are on every
row in every layout, and a list too long for the window scrolls. The role button's step to the
next role goes with it, and so does its right-click, which gave a part *Shown*; *Play* and *Shown*
keep their own right-click.

**On a desktop the Parts panel stays beside the notes; on a tablet the panels slide over them,
and the Parts panel can be pinned beside them, which it is at first** (2026-12-02). A wide window
has room for the panel and the notes together. A tablet has less, so a panel covers the notes and
closes when done. The Parts panel is the exception while a song is being set up: the person tries
roles and lanes and watches the notes change, which a panel over the notes would hide. So it opens
pinned, the notes narrowing beside it, and a **Pinned** button in its header lets it slide over
again once the song is set up.

**Only the Parts panel has a pin; Practice, View and Settings always lie over the notes**
(2026-12-02; amends the entry above). The Parts panel starts pinned beside the notes, on a desktop
too, and its **Pin** button moves it over them for the rest of the run. The other panels are
glanced at and closed, so they never need to share the window with the notes: a desktop window is
not always wide, and pinning them only narrowed the notes for nothing. A pin was tried on every
panel the same day, and dropped.

**The Parts panel's pin pins every panel** (2026-12-02; replaces the entry above). Pinned, Practice,
View and Settings open beside the notes too; unpinned, all of them lie over the notes. One pin, in
the Parts panel's header, sets it for every panel: a person who wants the notes uncovered wants it
for every panel, and the panel that matters most while setting up a song is where it is set.

**The Parts panel's width and the pin are remembered between runs** (2026-12-02; amends "for the
rest of the run" above). Slim or whole, and pinned or over the notes, are written to the settings
when changed and read when the app starts. A person who prefers one layout, on a tablet above all,
otherwise set it again on every launch. The first run is whole and pinned, as before.

**A panel over the notes ends under what it holds, as a card** (2026-12-02). Unpinned, a panel
shorter than the window stops after its last row, its bottom-left corner rounded and its edge and
shadow wrapping under it, and the notes fall on below it; one taller than the window fills it and
scrolls, as before. Its height follows what it holds: the Loop row growing, or a part added, makes
it taller. A click on the notes under it does what it does beside it (picks a note's part, mutes a
drum, names a lane) rather than closing it, so the panel behaves the same on both of its sides. A
full-height panel hid the notes under the empty part of it for nothing: Practice is a third of the
window's height. A pinned panel takes a lane of its own and keeps the full height, as the notes
never fall there.

**Every panel is always beside the notes; there is no pin** (2026-12-13; replaces the pin of the
entries above, and the panel over the notes as a card). The Lanes and Parts panels lose their
**Pin** button, `--panel-over` goes, and the setting is no longer read or written. **Why**: over
the notes, a panel hid what it was changing, which is the point of the Lanes and Parts panels
while a song is set up; the pin added little else, and its button took room in the header, so the
slim Lanes panel was barely narrower than the whole one: it is now a button narrower, 324 points
with a mouse and 390 on a touch screen, still fitting its header's six buttons and name. A phone's sheets (Pocket) still lie over
the notes, as there is no room beside them.

**A button beside the Parts panel's close makes it slim and back; Tab and the Parts tab only open
and close it** (2026-12-02; replaces Tab stepping through whole, slim and closed, below). One key
doing two things was found confusing in use, and a tablet needs a button anyway. The slim panel
is remembered while the panel is closed.

**A hold on the slim panel's role button, or a right-click, turns the part's Solo on and off**
(2026-12-04). Solo is the one switch a player reaches for while a song plays, to hear a hand on
its own, and in the slim panel it sat behind the line the role button opens: two taps to turn on
and two to turn off, on the layout a tablet opens with. The row's own button is where the hand
already is, and it is the row's only button, so the gesture has nowhere else to land. A plain
click still opens and closes the part's line, so nothing is taken away. A long press is half a
second and acts while the finger is still down, as [Show every
part's](#show-every-part-is-a-picture-in-the-title-row-left-of-parts-a-right-click-on-it-or-a-long-press-on-a-touch-screen-shows-the-every-lane-alone)
does, and lifting the finger then clicks nothing. The small pair of headphones beside the part's
light already says a part is soloed, so the press has an answer without the line being opened. The
whole panel's rows keep Solo as a button of its own, where there is room for one, and the roles
there keep their right-click.

**The slim panel keeps the lanes, and each part's controls open on a line under it**
(2026-12-02; amends the entry below). A part's row ends in a **⋯** button that opens a line under
the row with its roles as pictures, its lane chip and Solo; any number of parts can be open, and
they close when another song opens. Trying a part's role is the commonest change once a song is
set up, and the lanes are set alongside it. Shown in place of the name, the controls hid which part
they were for and made the panel wider; under it the name stays, and a tablet has room to tap. The
slim panel is 290 points wide (340 on a touch screen; 270 and 320 until each row gained its chevron, 2026-12-05), its lanes line saying only *Lanes*. The
part's kind picture does not show: tried before the name, it added little and took room from it. The
buttons under the rows (Reset, Views) are as low as a row's own buttons, not
a full touch target: as pictures in a narrow panel, a full target made them look heavy.
A fourth picture leads them (2026-12-03): it opens every part's controls, or closes them all once
all are open, so setting up a song needs no click per part; it shares their line, so the panel
grows no taller.

> The role button is replaced 2026-12-12: the slim Parts panel's row ends in a button drawn as how
> the part sounds (soloed, muted or heard), opening its Solo and Mute ([the Parts panel as the
> configuration](#the-lanes-panel-is-where-a-song-is-played-parts-is-its-configuration)).

**The slim Parts panel's row ends in ⋯, whose list holds Solo and Mute; nothing unfolds**
(2026-12-13; replaces the line under the row, the row's chevron and the header's open-every
button, below and above). With only Solo and Mute left on the line, unfolding a row to reach two
switches cost a row's height each time and shifted every row under it; a list hung from the button
asks for nothing and moves nothing. The **⋯** is lit while the part is soloed and tinted while
muted, so a row still says how the part sounds. Its right-click and long press still turn Solo on
and off. The slim panel is 270 points wide with a mouse, 20 narrower now that no chevron leads
each row, and 340 on a touch screen.

**The slim panel's row carries the lane chip and a button drawn as the part's role, which
opens its controls** (2026-12-05, amended the same day; the button first stepped through the roles
and the name opened the line). The row ends in one button wearing the role's own picture and
color, so the row says at a glance what the part is doing, and a click opens the line under the
name with the four roles as pictures and Solo, as the **⋯** button did; a second click closes it.
Stepping the roles from that button was tried and dropped: the four roles are what the panel is
for, and a button that changed the part at each click, with no way back but three more clicks, was
read as the button that opens the part, which is what it looks like. The name is left to the
cursor, as it is in the whole panel: a click on the row picks the part. The lane chip stays on
the row, at the button's left, since a lane is set in one click without opening anything, and
the name is cut short before them rather than the panel widening. A part soloed is marked with a
small pair of headphones beside its light, so a closed row still says which parts are soloed.
Opening every part at once stays.

**The whole panel leaves the kind picture out on a touch screen** (2026-12-05). The picture tells
the parts apart at a glance under a mouse, but a touch screen's rows carry bigger buttons in a
panel no wider, and the name is what the player reads: on a tablet the room goes to the name. The
slim panel leaves it out on every screen, as it always has.

**The Parts panel opens slim the first time on a tablet or a phone** (2026-12-05). The whole panel
is 400 to 480 points wide, a third of an iPad's screen, and what it adds over the slim panel is the
roles with their words and By channel. The remembered setting is unchanged once the player has
used the width button; only the first run differs, and only on a touch screen.

**Tab steps the Parts panel through three: whole, slim and closed**, as does the Parts tab
(2026-12-02). The slim panel keeps each part's name and Solo, and Reset and Views
as pictures; the roles, the lanes and By channel go. Once a song is set up the roles
are seldom touched, but which part is which and soloing one to hear it are still wanted, in a panel
narrow enough to leave the notes most of the window. The tab steps too, so a tablet reaches it.

**The lanes' shape is set at the top of the Parts panel; By channel is at its foot**
(2026-12-02; the stepper was in the View panel, and is [a grid
picker](display.md#the-lanes-and-the-lanes-a-row-are-set-together-by-picking-a-shape-on-a-grid-picker)
since 2026-12-05). Which lane a part falls on is set in the Parts
panel, so how the lanes stand belongs beside it, above the parts. The lanes'
names stayed in the View panel until 2026-12-05, when the dedicated Lanes panel gave each lane its
own **Rename** button and the per-lane rename rows were removed from the View panel. By channel is
seldom changed once a song is set up, so it moves under Reset and Views, out of the way of the
parts.

> Rotate goes 2026-12-12, with Alt+`]` and Alt+`[`: [lanes keep their letters](#the-lanes-panel-is-where-a-song-is-played-parts-is-its-configuration).

**Rotate is a button under the parts, between Reset and Views, dimmed while there is one lane**
(2026-12-03; it was a row of the View panel). Rotating moves every part, so it is done while
looking at the parts, beside the other buttons that act on all of them; it takes no line of its
own, so the parts are not pushed down. With one lane it stays, dimmed, rather than going: the
buttons beside it would otherwise change width as lanes come and go.

**The Parts panel's header has only its title, Pin and close** (2026-12-02; it also said how
many parts the person plays and on how many lanes). The lanes' count is on the line under it, and
the parts played are lit in their rows, so the sum said nothing the panel did not show.

**Show every part is a picture in the title row, left of Parts** (2026-12-03; amended 2026-12-07
when [All parts became a two-state toggle](display.md#all-parts-toggles-between-the-whole-song-and-the-selected-lanes),
removing the third *Alone* state, the teal tint, and the right-click / long-press gesture; the
button became the two-sided *All parts | Stage* switch on 2026-12-09, see
[the two views](display.md#the-two-views-are-all-parts-and-the-stage-and-all-parts-looks-warm)).
What follows about its place and its words holds for the switch. It is
turned on and off to see the whole song while a song is being set up and while it is played, with
the panel closed as often as open, so it belongs with the buttons that are always there. The
button is plain while off and lit in the accent (border too) while on, with the four-squares
picture. Its words, *All parts*, show beside the picture wherever the title keeps its room, even
where the panel buttons are pictures alone, as on a touch screen, and give way to the picture alone
only where the title would be squeezed (2026-12-07; until then they also went on a touch screen).
It is the one button on the row that is not a panel, so its words are worth the room the panels'
are not.

**Show every part is a picture in the Parts panel's header, left of the timelines button**
(2026-12-03, replaced the same day, above; it was the first of the buttons under the rows, with
its words). It is reached far
more often than Reset or Views: it is turned on to see the whole song and off again while a song
is being set up, many times in a row. Under the rows it sat past every part, so with more parts
than fit it took a scroll to the foot of the list each way. In the header it is always in the same
place, whatever the rows show. It is a picture, the four squares, lit while every part falls, as
the timelines button beside it is lit while they show; the words *Show every part* and *Showing
every part* are gone, the light saying what they said.

**G shows each part's timeline faintly under its name in the Parts panel, the roles staying, and
is remembered** (2026-12-03; replaces the timeline drawn in place of the roles, 2026-12-02, which
brought back the timelines that went with the parts list). The timeline spans the row from where
the name starts to the row's buttons, never under a button, so its bars get about twice the width
they had in the roles' place and the roles no longer disappear while it shows. Its bars are the
part's color mixed toward the row's background, fainter still for a part that is Off, so the
name over them stays easy to read; the line where the song is now is brighter than the bars.
**How far they are mixed is measured, not chosen** (2026-12-03): each bar is the brightest shade
of the part's color that still leaves the contrast WCAG asks for between it and the name's ink, at
the bar for text of an ordinary size. A fixed amount left the pale colors, mint and peach among
them, bright enough to swallow the letters. Every
row's starts and ends at the same place, so the parts' timelines line up. It shows in every layout,
the slim panel's included. **The Lanes panel's part rows show it too, with the same switch**
(2026-12-13): a part's row reads the same on either panel, and where a part plays is as useful
while putting it on a lane. The rows of a card line up with each other; a card's rows are
indented, so they do not line up with the parts on no lane. The compact screen's Lanes sheet
leaves it out, with the rest of the Parts panel.

**The whole Lanes panel is about as wide as the Parts panel** (2026-12-13): 400 points with a
mouse, down from 460, and 480 on a touch screen, as before. The extra room was for the Columns
panel's worded switches, long gone; what sets the width now is the header's seven buttons (six since the pin went), which
the slim panel (360 and 436; 324 and 390 since) already fits, and a lane's name beside its +, I play, Solo and Hide
(380, tried first, cut a name as short as *Right hand*).

Where in the song a part plays is what is looked for while choosing what to play. **On at first**
(2026-12-03): now that it hides nothing it is worth having from the first run. It is saved under a
new key, so a settings file that saved the old one off, when it hid the roles, does not hide it;
`--no-timelines` hides it for a run, `--timelines` shows it. A
button with a picture of the bars, beside the pin, does the same for a tablet, which has no G. The
first take (2026-12-02) put the timeline in the roles' place, as wide as the compact layout's roles,
on the reasoning that a row had room for one or the other; the roles disappearing while it showed
was the cost, and the narrow timeline was hard to read.

> The roles here, and the lane chip's number and blank patch in the two entries after, are
> replaced 2026-12-12: a part's lane chip is its lane's letter badge, or a dim dash on no lane,
> and opens [a list](#a-choice-of-more-than-two-values-opens-a-list) of the lanes ([a lane, or none, and the lane's I play](parts.md#a-part-goes-on-a-lane-or-on-none-and-the-lane-says-who-plays-it)).

**The roles and Solo are pictures, and the role chosen is lit in its own color**
(2026-12-02; replaces the shortened role names *Me*, *Shown*, *Heard* and *Off*, and *S*). A row
of four words beside every part was most of the panel's width and read as a wall of text. The
pictures are a play triangle (*I play*), an eye (*Shown*), a loudspeaker (*Heard*) and a circle
struck through (*Off*); Solo is headphones. The full layout keeps words beside the pictures, one
short verb each so the four fit a row: **Play**, **View**, **Hear** and **Off**;
the compact and dense layouts show the pictures alone. The role chosen is lit so it reads across
the panel at a glance: *I play* in the accent, *Shown* in blue, *Off* in red, and *Heard*, the
usual role of accompaniment, in the gray any choice has; a color each tells apart at a glance the
parts to play, those that guide and those left out. The lane chip shows only the
lane's number, in its color, so it takes the room of one character.

**Every part played has a lane chip, even where the song has a single lane** (2026-12-04;
before, the chip and its room appeared only once a song had two lanes or more). With one lane
a part showed no chip at all, which read as a part belonging to no lane rather than as a lane
not worth naming; and the row changed shape the moment a second lane was added. The chip is how
a part's lane is read, so it reads the same way always. The first lane keeps its own color,
so the chip is a colored 1.

**A part not played has a blank lane chip, and a lane picked from it turns its View on**
(2026-12-07; amends the entry above). Before, a part with *Heard* or *Off* had only the chip's
empty room, so putting it on a lane took two steps: View first, then the chip. The chip is now
on every row, in the full, compact and dense layouts and in the slim panel. For a part not
played it is a plain patch in the roles bar's background, with no color, number or outline: it
marks a place to click, and nothing on it reads as a lane in use. Its picker is the
same as any part's; picking a cell moves the part there and gives it *Shown*, since a lane
means nothing for a part whose notes do not fall. A part already played keeps its role.

**The song list shows each song as a row large enough to tap, with a search field and filters**
(2026-12-02; amends [the song list](#the-song-list-is-one-list-searched-as-you-type)). Each row has
the title, the artist, the length and the number of parts, in a grid that uses the window's width.
Filters above it pick **All**, **Recent**, **Favorites** or one package. Typing still searches at
once on a desktop, and a tap on the field searches on a tablet.

**The song list can also be a table, and remembers which** (2026-12-02). Two buttons at the right of
the filters switch between the grid and a table: a line a song, under a line naming the columns,
with a column each for the title, the artist, the length and the parts, and the star. The grid
suits a few songs looked over at a glance; the table fits more on a screen and lines the
artists and lengths up, which a long catalog is scanned by.

**On a phone the song list gives its room to the songs** (2026-12-14). A phone in portrait left
the table's title a few letters between the length and the parts, and one in landscape showed a
single song under the title row, the search and the filters. So a window as narrow as a phone in
portrait (under 600 points) lays a table's song on two lines, the title the line's whole width over
the artist, the length and the parts, with no line naming the columns; and a window as short as a
phone in landscape (under 480 points) puts the search field in the title row, left of its buttons,
in place of the product's name and the song count, which the footer says too.

**Any part's role can be changed, the last part played's too: the screen then shows no notes**
(2026-12-02, restored 2026-12-03; between the two dates the last part played was kept and a notice
said why). With the roles a row of four buttons, refusing *Heard* or *Off* on the only part that
falls leaves a button that does nothing, and a notice to explain it. An empty screen is what the
player asked for, switch by switch, and one click puts a part back
([with no part played, nothing falls](display.md#with-no-part-played-nothing-falls)). A song still
opens with its busiest part played, and Reset and `0` still play one part. Enter and the part keys
take a part off the screen the same way. (`0` replaced 2026-12-12 by [the keys
follow](parts.md#a-part-goes-on-a-lane-or-on-none-and-the-lane-says-who-plays-it): it takes every
part off its lane, as the song opens.)

**The drum pads keep their clicks: a click mutes a drum, a right-click solos it**
(2026-12-02). The pads are where the drums light, so the eye is already there; a drums row
in the Parts panel would add six tracks of switches to a panel kept to one row a part. Solo stays on
the right button, which a finger lacks: soloing one drum is rare, and Reset clears it.

**Song views are opened from the Parts panel**, its Views button under the rows naming the view put
back, and with V (2026-12-02). A view saves the parts' setup, so it sits where the parts are set
up, not in View with the display's switches. The views folder, chosen once, is in Settings.

> Since 2026-12-05 the Views button is in the Lanes panel's header, not under the Parts panel's
> rows: [the decision](display.md#the-places-parts-fall-on-are-lanes-a-piano-roll-is-what-one-shows).
> Rotate stands beside Reset, where Views was.

**The lyrics stay a row of their own over the notes** (2026-12-02). Drawn over the top of the lanes,
the words would cover the notes arriving and be hard to read across their colors; the row costs a
little of the notes' height only when the song has lyrics and they are on.

## No setting is experimental: each is in its panel's own groups

**The Experimental heading at the foot of the View panel is gone; what it held is in the View
panel's groups as any other setting is** (2026-12-03; replaces the Experimental group of
[the Settings list](#the-settings-list-holds-what-is-changed-less-often)). The chords over the
lyrics sit beside the lyrics, as before; the chords on the lanes, the last chord in their
corner, the beat lines and the chord played on a MIDI instrument (with its split) are a group of
their own, after the colors and drum tracks and before the lanes' names, since they are drawn on
the lanes and the keys. Each keeps its default (off), its key and its command-line option.

- **Why**: they had been used long enough to be kept as they are. A heading that said *still being
  tried* told the person to distrust settings that are now meant to stay, and put them apart from
  the settings they belong with.
- **A setting being tried from now on** goes where it belongs from the start, its decision saying
  what is not settled, rather than under a heading of its own.

> Where each setting sits was replaced 2026-12-06 by [the sections](#the-view-and-settings-panels-are-in-foldable-sections).

## The View and Settings panels are in foldable sections

**Every group of the View and Settings panels is a section with a heading, its name and a line
saying what it holds, folded away and opened again with a click on the heading; which are folded
is remembered** (2026-12-06). The View panel had grown to some thirty rows in three groups, the
last a mix of chords, guide lines, the grid, the seek bar's timeline and the player's keyboard,
and nothing said what a group was about. Headings say where to look, and folding lets a person
keep only the sections they change in view.

- **The sections.** View: *Lyrics* (show them, two lines, chords over them); *Falling notes*
  (names, repeated names, color by, softer colors, strength, darken struck notes); *Chords* (on
  the lanes, the last chord in the corner, chord keys in note colors, the slash chord bass, the
  chord you play and its split); *Keyboard* (fit to what is playing, your own keyboard and its
  size); *Lanes and grid* (the hit line, beat lines, all parts as a grid, the grid at full speed,
  the drum pads always, the timeline under the seek bar). Settings: *Sound* (the bank, the note
  timing); *MIDI out* (the device, the volume sent, fewer messages); *MIDI in* (the device, the
  channels heard, thru, Bluetooth pairing); *Language* (the language, the instrument names);
  *General* (the screen kept on, the views folder, the Package Builder's control). A section with
  nothing to show on a device, as MIDI without the `midi` feature, is left out. The Practice panel
  keeps its short groups without headings: speed, transpose and wait mode with its choices; the
  hit line and darken struck notes (2026-12-15, the View panel's own, shown here too); the
  clicks; the loop; last, the aids to reading the notes (2026-12-17, the View panel's own too:
  note names, on the staff and on the neck, the staff's notes in note colors and its note values).
  A learner turns the names and colors off one by one as they learn to read without them, while
  practicing, so they are where the practicing is; they come last because they change less often
  than the rest, which a short window must still show whole. Folding them would hide aids used
  while playing.
- **All open at first**, so nothing a person knew where to find is hidden by the change. The
  button beside Close folds every section of the panel while all are open, and opens them all
  while any is folded, as the Lanes panel's does for its lanes. The folded sections are kept in
  `settings.json` by name; a name a later build drops is ignored.
- **A row that means something only with another on shows only then**: the repeated names with
  the note names, the last chord with chords on the lanes (it is drawn nowhere else), the split
  with the chord played, the size with the player's keyboard. A switch that does nothing reads as
  broken.
- **The rows were renamed where the name did not say what they do**, each with a line under it
  where one helps, and no key named in that line (a touch screen has no keys): *Two lines above
  the notes*, *Fit to what is playing*, *Color by*, *Darken struck notes*, *Slash chord bass*,
  *Last chord in the corner*, *Grid at full speed*, *Drum pads always*, *Show your keyboard*,
  *Volume sent*, *Fewer messages* (was *Thin*), and *Package Builder control* (was *Playing from
  outside*, which did not say who plays). MIDI out's and in's own rows are *Device*, under their
  section's name. Every key, command-line option and `settings.json` key is unchanged.

## The screen stays on while a song plays

**The app keeps the screen from sleeping only while a song plays, and pauses the song when a
tablet or a phone leaves the app** (2026-12-02). A player's hands are on the instrument, not the
screen, so a screen that dims mid-song is in the way; a paused song or the song list is left alone
as any other app, so a forgotten tablet still sleeps. Until then SDL kept the screen on the whole
time the app ran. A song playing on unseen, with the app behind another or the device locked,
is never what was meant: the player comes back to it paused where it was.

**On a tablet or a phone, Settings chooses when the screen is kept on: never, while a song plays,
or always** (2026-12-02). While a song plays is the default, as above; the choice is remembered. A
device sleeps after a minute or two untouched, so a player who reads a passage, sets up parts or
practices with the song paused loses the screen in the middle of it: Always is for them. Never
leaves the device's own sleep in charge, for one whose battery matters more. A computer has no
choice: its sleep timeout is long and set by the person.

## A tablet or a phone shows its battery at the bottom right

**On a tablet or a phone, the battery shows at the bottom right: the song screen's bottom bar and
the song list's footer** (2026-12-05). The app hides the system's status bar, which would lie over
the title row, so the device's own battery is not seen while the app is open. A player who
practices for an hour wants to know before the device dies. It is always shown, not only when low,
as the status bar does. It says the level in percent, is green with a bolt while plugged in, and red
at 20% or less. A computer shows none: its own battery stays in view.

**On an Android tablet the full app hides the navigation bar as well as the status bar**
(2026-12-07): Android draws an app under both unless its window is full screen, and the song screen,
laid out for a window with nothing over it as on an iPad, lost its title row and its bottom bar under
them. A swipe in from an edge shows them for a moment, as in any full-screen Android app.

**On iOS and Android, swipes from the top or bottom edge go to the system rather than scrolling the
app** (2026-12-13). SDL defaults borderless iOS windows to `preferredScreenEdgesDeferringSystemGestures
= UIRectEdgeAll`, which gave the first swipe to the app and made opening the app switcher or Control
Center take two swipes; setting `SDL_IOS_HIDE_HOME_INDICATOR=1` auto-hides the home indicator while
returning `UIRectEdgeNone` (and keeping the status bar hidden), so a single swipe reaches iOS. On
both iOS and Android, a touch starting outside the top/bottom safe area or within 16 points of
the top or bottom edge scrolls, drags and flings nothing, and `FingerCanceled`, `FocusLost` and
`AppWillEnterBackground` cancel any active touch or fling so OS-taken gestures never scroll or
fling the screen.

- **A touch by the edge still taps** (2026-12-14): lifted where it came down, it clicks; moved, it
  is the system's swipe and clicks nothing. Ignored outright, it took the lower part of Play and
  Pause and the top of the title row's buttons with it on an iPad, whose layout runs to the
  window's edges, and a song took several taps to pause.
- **A touch the system takes is no tap** (2026-12-14): the finger's cancel ends the press with no
  click and no fling.
- **A tap follows one finger, and a phantom finger is nothing** (2026-12-14): a noisy screen (an
  iPad charging on a cable) reports short phantom fingers beside the real one, which moved taps to
  another button (speed down opened Parts) and lost others. A finger leads the press once it has
  stayed 40 ms, longer than any phantom seen (25 ms) and shorter than any real tap (70 ms); one
  that lifts sooner while another finger is down is ignored, and the next finger leads. Only the
  leading finger moves, lifts or cancels the press. A quick tap alone on the screen still taps;
  a press begins 40 ms after the finger lands, too short to notice.

## Songs are picked in the app's own window

**The song list and the parts list are in the app window, used with the keyboard and the mouse**
(2026-11-30). KaraokeMachine's screen is a television watched from a sofa, driven by a phone; a
practice screen sits in front of the player, who has a keyboard and a mouse at hand.

The main window also takes more interaction than KaraokeMachine's: play and pause, seeking, and the
parts' switches.

## There is no phone remote

*Reversed for a screen across the room by [the admin
page](#an-admin-page-on-the-home-network-sets-up-everything-but-the-notes) (2026-12-13): a
phone's, a tablet's or a computer's browser picks, plays and pauses a song and sets up everything
but the notes. What still holds is the reasoning below for a screen within reach: nothing on the
app's own screen gives way to the page, and the page is not needed to practice. Since 2026-12-14
[the app is its own remote](#the-app-is-its-own-remote-the-same-screen-with-no-notes), the page
staying for a device without the app.*

**PianoMachine is driven in its own window, and a phone remote is not part of the product**
(2026-12-03). KaraokeMachine's remote earns its place because its screen is across the room: a
singer picks the next song without getting up. A practice screen is a hand's reach away, and the
player's hands are already on the instrument in front of it, so a second screen to reach for is a
detour rather than a shortcut. Using a remote is what settled it: nothing it did was easier than
doing the same thing in the window.

What follows from it:

- **`pm-api` is not a first step toward a remote.** It was the loopback API the Package Builder's
  ▶ uses; since 2026-12-13 it is [an API on the home
  network](#the-app-has-an-api-on-the-home-network-on-every-platform), for moving songs, favorites
  and views to a device with no other way in, a television above all. *Since [the admin
  page](#an-admin-page-on-the-home-network-sets-up-everything-but-the-notes), later the same day,
  it also plays, pauses and picks a song, and sets the song up.*
- **Song views were not exposed over the API**, since the remote was the reason to (2026-12-03).
  A television, which cannot read a QR code, is now the reason: the open song's views go out and
  come in over [the API](#the-app-has-an-api-on-the-home-network-on-every-platform) (2026-12-13).

## The song list is one list, searched as you type

**The app opens on one list of every song, sorted by title; typing filters it by title or artist,
ignoring case and accents** (2026-11-30). The arrows, Page Up/Down and the mouse wheel move;
Enter or a click opens a song; Esc from a song goes back to the list ([Shift+Esc since
2026-12-09](#esc-closes-a-panel-shiftesc-leaves-the-song)), and Esc in the list clears the
search, then quits. It is the fastest way to a song by keyboard. A file dropped on the window still
plays on its own.

**On a tablet the search is typed after a tap on the search box** (2026-12-02). Typing turns on
the on-screen keyboard, which covers half of a landscape iPad, so the app asks for typed text only
while the search box has been tapped or a name (a lane's or a view's) is being typed; leaving the
list puts the keyboard away. A desktop keeps typing at once, as above.

**Filters narrow the one list: All, Recent, Favorites, and one per package** (2026-12-02). The
search still applies under each, and the list is still sorted by title, except Recent, which is
most recent first. The songs lie in as many lanes as the window has room for, each with its
length and how many parts it has, so the list reads at a glance on a tablet as on a desktop. The
arrows move through them; Ctrl+Left and Ctrl+Right step the filters, as typing takes the letters.

**A language chip after the filters shows only the songs in one language, and is remembered**
(2026-12-03). Its list names each language the songs are in, in the app's language, with how many
songs, the most songs first, under *Every language*; Ctrl+Up and Ctrl+Down step through it as
Ctrl+Left and Ctrl+Right step the filters. The language narrows whichever filter is on rather than
being one more filter beside them, so *Favorites in Portuguese* is one choice away. A tag counts
by its language alone (`pt-BR` is Portuguese), since a player chooses songs by the words they can
read, not by the region. It is remembered because a player who reads one language wants that list
every time the app starts; a language no song is in any more reads as every language, so a
package taken away cannot leave the list empty. A song with no language set shows only under
*Every language*, and the chip is left out until some song has one.

**Filter chips take at most two lines: past that the packages are one chip, then the favorites
folders, each opening a list** (2026-12-07). On a phone in portrait a chip each for five packages,
the language and the favorites wrapped onto six lines and left room for two songs, found in Pocket
on an Android phone; a desktop with many packages had the same problem, only later. The song list
is for the songs, so the chips get two lines, and what does not fit gives up its chips in this
order: the packages first, as they grow with what is installed and are picked less often than a
folder the person made, then the favorites folders. Each collapsed group is one chip (**Packages**,
**Favorites** with its star) that opens a list to pick from, as the language chip does, and says
the name of the one chosen, lit, so the filter on is still read at a glance. A group of one keeps
its own chip, since collapsing it saves nothing. Ctrl+Left and Ctrl+Right still step through every
filter, collapsed or not. A chip row that scrolls sideways was the other way: it keeps one line,
but hides chips past the edge with nothing saying they are there, and needs a drag that the
song list's other gestures would have to share.

**Open a file in the song list's title row (Ctrl+O) picks a MIDI or KAR file with the system's
dialog, and shows its two scores before it opens** (2026-12-04). Dropping a file needs a file
manager open beside the app; the dialog does not. Picking a file is usually choosing among many in
a folder of downloads, so the playing-along and singing-along scores come first, worked out with the
parts it opens with ([the suggested ones](parts.md#a-loose-file-opens-with-the-builders-suggested-parts))
and no curator's rating, and
the song opens only on *Open it*; *Choose another file* goes back to the dialog. A file dropped on
the window or given on the command line still opens at once, as the person already chose it. The
dialog starts in the folder of the file picked last, which is remembered. Not on iOS or Android,
where a file is opened from the Files app.

**Folder in the song list's title row (Ctrl+Shift+O) reads a whole folder of loose MIDI and KAR
files, and the folder read last is opened again the next run** (2026-12-04). Most people who
already have songs have them as loose files in a folder, not as packages; opening them one file at
a time with *Open a file* is no way to play from a collection of hundreds. The folder joins the
catalog as a package of its own: its songs search, sort, star and open like any other, under *All*
and under a folder chip of their own, beside the packages' chips. Each song is titled by its file
name without the extension, and the folders under the chosen one are read too, since collections
are usually filed by artist.

*Folder* opens a list rather than the folder dialog at once, because reopening a folder read before
is the common move and a dialog each time is a folder to find again: the list offers *Choose a
folder…*, then the folders read before, most recent first (at most ten, in `Settings::song_folders`),
then *Close the folder*. The folder open is the first of that list, which is what the next run
opens, so a person who plays from one collection finds it there every time without doing anything;
closing it moves it down the list rather than forgetting it. `--song-folder DIR` reads a folder for
one run without remembering it, for trials and screenshots. Only the file names are read when a
folder opens, so a folder of thousands opens at once; what each song is worth is found afterwards,
with the check of whether it plays.

**Install in the song list's title row (Ctrl+I) adds packages chosen with the system's file
dialog, on every platform; on the iPad it is the system's document picker** (2026-12-05). A package
otherwise reaches the app only by a drop, a double-click, or a copy into a folder the person has to
find; one button does it from where songs are chosen. Several files can be chosen at once, and each
is added as a dropped package is ([Opening a package adds it](distribution.md#opening-a-package-adds-it)).
SDL has no file dialog on iOS, so the iPad shows `UIDocumentPickerViewController`, as
KaraokeMachine's iPad app does: it reaches every file provider the device has (On My iPad, iCloud
Drive, and Google Drive, Dropbox or OneDrive once their apps are installed), and gives the app a
copy of each file, since a provider may grant access to the original only while it is held open. On
a computer the dialog starts in the downloads folder, where a package usually arrives.

**The song list shows each song's two scores** (2026-12-04): how well it suits playing along and
how well its words serve singing along, 0 to 10, as *Open a file* shows them for one file. A
collection is mostly files nobody curated, and the scores are how a person tells a full
arrangement from a thin one without opening each. A package's songs show what its curator scored
them; a loose file is scored in the background, by the same pass that finds whether it plays,
with the parts it would open with. A score not yet known is simply left out of the line rather
than drawn as a blank.

**F10 opens the packages folder in the system's file manager** (2026-12-02), on the song list and
the song screen, as KaraokeMachine's F10 does: the quickest way to put a package there or take one
out. It is made first if it is not there yet. Not on iOS or Android, which have nothing that shows
a folder; the iPad's packages are in the Files app.

**F11 opens the admin page in the system's browser** (2026-12-14), on the song list and the song
screen, as KaraokeMachine's F11 opens its remote: the address card answers someone holding a phone,
and nothing answered someone sitting at the computer, who would read the address off the screen
and type it into a browser on the same machine. It opens the loopback address, which the listener
answers on either reach and where the page asks no code. With Playing from outside off there is no
page, and F11 says so on the failure line rather than turning the API on: who listens stays the
person's choice in Settings. The keys sheet names **Ctrl+F11** on macOS, whose window server takes a
bare F11 for Show Desktop; both open it everywhere. Not on iOS or Android, where a browser would
cover the app on the one screen it has. F11 is full screen in many programs, but this app has no
full-screen key, and F11 was never bound.

**The empty song list never shows a folder's path** (2026-12-13). On a computer it says to click
Install or drop a package, MIDI or KAR file on the window, which put a package in the packages
folder themselves ([Opening a package adds it](distribution.md#opening-a-package-adds-it)). A raw
path, deep in the data folder and with mixed separators on Windows, told the person where to copy
by hand and was the hardest of the ways in; F10 still opens the folder for whoever wants it.

**The song list scrolls by the pixel, as KaraokeMachine's does** (2026-12-15). A finger's drag, its
fling, a trackpad and the scroll bar move the songs as far as they move, so a line can be partly
out of view at the top and the next partly in at the bottom; a mouse wheel's step is still a line,
and the arrows and Page Up and Down still bring the selected song's whole line into view. Until
then the view moved a line at a time: the boxes stayed put and their words changed under the
finger, which read as a jump rather than a scroll, and a trackpad's share of a step moved nothing.
The selection stays on a line wholly in view. The remote's list of another app's songs still moves
a line at a time, as it asks for them a page at a time.

## Recent and Favorites are kept on each device, and shared by the app and Pocket

*Since [Pocket was retired](foundations.md#one-app-on-every-device-the-screen-chooses-the-orientations-and-pocket-is-retired) (2026-12-12) there is one app: the file and the rest hold, and two copies of the app open at once on a computer still share it.*

**The songs opened last and the songs starred are kept on each computer or tablet, and do not
follow the song views' folder** (2026-12-02; in `settings.json` until 2026-12-06, when they moved
to a file the two apps share, below). Each is kept by the song's content hash, so a song keeps its
star when its package is rebuilt or copied elsewhere.

- **Settings, not the views folder**, because they are a person's habits on that device, like the
  other remembered switches, and need nothing set up. The views folder is for what is worth
  sharing between devices and is chosen on purpose. (They are no longer in the settings file
  itself but beside it, in the same folder; the reasoning stands.)
- **A star, on the row and in the title row**, with Ctrl+D, is the one way to make a favorite.
  Under Favorites a song unstarred stays in view until the list changes, so a slip is undone where
  it happened.
- **Recent keeps the last 50 songs opened** from the list; a file opened on its own is not kept,
  as it has no place in the list to go back to.

**Favorites are folders, one level deep: a favorite is a named folder a song is in, and a song
can be in as many as you like** (2026-12-03; amends the star above). One list of every song
starred grows past use; dividing it by naming more folders (*Bach*, *To learn*, *Recital*) is
KaraokeMachine's remote's answer, and the same reasons hold here: a folder inside a folder would
have to filter its whole subtree, and the grouping is readable in the name at no cost.

- **Each folder is a filter**, a chip with a star in the order the folders were made, replacing
  the one Favorites chip. **The folders come last, after the packages and a thin rule**, so the
  fixed filters and the packages keep their places as folders are made, and the person's own
  lists read as a group of their own. The Language chip, which narrows any filter, stays with
  the fixed filters, before the rule. Ctrl+Left and Ctrl+Right step through the filter chips in
  that order.
- **The star asks which folder**: it opens a list of the folders, each marked when the song is in
  it, with *New folder* at the bottom; picking one puts the song in it or takes it out, and
  closes the list. Ctrl+D does the same for the song selected or open. **Under a folder's filter
  the list opens on that folder**, so unstarring where a song is shown takes the star and one
  pick, and the song still stays in view until the list changes. (Until 2026-12-09 the star
  toggled that folder at once there, with no list; that hid the list's other lines, *New
  folder*, the files and the QR code, behind the filter, and a person with one folder viewing it
  found no way to reach them. One more click to unstar is the smaller cost.)
- **A folder is renamed (F2) and deleted (Delete twice)** from its own list (from the star's
  until 2026-12-09; see a folder's list, below).
  Deleting one takes its songs out of it, and nothing else. There is always one folder: the last cannot be deleted, and a
  device with none starts with *Favorites*, holding the songs starred before folders came.
- **A song is starred on its row and in the title row while it is in any folder.**

**The favorites are exported to a file and imported from one, from the same list, and importing
only adds** (2026-12-03; from a folder's own list since 2026-12-09, below). A device's favorites exist nowhere else, so they must be able to leave
it, as KaraokeMachine's remote's do; a file is enough for now, with no sync and no QR code. The
file is KaraokeMachine's shape (a JSON document naming its kind and format, each song by its
content hash with its title and artist for a person reading it). **Importing never replaces**: a
folder of the same name, case aside, gets the songs it lacks, any other folder is added, and
nothing here is taken out or renamed, so importing a file twice, or one from another device,
cannot lose a song. A song whose package is not on the device is kept, and shows once it is.

**Each favorites folder has a list of its own, opened from its chip, and only there is anything
done to a folder; a song's star is only about the song** (2026-12-09; amends the star's list
above, which also held export, import, the QR code, renaming and deleting). Folder actions under
a song's star were not where the person looked for them: exporting a folder is not something done
to a song.

- **The star's list holds the folders, to put the song in or take it out, and New folder**, and
  nothing else. Its hint no longer offers F2 or Delete.
- **A folder's list opens from its chip**: a **⋯** at the end of the chip of the folder shown,
  inside it (the rest of the chip still picks the filter), a right-click on any folder chip, a
  long press on a touch screen, and the menu key or Shift+F10 for the folder shown. The one
  **Favorites** chip a crowded phone shows has the ⋯ too while it names a folder. The ⋯ widens
  the chip, so **whether the folders fold into one chip is decided as if any of them were
  shown**: choosing a folder never folds or unfolds the chips under the finger.
- **Its lines**: *Show as a QR code*; *Scan a QR code into this folder…* (the app on a computer,
  which has a camera to read with); *Export this folder to a file…* (a favorites file of it
  alone, named for it); *Import a file into this folder…* (every song of the file goes into it,
  whatever folders it had, only adding); then *Rename* and *Delete*; then, last, *Export all
  folders to a file…* and *Import folders from a file…*, the backup, unchanged. The backup is in
  every folder's list, so it is one right-click from any folder chip, and there is no other
  place left for it.
- **A code scanned from a folder's list goes into that folder without asking**: the person chose
  it already. A code opened as a link on an iPad, or scanned from the Views list, still asks
  which folder.

**On a computer, Recent and the favorites folders are one set for both apps, kept in
`song-lists.json` beside their settings files; on an iPhone or an iPad each app's container keeps
its own** (2026-12-06; amends "kept in `settings.json`" above, and [Pocket's own Recent and
Favorites](#pocket-keeps-its-own-settings-and-shares-the-songs-banks-recent-and-favorites)). A
person starring a song expects it starred in both apps, and a song opened in Pocket expects to be
first in the app's Recent: they are one person's lists of songs, and the songs themselves are
already shared. The other settings stay each app's own.

- **A file of their own, not a shared settings file**, because each app writes its whole settings
  file from what it read at the start, and two apps on one file would undo each other's changes.
  The lists are small and change one song at a time, so they can be kept differently.
- **One change at a time, on a fresh read.** Every change (a song opened, a song put in a folder or
  taken out, a folder made, renamed or deleted, an import) reads the file again, makes that one
  change by song and folder name, and writes the file through a temporary file and a rename,
  holding a lock beside it (`song-lists.json.lock`) for that moment. Neither app writes from a
  copy it read earlier, so two apps open at once never undo each other's changes.
- **Each app reads the other's changes when it looks.** When the song list is shown and when the
  window gains focus, an app reads the file again and takes it if it differs from what it last read or wrote (2026-12-06: not
  by its modified time, which can miss a change made within the same tick): a
  song starred in Pocket shows starred in the app without starting it again.
- **Moved over once, and merged.** At its first start with this, each app moves the lists its
  settings file held into `song-lists.json` and takes them out of the settings file: into a new
  file when there is none, else merged into the one the other app made. Folders of the same name,
  case aside, are united with no song twice, and other folders are added after; this app's Recent
  comes first, then the other's songs not in it, to 50. A `song-lists.json` that does not read is
  kept as `song-lists.json.bad`, and the app goes on with none.
- **A screenshot reads the lists and writes nothing**, as it reads the songs.
- **Export and import are unchanged**: they still move the favorites between devices, and an
  import adds to the shared file.

**There is one first folder, whichever languages made it** (2026-12-07). Builds before the unnamed first
folder named it in the language of the day, so the app in English and Pocket in Portuguese each
made one, and merging them kept both: *Favoritas* became the first folder, said "Favorites" in
English, beside a folder named *Favorites*, two chips of one name. Every folder named as the first
folder is in any language, in lists written before this, is now that one folder, its songs the
union of theirs. A person who named a folder *Favorites* on purpose beside the first one loses the
second chip but no song, which is better than every person upgrading seeing the name twice; a
folder they name so from now on stays theirs.

## A favorites folder or a song's views go to another device by QR code

**A favorites folder's list shows it as a QR code, and a song's Views list shows its views as one;
the other device's camera reads it and opens it in PianoMachine, which only adds**
(2026-12-09; amends "no QR code" in [the favorites](#recent-and-favorites-are-kept-on-each-device-and-shared-by-the-app-and-pocket)).
Moving a few songs' favorites or one song's views from a computer to an iPad by file took a cloud
drive or a cable for something seen on one screen and wanted on the other. A QR code needs neither
a network nor a pairing, as KaraokeMachine's favorites show.

- **The code holds a link, `pianomachine://f/…` or `pianomachine://v/…`, of digits.** The system's
  camera offers to open a link, so the iPad needs no scanner of its own; the app is opened with it
  as with a file. Digits are QR's densest text (10 bits for 3), so the bytes are written as digits,
  with a check of two.
- **A folder carries the first 8 bytes of each song's content hash**, not the whole hash: a hash
  does not compress, and 8 bytes still tell apart far more songs than a person has. A code holds
  about 350 songs; a bigger folder says so rather than send part of it. Songs that are not in a
  package (no hash) are left out, and the code says how many.
- **A song's views are compressed** (deflate of their JSON), which makes them three to six times
  smaller, with the song's whole hash.
- **Receiving only adds or replaces.** A folder's songs go into the folder chosen and it gains
  the songs it lacks, as an imported file does; songs not on this device are counted, not kept. A
  song's views replace the views here of the same name, the others are added, and views only here
  stay, without asking. Nothing on the receiving device is taken away, so scanning a code twice,
  or an old one, loses nothing.
- **A folder received asks which folder its songs go into** (2026-12-09; until then it went into
  the folder of its name without asking): the favorites list asks, with the folder of its name
  (case aside; the first folder for the first folder) chosen, or a new folder of its name first
  when there is none, so Enter keeps the old rule. People name folders differently on each
  device, and a phone's "Learning" may be a computer's "Practice". Esc adds nothing. The same on
  every device that receives.
- **The app on an iPhone, an iPad or an Android device receives them; Pocket shows a folder's
  code but does not receive**: only the app claims the link, so the camera has one app to offer,
  and Pocket shares the app's favorites on a computer anyway. Android receives them since
  2026-12-14, when its camera said no app was registered for the link: its manifest now claims
  the scheme.
- **On a computer the app reads them with its own camera** (2026-12-09): **Scan a QR code with the
  camera…** ends the Views list, and shows the camera's picture, mirrored,
  until a code of the app's reads whole; it is received as an opened link is. A computer has no
  camera app that opens links, and claiming the link instead meant an installer's registry entry
  and a second copy of the app handing its link to the running one, judged too complicated
  ([the research](../research/desktop-share-links.md)). **ZXing's decoder (`rxing`) reads the
  frames**, as `rqrr` missed most codes a webcam sees; a webcam reads codes of a hundred songs off
  a phone at once. Pocket does not scan, as it does not receive. **A song's star does not offer
  it**: folder actions under a song's star are not where people look for them. **A folder's own
  list does** (2026-12-09, [a folder's list](#recent-and-favorites-are-kept-on-each-device-and-shared-by-the-app-and-pocket)),
  and its songs go straight into that folder; the Views list keeps its Scan, for a song's views,
  and a folder's code read there asks which folder.

## The keys for parts

*The keys follow [a lane, or none, and the lane's I play](parts.md#a-part-goes-on-a-lane-or-on-none-and-the-lane-says-who-plays-it) (2026-12-12): a part's number, or Enter on the cursor's part, puts it on a lane or takes it off; Shift and Ctrl with it are its own Mute and Solo; Alt moves it to the next lane of notes, and Alt+Shift puts it alone on a new lane; `0` takes every part off its lane, and Alt+`0` does nothing. The right-clicks on roles and lane chips go with [the roles](#one-layout-for-the-mouse-and-for-touch), and Alt+`]` and Alt+`[` with [Rotate](#the-lanes-panel-is-where-a-song-is-played-parts-is-its-configuration). Lanes get no keys of their own.*

**A number key, or a click on a part's name or Play box, toggles play; Shift with the number, or a
click on its Mute box, toggles mute; `0` plays none and Shift+`0` unmutes all** (milestone 2,
2026-11-30; the clicks replaced 2026-12-02 by [the layout](#one-layout-for-the-mouse-and-for-touch): a part's role buttons set play and mute, and a click on its row
picks it).

**The mouse-button entries below, on the Play, Mute, Solo and Roll boxes, the Play heading, the
part's name and the timelines, are replaced 2026-12-02 by [the layout](#one-layout-for-the-mouse-and-for-touch)**: the Parts panel's role buttons, Solo button and lane
chip take one click each, the same on every mouse button and with a finger. Their keys still work.

**Every part, past 9 too, is reached with a cursor in the parts list: Page Up and Page Down move it
a part at a time, Enter toggles play and Shift+Enter mute** (2026-11-30). The number keys stay the
quick way to the first nine. A cursor reaches any number of parts with keys every keyboard has, on
every layout, and Enter and Shift+Enter mirror a number and Shift with it; function keys would have
stopped at 21 parts and are taken by the system on many laptops. The cursor appears, on the first
part, at the first Page Up or Down, and shows the list if Tab had hidden it. Up and Down were taken
by the transpose.

**Ctrl with a number, Ctrl+Enter on the cursor's part, or a click on its Solo box, toggles solo;
Ctrl+`0` unsolos all** (2026-12-01). Ctrl takes the place Shift has for mute, so the three switches
are one key with three modifiers, and a third column of boxes sits beside Play and Mute.

**A middle-click on a part's Solo box toggles solo and sets play to match: soloed and played, or
neither** (2026-12-01; a right-click until 2026-12-02). Picking the part to practice and hearing it alone go together, so one click
does both, and the same click undoes both; a left-click still toggles solo alone.

**A middle-click on a part's Play box toggles play and sets mute to match: played and muted, or
neither** (2026-12-01; a right-click until 2026-12-02). Taking a part over on one's own instrument usually means not hearing the
song's copy of it too, so one click does both, and the same click undoes both; a left-click still
toggles play alone. On the only part played, which cannot be unchecked, the right-click toggles
mute alone and keeps the part played (2026-12-01): refusing it with a notice left no way to mute
the one part being played from its own box, which is exactly what taking it over needs.

**The Play, Mute and Solo boxes take the three mouse buttons alike** (2026-12-02; moves the two
entries above to the middle button). A left-click toggles the box alone. A right-click checks the
box and unchecks it on every other part: only this part muted, only this part soloed; for Play,
only the other parts on the same lane, as the parts kept on other lanes are accompaniment set up on
purpose. A middle-click sets a second switch with the first: on Play or Mute, play and mute
together (muting from the Mute box plays the part, unmuting stops it), on Solo, solo and play.
Each button had meant something different on each box, so a click could not be guessed from the
one beside it; now each button means one thing across the row. On the only part played, which
cannot be unchecked, the middle-click toggles the other switch alone.

**The Play box is also the lane box: it shows the lane a part falls on, and there is no
Roll lane** (2026-12-02; until then a Roll box of its own sat after Solo). Since only played
parts fall, a part's lane matters only once it is played, and the Roll box, darkened for parts not
on the screen, had come to say the same as the Play box beside it. One box now says both:

- **Played, it is filled**: with its lane's color and number when there are several lanes, as the
  Roll box was; with one lane, checked as the other switches are (in the Play all mode's color
  while that is on). This replaces the single lane's quiet unfilled box below: the box is now a
  switch, so looking lit is right.
- **Not played, it is empty**, its lane's number still written in the lane's color with several
  lanes, so a part set up on a lane keeps it while it is off; the part in focus while none is
  played, whose notes fall all the same, is filled darkly.
- **The three mouse buttons keep their meaning across the row**: a click toggles play and keeps the
  lane, a right-click plays only this part on its lane, a middle-click plays and mutes. **Shift+click
  moves the part to the next lane, Shift+right-click puts it alone on a new lane and plays it, and
  the wheel over the box steps the lane**; the Alt keys are unchanged. Left-click does not cycle
  through "off, lane 1, lane 2…": turning a part on lane 3 off and on again would take a lap of
  every lane, longer at each lane added, and would lose the lane it was set up on.
- The column keeps the play triangle as its heading and stays first; its word says Shift+click
  moves the lane.

The entries below on the Roll box, its colors, its darkening and its middle- and right-clicks are
kept for their reasoning; where they name the Roll box, read the Play box with the clicks above.

**A part's Roll box shows the number of the lane it falls on; a click on it, the mouse wheel
over it, Alt with the part's number or Alt+Enter on the cursor moves it to the next lane there is,
from the last back to the first** (2026-12-01, replaced 2026-12-02 by the Play box above; see [the lanes](display.md#busy-parts-can-fall-on-lanes-of-their-own)).
One box that cycles keeps the list as narrow with any number of lanes as it was with two; a lane
per lane would have widened it at every lane. The wheel goes up to the next lane and down to the
one before. The first lane's number is dim, so the usual case stays quiet. **Moving a part does not
play it, and the box is never lit** (2026-12-01): it says where the part falls once played and is
not a switch, so it is drawn as an unchecked box with the number, where past the first lane it had
been filled green like a checked box.

**With more than one lane, each lane has a fixed color of its own, by its number: its number chip
over the lane and the Roll box of every part on it are filled with it; with one lane the box stays
unfilled** (2026-12-01). The numbers alone made a part's lane slow to match to the lane on screen;
a color is matched at a glance. The colors go by the lane's number, never by how many lanes there
are, so lane 2 keeps its color as lanes come and go. A single lane has nothing to be told from, so
it keeps the quiet unfilled box; the filled box is not a lit switch, as only several lanes fill it.

**A part whose notes are not on the screen has its Roll box's color darkened** (2026-12-02): not
played while others are, or out of focus while none is. The bright boxes then pick out the parts
falling now, and the dark ones still say which lane the rest would fall on.

**With more than one lane, the kind pictures of the melodic parts played on a lane follow its
number at its top** (2026-12-01). Which parts a lane holds could only be read from the parts list,
one Roll box at a time; over the lane it is read where the notes fall. Drum parts are left out, their notes
falling nowhere on a lane of keys. Pictures that do not fit in a narrow
lane's width are left out rather than spilling onto the next lane.

**Only the parts played show their pictures over a lane** (2026-12-01, replacing every part
shown and the unplayed ones dimmed; until 2026-12-03 every part showed dimmed while none was
played). With a song's dozen parts spread over the lanes, the dimmed pictures of parts not
played crowded out the few whose notes are falling, which are the ones the label is read for. With
no part played nothing falls, so a lane shows no picture either: the label says what is on the
screen, not what could be.

**A click on a part's picture over a lane, or over a box of the grid, selects the part**
(2026-12-04), as a click on its notes does: the Parts panel opens on its row. The pictures say
which parts fall there, so they are where the eye goes to pick one, and unlike the notes they stay
put. The rest of the label still names the lane.

**A right-click on a part's picture over a lane, or over a box of the grid, solos the part, or
unsolos it** (2026-12-04), as its Solo button in the Parts panel does. The picture is where the eye
finds the part on the screen, so hearing it alone from there saves opening the panel and finding
its row; a right-click on a drum pad solos its track the same way.

**A click in a box of the grid off its notes selects the box's next part** (2026-12-04), round to
the first after the last, or its first when the selected part is in another box. The notes fall
and are thin, so stepping through a box's parts by clicking anywhere in it is easier than catching
one; a click on a note still picks that note's part.

**A click anywhere in a lane does the same, for the parts falling on it** (2026-12-04): the
every lane, and each of the player's own. The boxes of the grid had the easy way of stepping
through what falls there and the lanes did not, which read as the grid behaving differently
rather than as a rule; one rule for both is what a player can learn. A click on a note, on a
part's picture in the lane's label, or on the label itself (which names the lane) is unchanged
and still wins.

**A part picked on the screen is selected in the Lanes panel while that panel is open**
(2026-12-06; amends the entries above). A click on a note, on a part's picture in a lane's label,
or in a lane or a box of the grid opened the Parts panel on the part's row, whatever panel was
open, so picking a part while arranging lanes threw the Lanes panel away. Now, with Lanes open,
the part is selected there and its lane unfolded so its row shows; with any other panel or none,
Parts opens on it as before. Both panels share the one selection, so switching to Parts finds the
part already selected.

**A middle-click on a part's Roll box moves it to the next lane and plays it** (2026-12-01; gone
2026-12-02 with the Roll box, Shift+click on a played part's Play box doing it in one click). With
only parts played falling, moving a part aside to see it is two clicks, Lane then Play; this is
one. A middle-click, since the right-click on the box was taken by the new lane; it has no key of
its own, Alt with the number and then the number alone doing the same.

**A right-click on a part's Roll box, Alt+Shift with its number, or Alt+Shift+Enter puts it alone
on a new lane at the right, and plays it** (2026-12-01; Shift+right-click on the Play box since
2026-12-02). Moving one part clear of the rest is the
common case; this replaced a right-click that moved every other part to the second lane, which had
no meaning once there could be more than two. A new lane is asked for to see the part on it, and
only parts played fall, so it plays the part too, as the right-clicks on Play and Solo set a second
switch. A part already alone on the last lane stays there, and is played if it was not. Unlike
those right-clicks it is not a toggle: a second one does not stop playing the part.

**A right-click on a part's lane chip or its View puts it on a new lane; and a new lane is
the last one when no other part is played there** (2026-12-03; moved from middle-click to
right-click on View on 2026-12-05). The chip is where a person looks to change a part's lane,
and the eye is the role a part is moved aside to watch. Right-clicking View no longer clears the
other parts on its lane (right-clicking Play still does), so adding a part to a new or last
lane is a plain right-click on View rather than a middle-click. A last lane whose parts are
none of them played shows no notes and reads as empty, so another lane beside it would leave a
dimmed octave between; the part takes it instead.

**Alt+`-` and Alt+`=` take a lane away and add one; Alt+`0` puts every part on the first lane
and keeps the lanes** (2026-12-01; the stepper moved from the control strip to the View panel on
2026-12-02, and to the Parts panel, as a grid picker, on 2026-12-05). Alt is
already the lanes' modifier, and `-` and `=` already step the speed: the same keys with Alt step
the lanes. They are kept beside the picker, which offers only rectangles, so every count from one
to nine can still be asked for. `--lanes N` and `--lane R:N,N` (parts on lane R) set them at
the start. (Alt+`0` replaced 2026-12-12 by [the keys
follow](parts.md#a-part-goes-on-a-lane-or-on-none-and-the-lane-says-who-plays-it): it does
nothing, as there is no first lane to gather on; Alt+`-` and Alt+`=` went 2026-12-07 with [the
fixed grid](display.md#every-part-can-be-a-grid-a-box-per-kind-of-instrument).)

**The control strip starts with Play/Pause and Stop, drawn as icons** (2026-12-02; replaced 2026-12-02 by [the layout](#one-layout-for-the-mouse-and-for-touch), whose
bottom bar holds them). Playing is
what every other control waits on, so a mouse user should not need Space for it, and the first
group is the one a narrow window keeps. One button toggles play and pause, showing what a click
will do (▶, or ❚❚ while playing); Stop pauses and goes back to where Home goes, the start or the
loop's A. Icons rather than words: they are understood in every language and narrower than any
word, and are drawn as shapes so no font has to carry the glyphs.

**The control strip is two rows: what is heard and where, then what the screen shows**
(2026-12-02; replaced 2026-12-02 by [the layout](#one-layout-for-the-mouse-and-for-touch): the Practice and View panels). One row had grown past a 1280-pixel window: the transport pushed the lanes off it,
and in Portuguese the note aids too. The first row holds the transport, speed, transpose,
metronome and count-in, and the loop, then the seek bar, so the loop's buttons sit beside the bar
that shows it; the second holds Views and Settings, the note aids, the colors, By channel and the
lanes. The second row ends with room to spare, and is where a new display setting goes; a new
sound setting takes from the seek bar. The falling notes give up one row's height for it.

**The strip's second row also holds the chords over the lyrics, the chords and beat lines on the
lanes, the drum tracks, and the MIDI port lists** (2026-12-02; replaced 2026-12-02 by [the layout](#one-layout-for-the-mouse-and-for-touch): the View and Settings
panels). Each was only a key or a line of
the Settings list (they stay there too), and they change what is seen or heard as a song is
learned. Chords sit beside Lyrics, which they are drawn over; the lane chords button names its
choice and steps through them, a right-click back, as the Settings line does. The two then
experimental, lane chords and beat lines, came last, so a narrow window, or a packaged song's By
channel, leaves them off before the rest; MIDI in and out are there only in an app built with MIDI.

**A left-click that starts the Play all mode also colors the notes by part, and its end puts
back the colors it changed; a right-click starts the mode with the colors as they are**
(2026-12-02; the right-click went with the layout the same day: *Show every part* in the Parts
panel always colors by part, and the colors can be changed in View while the mode is on;
replaced 2026-12-06 by [All parts is always in part colors](#all-parts-is-always-in-part-colors-and-colors-is-only-for-the-lanes-played)). With every part falling, pitch colors cannot tell one part from another, so the mode
is most useful in part colors; but someone who knows the song may want pitch colors, so the colors
still switch in the mode, and the right-click leaves them alone. The end of the mode (a second
click, Reset or another song) puts back the colors from before the left-click, whatever was chosen
meanwhile, as the Play boxes go back. The switch to part colors is not remembered between runs;
only the person's own choice is.

**Show every part adds a lane of its own, numbered 0, left of the others, on which every part
falls; the parts' own lanes go on showing the roles** (2026-12-03; replaces the next entry, where
every part fell on its own lane). With every part falling where its role put it, lane 1, where
most parts are, showed everything, so the roles of the parts on it could not be seen while setting
them, as those on lanes 2 and up could. A lane of its own shows the whole song beside every
lane as the roles have it. It is numbered 0 and called *Every part*, in a neutral color, as no
part's lane chip is in it; it cannot be named, is not counted among the lanes, and goes away
with the mode. The drums of every part light the row of drum pads while it shows.

**Show every part only lets every part fall: the roles keep their values and can be set while
it is on** (2026-12-02; replaces the mode below, which played every part). With the roles in a row
of pictures, the mode lit every part's eye, so the roles said nothing while it lasted and a role
set meanwhile was forgotten at its end. Now the roles are the person's own throughout: a part falls
because the mode is on or because its role says so, and the mode only adds the first. The button
stays lit and says *Showing every part* while it lasts. A view saved meanwhile keeps the roles, not
the mode.

**The Play all button, left of Reset under the parts list, is a mode: on, every part is
played; off, every Play box goes back exactly as it was when the mode began** (2026-12-02;
replaces the click on the Play heading, below; named *Show every part* under the Parts panel's rows
since the layout). A click on a heading that checked or unchecked a
whole lane was confusing: nothing said it was a switch, and its second click went to the part
played last rather than to what was there before. A button says what it does, and a mode that
remembers the boxes makes the round trip exact, however many parts were played. In the mode the
Play boxes work as usual (one part is still always played), and what is switched there is
forgotten when it ends. The Play column, its heading and its checks take the mode's green, and the
button is lit, so the boxes are seen to belong to the mode. Reset ends the mode with the rest.

**A click on the Play heading over the Play boxes plays every part, or, when every part is
played already, only the part played last before** (2026-12-01, changed the same day; replaced
by the Play all button, above). With every
part played they all fall, so the whole song falls as on the screen before one part was shown at a
time; a second click goes back to where the player was, rather than to no part played, which is no
longer allowed (see the next entry).

**One part is always played, and a click on a part's name does nothing** (2026-12-01; replaced
2026-12-02 by [any part's role can be changed](#one-layout-for-the-mouse-and-for-touch), and a
click on a part's row now picks it). A click on
the name moved the focus, which changed what fell on the screen without any box changing, and was
confusing; a song with no part played then drew the part in focus, another rule to learn. Now a song
opens with its busiest part played, the only part played cannot be unchecked (a notice says why;
check another first), `0` plays only the part under the cursor instead of none, and Reset plays the
busiest part alone again. The name is only a label; the Play box is the switch.
(`0` replaced 2026-12-12 by [the keys
follow](parts.md#a-part-goes-on-a-lane-or-on-none-and-the-lane-says-who-plays-it): it takes every
part off its lane.)

**A click on a part's name selects its line, and moves the Play check when only one part is
played** (2026-12-01; amends the entry above). A click on the name did nothing, which read as
broken: the eye expects the click to select the line. It now puts the parts list's cursor there,
as Page Up and Page Down do. With a single part played, the click also plays the clicked part
instead, so stepping through the parts one at a time is one click each rather than check one,
uncheck the other; the Play box moves with it, so nothing changes without a box showing it. With
several parts played the click only selects, leaving the Play boxes alone.

**The Play check a name click moves is the one on the first lane** (2026-12-01; amends the entry
above). Once only parts played fall, keeping a part in view on another lane means playing it, so
two parts are played and the click would only select: stepping through the parts stopped as soon
as one was kept beside them. Now, when one part is played on the first lane, a click on another
part's name plays that part instead and brings it to the first lane, where the part learned is;
the parts played on other lanes stay. With none played on the first lane and one in all, the click
moves it as before, the part picked staying on its own lane. A click on a part played only selects
it, and with several played on the first lane the click only selects.

**A click on a part's name only selects its line; a right-click plays that part alone**
(2026-12-01; replaces the two entries above). Whether a click moved the Play check hung on how many
parts were played and on which lane, so the same click sometimes played and sometimes did not.
Now the left click never changes what is played: it moves the selection, as Page Up and Page Down
do. A right-click on the name selects the line and plays that part and no other, however many
were played, the Play boxes showing the change; the part keeps its lane. Stepping through the parts
is one right-click each.

**A right-click on a part's name stops only the other parts on the first lane** (2026-12-01;
amends the entry above; gone 2026-12-02 with the right-click on the name). The first lane is where the part learned is; the parts played on other lanes
are accompaniment set up on purpose, and stopping them with every right-click meant setting them up
again after each. Now the right-click plays the part picked and stops the others on the first lane;
parts on other lanes keep their Play boxes, and the part picked keeps its lane, wherever it is.

**A click on a falling note selects its part's line** (2026-12-02). With several parts on a lane,
or several lanes, the parts are told apart by color, and finding a note's part meant matching it
to the chips in the list. A left click on a note's box now selects that part's line, as a click on
its name does: it changes nothing that is played, shows the parts list if it was hidden, and
scrolls it to the line, as the arrow keys do (the Parts panel since 2026-12-02). Where notes overlap, the note drawn on top is the
one picked; a black key's note is over a white key's. The note boxes move while the song plays, so
it is easiest when paused. Drum hits are not picked this way: a click on a drum pad mutes its drum, as before.

**A tap picks the note the finger came down on, and one within ten points of it** (2026-12-03;
amends the entry above). A tap lands when the finger lifts, so on a tablet the part picked was the
one that had fallen under the finger by then, not the one tapped; a note of a black key, or a short
note, is besides a box a few points wide or high, which a finger rarely lands on square. Now the
part is read where the finger came down, against the notes as they stood then, and a finger that
lands near a note picks the nearest within ten points of it, a note under it winning over one beside
it. A pointer is exact and keeps the box it always had.

**Reset asks to be confirmed: its first click, or R, lights the button and labels it "Sure?", and
only a second within 2.5 seconds resets** (2026-12-02). Reset throws away every switch at once, with
no undo, and its button sits beside Play all, so a slip cost a whole setup. A second click on the
same spot is quicker than a dialog, needs nothing new on the screen, and the button itself says what
it waits for; a notice says how to confirm. Unconfirmed, it lapses as the notice fades.

**R, or the Reset button under the parts list, puts every part back as the
song opened: only the busiest played, none muted or soloed, one lane, every drum track sounding**
(2026-12-01). After trying parts out the switches are scattered over several lanes and the drum
pads, and undoing them one at a time, or with the four `0` keys, is a chore; one press starts over.
It resets only the parts: the cursor, the scroll and the practice aids (speed, loop, transpose) stay,
being about the passage practiced rather than whose notes are heard. R was free and reads as
"reset"; the button sits where the eye already is when choosing parts.

**Each part in the list has a light, lit while a note of the part sounds; the lights are always on**
(2026-12-01; always on, with no switch, since 2026-12-03). In a song of many parts it tells at a glance which are playing now, so the part
heard can be found by ear and eye. A short hit lights it for 150 ms, as it does a drum pad, so a
drum part blinks with its beat. A light still shows for a silent part, dimmed: what the song does,
not only what is heard. They take a narrow column and help most to someone choosing parts, and
show in the slim Parts panel too.

**The switch for the lights is gone, with N and `--no-lights`** (2026-12-03). No one wants them
off: they cost a narrow column and tell what plays. A switch only gave a way to lose them unnoticed,
as a touch in the View panel did on a tablet, where they had been always on since 2026-12-02.

**Each lane in the Lanes panel has a light too, after its number, lit while any of its parts
sounds** (2026-12-10). A folded lane hides its parts and their lights, so without it the panel
could not tell which lanes are playing. It is dimmed while every part on it is quiet, as a part's is.

**With the colors by part, each part's name sits on a chip drawn as its falling notes are**
(2026-12-01; since 2026-12-02 each row of the Parts panel has a number square in its part's color
instead, in every scheme), so the list is also the legend of the falling notes; the light, when lit, takes the
part's color too. The chip is in the color a part not played falls in, under half brightness: a
name written in the full color did not match it (a bright orange name beside dark brown notes was
read as another part's). **The chip keeps that color when the part is played; its writing turns
white instead** (2026-12-01): a chip that went bright on play changed the list's colors under the
player at every click, which read as a different part, while the writing alone says which are
played and keeps each part's color fixed, on its chip and its row of the timeline alike. Its writing is dimmed while the part is silent. In the
other schemes the name stays in the colors of its switches.

**A parts list longer than the room under the title scrolls**, so it never runs past the keyboard
(2026-11-30; replaced 2026-12-02 by [the layout](#one-layout-for-the-mouse-and-for-touch): the Parts panel's densities, scrolling past the densest): it follows the cursor, the mouse wheel scrolls it, and its heading says which parts are
in view ("Part (3-12 of 20)").

## Text is drawn in a system font

**Text is drawn with SDL3_ttf in the system's usual sans-serif (Segoe UI or Arial on Windows,
Helvetica on macOS, DejaVu Sans on Linux); `PM_FONT` picks another** (milestone 3, 2026-11-30).
Titles with accents and other scripts must show as written, and lyrics will need it. A system font,
as KaraokeMachine uses, rather than one bundled, leaves no font file to vendor. With none found, text
falls back to SDL's built-in debug font, with a notice.

**The control strip and the parts list are in the same font, smaller (0.7 of the size)**
(2026-11-30; the help lines it once named too gave way to the keys sheet on 2026-12-01; since
2026-12-02 the song's frame, the panels and the song list's rows use the small size). They are
read less than the title and the lyrics, and must leave room for the notes; the parts list is at
most 45% of the window wide, cutting long names.

## The keys are listed on a sheet, not under the title

**H (or ?), or a click on "H: keys" on the title line, opens a sheet of every key over the song; the two small lines of
keys under the title are gone** (2026-12-01; the "H: keys" button went 2026-12-02 with the
[layout](#one-layout-for-the-mouse-and-for-touch), which draws no key hints; H and ? still open the
sheet). Those lines had grown past what a glance reads: too
small to read from the piano, shrunk further on a narrow window, and two rows of the screen taken
from the notes for good. The sheet is drawn in the full text size, grouped by what the keys are
for (playing, parts, practice, view, MIDI), each key in amber beside its words, in as many lanes
as the window holds; when it does not all fit, it has pages, turned with Left and Right or a click,
round from the last to the first. While it is open it takes every key, so the arrows turn its
pages rather than seek, and H, ? or Esc closes it; a click outside it closes it too. The main
screen always says how to open it: "H: keys", a small button on the title line left of the time,
where the line has room to spare, shown whether the control strip is or not. A Keys button in the
strip was tried first, but it cost the strip's last group (the lanes) its room on a 1280-pixel
window.

## On a touch screen the hints name no keys

**Every hint and notice that names a key is written twice: once for a screen with a keyboard, and
once for a phone or a tablet, where it says what a finger does instead** (2026-12-04). The
redesigned layout [took the key hints off the screen](#one-layout-for-the-mouse-and-for-touch),
but the lists and the notices kept theirs, so an iPad was told “Saved “View 1”: F2 renames it”
about a key it does not have. A tablet's wording names the gesture ("Tap applies a view   Tap away
closes") or the button that does the same thing ("A at 0:14: End here closes the loop"), and says
nothing where neither exists.

The messages written twice are the lists' hints (the song language, the song folder, the MIDI
ports, the language and the preview lists; the views list, empty or not; the favorites list and
the name it asks for), and the notices for a new view, a lane being named, a loop's start, a
second press on Reset and a sound device that stopped. A message a finger cannot reach is left as
it is, since nothing shows it on a touch screen: renaming a view or a favorites folder, and the
two "Press Delete again" questions, are asked by keys only.

**What a key alone does is still only on a keyboard**: a view and a favorites folder cannot be
renamed or deleted with a finger, and the keys sheet opens with H or ? and nothing else. Saying
so plainly is better than naming a key that is not there, but the gap is real, and the gestures
that would close it (a long press on a row, for a rename and a delete) are not drawn yet.

## Esc never ends the app on a tablet or a phone

**On the song list with no search, Esc quits the app on a computer and does nothing on an iPad, an
iPhone or Android, in both the full app and Pocket** (2026-12-06). An iOS or Android app is never
ended by itself: the system closes apps, and one that exits looks to the person like a crash. With
a hardware keyboard on a tablet or a phone, Esc on the song list closed the app, found trying Pocket
in the iPhone simulator. Esc still clears a search and closes lists, panels and dialogs there.

**On Android, BACK is Esc, and on the song list with nothing to close it moves the app behind the
others, as home does** (2026-12-07). BACK is how every Android app is left, so one that did nothing
there would feel broken; `moveTaskToBack` leaves the app alive where it was, so the rule above
holds: nothing ends it. Esc from a hardware keyboard does the same on Android, and still nothing on
iOS, which has no BACK. Everywhere else BACK closes what Esc closes.

## Esc closes a panel, Shift+Esc leaves the song

**In a song, Esc closes the panel open at the right (Parts, Lanes, Practice, View, Settings) and
does nothing more; Shift+Esc goes back to the song list** (2026-12-09). Esc closed only some of the
panels and otherwise left the song, so a press meant to close Parts or Lanes, or one pressed once
too often, dropped the song and the place in it. Closing is what Esc is for everywhere else in the
app; leaving a song is rarer and costs more, so it takes a second key. Shift+Esc rather than a new
key, so the old habit is still the way out, with a hand on Shift.

- **On a tablet or a phone, Esc with no panel open still goes back**: Android's BACK arrives as
  Esc and has no Shift to hold, and a BACK that did nothing would strand the person in the song.
  The title's ‹ goes back everywhere, as before.
- **Pocket is unchanged**: it is a phone app, where Esc and BACK are one key.

## On a television the remote plays the song, and reaches Practice and the views

**On a television the remote picks a song and plays it: in a song with nothing highlighted, OK
plays or pauses, Left and Right go back or forward five seconds, and Up puts a highlight on the
bottom bar, from which the arrows reach Practice and the song's views. Everything else is set up
from [the admin page](#an-admin-page-on-the-home-network-sets-up-everything-but-the-notes) on a
phone, a tablet or a computer. BACK goes up one level at a time** (2026-12-13; part of [Google
TV](foundations.md#google-tv-is-a-device-the-same-app-played-with-its-remote)).

Earlier the same day the remote was to reach every control, with a highlight through every panel
and buttons on every part's row. Five keys stepping through the Lanes panel, the Parts panel,
View and Settings work, but slowly, and placing a lane had no remote form at all: what is set up
once per song is pointed at far faster on a phone's screen. The remote keeps what is done while
practicing, again and again, from the piano bench.

- **One press for what practice does most.** Pausing and going back are pressed again and again
  while practicing, so neither waits behind a press that first reveals the controls, as
  KaraokeMachine's strip does, where a song mostly plays to its end untouched.
- **What a remote has**: the four arrows, OK, and BACK, which arrives as Esc (measured by
  KaraokeMachine on a Streamer: not as `AC_BACK`). Home and the volume are the television's. There
  are no letters, digits, F-keys or modifiers, so everything the keys do has to be on the screen.
- **On a television Up and Down do not transpose, and Enter does not work the parts cursor**: the
  arrows and OK move and press the highlight. Transposing is in the Practice panel. The television
  decides it, not which device sent the key, so a keyboard paired with a television does the same.
- **The highlight**: Up from the notes reaches the bottom bar (Restart, Play, the seek bar, Loop,
  the speed), Up again the title row, where it stops on **‹ Songs**, **Views**, the admin page's
  **QR button** (when the home network is listened to) and **Practice** only; Left and Right move
  along a row, and Down past the bottom bar hides the highlight. On the seek bar Left and Right
  take larger steps. A mouse moved or a touch hides it; only an arrow shows it.
- **Practice in full**: speed, the loop, transpose and the metronome, each control reached by the
  highlight and pressed with OK; a choice of values opens its list as now. The panel keeps the
  highlight until it closes, then gives it back to its tab.
- **The song's views**: **Views** opens the song's saved views, and OK puts one back. Saving,
  renaming and deleting a view are the page's, as is everything a view is made of.
- **The other tabs are passed over by the highlight**: Lanes, Parts, View and Settings are set up
  from the page, or with a mouse paired with the television. They still show, so the screen reads
  as on a tablet.
- **BACK goes up one level**: it closes a list or a panel, then hides the highlight, then leaves
  the song for the song list, then clears a search, then moves the app behind the others, as
  [on Android already](#esc-never-ends-the-app-on-a-tablet-or-a-phone). On a television Esc with
  no panel open hides the highlight before it [leaves the
  song](#esc-closes-a-panel-shiftesc-leaves-the-song), as on a tablet otherwise.
- **The song list**: the arrows move through it and OK opens a song, as now. Up from the first row
  reaches the filters and the search field; OK on the field raises the television's keyboard,
  which also takes a voice. Favorites, folders, renaming and deleting are the page's.
- **The page is always one press away**: a button on the song list shows the page's address, its
  QR code and the code; an empty song list shows them at once.
- **The hints name no keyboard keys**, as [on a touch
  screen](#on-a-touch-screen-the-hints-name-no-keys).

Settled while building it (2026-12-13):

- **OK takes the seek bar, and the larger steps are fifteen seconds.** The bar is one row, the seek
  bar between Play and the loop: had Left and Right always seeked there, the loop and the speed
  past it would have been reached only round by the title row, and the loop is what practice
  presses most after Play. So the highlight passes along the seek bar as along any button; OK takes
  it, Left and Right then go back or forward fifteen seconds (three of the five-second steps), and
  OK, Up, Down or BACK let it go. The ring is heavier while it is taken.
- **Views sits on the title row left of the rule**, beside the view switch, on a television only:
  it opens a list, not a panel. Its list holds the song's views alone; when there are none it
  says they are made from a phone or a computer.
- **Up on the song list lands on the filter shown**, else the search, so a press of OK there
  changes nothing by surprise.
- **From a phone turns the API to the home network** where it was not, before showing the card:
  the page is how a television is set up, and with the API off nothing could turn it on again
  from the remote. The empty list shows the card once a run, so BACK closes it for good.
- **A pointer hides the highlight** when it moves or presses; a mouse event with no movement does
  not, so a television that reports pointers it does not have keeps it.
- **A song opens with no panel on a television** (2026-12-13), where elsewhere it opens with the
  Lanes panel: the remote does not reach Lanes, and an open Lanes panel's lit part row read as
  the highlight sitting in it, with BACK spent closing a panel the person never opened. So the
  panel never takes the highlight, rather than BACK closing it first. A panel the remote does not
  reach that is open all the same (Lanes, Parts, View or Settings, from a mouse or a paired
  keyboard) still closes on BACK before the highlight hides, as the ladder says: it is a level
  on the screen, and BACK is how a remote alone gets rid of it.

## A television shows the tablet's layout, larger, and asks for its game mode

**A television lays the app out as a tablet in landscape, at a scale that makes its window about
1,280×720 points, so text and targets read from across a room. It asks the television for its game
mode, and the note timing draws the falling notes earlier by the picture's delay** (2026-12-13).

- **Larger, not a new layout.** A 1080p screen seen from three meters needs one and a half to two
  times a desktop's sizes. At 1,280×720 the window is the desktop's default size, laid out as on a
  tablet, whose finger-sized targets are also easy to see under a highlight. A 4K television is
  drawn at the same size. A television is never the compact layout, and never turns.
- **Game mode**: Android's `setPreferMinimalPostProcessing` (Android 11 and up) asks the television
  to skip the picture processing that makes the picture late, often by 50 to 100 ms.
- **Notes drawn earlier.** A song played through the television is late in sound and picture alike,
  so the two agree. A song played on the piano over MIDI, or keys lit by the piano's MIDI input,
  sounds at once while the picture is late; a setting, in milliseconds, draws the notes that much
  ahead. It is 0 at first, and on every platform, since a projector or a computer on a television
  is late the same way. *Amended 2026-12-13: the setting is [the note
  timing](playback.md#a-note-reaches-the-keys-when-it-is-heard), set below zero; see below.*

Settled while building it (2026-12-13):

- **The note timing is the one setting for it**, in Settings' Sound, −300 to 300 ms in steps of
  10, the API's `note-timing`: below zero it draws the notes earlier. It moves everything drawn
  from the song's time (the falling notes, the keys they light, every lane, the bottom bar's
  time), never the sound or MIDI out. *Amended 2026-12-13, the same day:* it was first a setting
  of its own, **Notes earlier** in View's Falling notes (0 to 300 ms, `notes-earlier`,
  `--notes-earlier MS`), added to the note timing and kept apart from it as KaraokeMachine keeps
  its picture's lag apart from the sound's, so that it could be set once for a screen whatever
  plays the sound. The person asked for one: two steppers that move the same notes and add up
  leave a player asking which to step, the note timing's range already reaches 300 ms earlier, and
  a television's delay is one more of the delays [the note
  timing](playback.md#a-note-reaches-the-keys-when-it-is-heard) was made for. It stays in Settings
  rather than moving to View: both are set up from the admin page on a television, and on a
  computer or a tablet it is set once with the sound's other choices. A saved
  `display.notes_earlier_ms` is read into it once, as much earlier and within its range; the flag
  is gone, never having been in a release. Changing where the sound comes from (the piano over
  MIDI, or the television) now means stepping it again.
- **Game mode is asked on every Android device**, not only on a television: Android 11 and up, as
  the window's preference, which a display without a game mode ignores; a phone on an HDMI cable
  gets it too. What Android says of the display (`isMinimalPostProcessingSupported`) is logged; the
  app shows nothing of it, since whether the television switched is seen on the television.
- **The delay is measured by ear, with the note timing itself**: a song played on the piano over
  MIDI while the setting is stepped from the admin page, until the notes meet the keys as they
  sound. No measuring screen: a flash answered with a key press measures the player's reaction as well,
  which is larger than the delay, and Android reports no television's picture delay.

## Ctrl or Alt with Backspace clears what is typed

**Backspace takes the last letter of a search or a name; with Ctrl, Alt or Command held it takes
all of it** (2026-12-09), in the song list's search and in a favorites folder's, a lane's and a
view's name, in the full app and Pocket alike (`pm_machine_core::typing`). Elsewhere those keys
take a word or a line; a search or a name here is a few words at most, and what is wanted is to
start over, which took a Backspace per letter. Backspace over a song, which clears the loop, is
unchanged.

## The keys for the practice aids

> The status line these entries name went with [the layout](#one-layout-for-the-mouse-and-for-touch)
> (2026-12-02): the bottom bar shows the speed and the loop, the Practice panel the rest, and a
> change is still confirmed in a notice.

**`-` and `=` slow the song down and speed it up, in 5% steps from 25% to 150%** (milestone 5,
2026-11-30). They sit together at the top right of the main block, need no Shift on any common
layout, and read as minus and plus; the keypad's `-` and `+` do the same. What is set leads the
status line, so the player always sees the song is not at its own tempo. `--speed PERCENT` sets it
from the command line. In the Practice panel, **right-clicking** (or long-pressing on a touch
screen) speed `−` or `+` steps by **10%** instead of 5% (2026-12-05), so dialing a fast song down
to 70% or 50% takes half as many clicks while keeping 5% steps for fine adjustment.

**`A` sets a loop's start at the current position and `B` its end, which closes the loop and goes
back to A; `Backspace` clears it** (2026-11-30). A and B are the names everyone uses for the two
points, so they are the keys. A new A drops B, so a loop is always re-closed by its own B; B before
A, or without one, is refused with a notice. **Home goes to A while A is set**, so a loop is
restarted, and counted in, with one key. A and B are drawn across the falling notes as they come.
`--loop A,B`, in seconds (`--loop 30,45.5`), sets a loop for the song given at the start, as the
two keys would, so a screenshot can show one too (2026-11-30).

**Up and Down transpose by a semitone, up to an octave either way** (2026-11-30). Up raises the
pitch; the arrows were free on the song's screen, Left and Right being the seek. The transpose is
the player's, on top of the one a package's curator set, so a loose file starts at 0 and so does
every song opened; `--transpose N` sets it at the start.

**`M` turns the metronome on and off; `Shift+M` the count-in** (2026-11-30). The two are both clicks,
so they share a key; the metronome, turned on and off more, takes it without Shift. Each change
is confirmed briefly on the screen, and the status line says when the metronome is on or the
count-in off, and counts the count-in down. `--metronome` and `--no-count-in` set them at the
start.

**`Shift+W` turns [wait mode](playback.md#the-song-can-wait-for-the-players-notes-on-one-lane) on
and off** (2026-12-14), in an app built with MIDI. `W` alone is thinning for a slow link, also a
MIDI setting, and W says *wait*. A change is confirmed in a notice; with no MIDI input connected
the key says that one is needed and changes nothing. `--wait` starts the song named with it on.

**`[` and `]` make the click quieter and louder, in 10% steps from 10% to 200% of its own
level** (2026-11-30). The metronome's click is generated over the song, so how it sits against the
song depends on the bank and the speakers; a player who finds it too loud or lost in the mix needs
to change it without leaving the song. The brackets were free, sit beside `-` and `=` (the
speed), and read as down and up; they are matched by where they are on the keyboard as well as by
the character, so a layout that puts other letters there (`ü` and `+` on a German keyboard) has
them too. It never goes to silence: the metronome has its own switch, and a silent count-in would
only seem to hang. Each change is confirmed on the screen, the status line shows a volume other
than 100%, and it carries from song to song. `--click-volume PERCENT` sets it at the start.

**`L` hides and shows the lyrics** (2026-11-30). `--lyrics on|off` sets them at the start
(2026-12-01; `Shift+L` and `--lyrics top|middle` went with the lyrics over the notes).

**Shift+F1, Shift+F2 and Shift+F4 each choose a color scheme**, naming it briefly on the screen:
pitch class, part, octave (2026-12-09: Shift added when the F keys alone went to
[the title row](#f1-to-f7-are-the-title-rows-buttons-and-shift-with-f1-to-f4-colors-the-notes);
2026-12-05; F1 and F2 from 2026-12-01; F1 to F4 until the octave and hand schemes went, that day;
until then `C` cycled them, 2026-11-30). The octave scheme takes F4 because F3 was already Softer
colors, which players have learned. One key per scheme reaches any of them in one press, without
stepping through the others or knowing which is next; the F keys sit in a row in the schemes'
order, and leave the letters for switches. `--colors pitch|part|octave` sets it at the start. The
scheme carries from song to song.

## Shift+H shows the color guide, Shift+C picks the chord part

**Shift+H opens [the color guide](display.md#the-note-colors-have-a-guide), and Shift+C makes the
part under the parts cursor [the chord part](display.md#one-part-can-be-the-songs-chord-part), or,
on the chord part already, gives the choice back to the song** (2026-12-12).

- **Shift+H beside H**: H opens the keys sheet, the other sheet that says what the screen means,
  and the guide closes as the sheet does, with H or Esc.
- **Shift+C beside C**: C chooses where the parts come from (curated or by channel), and the
  chord part is a choice among the parts too. It acts on the part under the cursor, as 1 to 9 and
  Enter do, so it needs no list of its own; the View panel's Chord part steps through the parts
  for the mouse. On the lyrics' or the chart's line it does nothing.

## F1 to F7 are the title row's buttons, and Shift with F1 to F4 colors the notes

*The title row's panels are Lanes, Parts, Practice, View and Settings since 2026-12-12, as [the Lanes panel comes first](#the-lanes-panel-is-where-a-song-is-played-parts-is-its-configuration): F3 opens Lanes and F4 Parts, and Tab opens Lanes. The rest holds.*

*Since 2026-12-14 F1 shows or hides the parts band and F2 turns All parts on and off, the title row's two
buttons left of the rule; see [All parts is an on/off
button](display.md#all-parts-is-an-onoff-button-beside-the-parts-bands-and-a-song-opens-on-the-stage).*

**F1 shows All parts, F2 the Stage, and F3 to F7 open and close the Parts, Lanes, Practice, View
and Settings panels, the title row's buttons from left to right** (2026-12-09; F1 to F4 chose the
note colors and Softer colors until then, and now take Shift). The panels and the two views are
what is reached most while a song is set up and played, and a row of keys in the order of the
buttons on the screen is learned at a glance, where the colors are chosen once and kept. The
colors keep their numbers, one modifier away, so a player who knew them has only Shift to add.

- **F1 and F2 choose, not toggle**: each names a view, as the two sides of the switch do, so
  pressing one twice leaves it there.
- **F3 to F7 toggle their panel**, as a click on its button does; Tab still opens and closes
  Parts, and Ctrl+, Settings.
- **F2 still renames** in the views list and the favorites folders' list, which take the keys
  while they are open.

## The practice aids with the mouse

> The control strip, the parts list's column and Tab's views of it, below, were replaced 2026-12-02 by [the layout](#one-layout-for-the-mouse-and-for-touch): the
> bottom bar, the four panels and Tab opening and closing the Parts panel. The entries are kept for
> their reasoning.

**A control strip under the title puts the practice aids on buttons, beside a seek bar**
(2026-12-01): speed − and +, transpose − and +, loop A, B and "No loop", the metronome, the
count-in, the lyrics, and a button per color scheme (Pitch and Part, the one in use lit;
2026-12-01, replacing one Colors button that cycled), each doing what its key does; the seek bar, filling the rest
of the row, jumps to where it is clicked and follows a drag, and shows the loop. A player with a
hand on the mouse, or who has not learnt the keys, reaches every aid without the keys, and
the switches lit amber say what is on at a glance. The strip has a row of its own between the
title and the falling notes, so it hides no note and the notes never fall behind buttons; the
row is kept when the strip is hidden, so the falling area does not jump.

**The parts list has a column of its own at the right; the lanes take the width left of it**
(2026-12-01). Until then the list was drawn over the right of the lane, and
the notes and keys under it were hidden behind it. Notes must line up with their keys, so the
keyboard narrows with the falling area. Its switches are rounded check boxes, close together,
checked when on in the switch's color: the plain
outlined squares filled with a flat color read as unfinished.

**Tab steps the parts list through three views: everything, only the names (key, light and
name), and hidden; Shift+Tab steps back** (2026-12-01; three since 2026-12-02, see below). With its own column
the list takes width from the notes, the timeline most of it, and how much of the list is worth
that changes with what is being done: picking parts needs the switches, playing needs at most the
names and lights. One key stepping through the views keeps them a press apart without a key each.
The number keys and the cursor still work the switches in every view. `--parts-view` picks the view at the start.

**Ctrl+Tab hides the parts list and, pressed again, brings back the view it had** (2026-12-02;
replaced, with no parts list left, by [Ctrl+Tab clearing the
Stage](#the-lanes-panel-is-where-a-song-is-played-parts-is-its-configuration): the panel open and
All parts, recorded 2026-12-12).
Getting the list out of the way to play, and back to change a switch, took up to three presses of
Tab and lost the view picked; one key toggles it and keeps that view. Moving the parts cursor while
the list is hidden also brings back that view, not always the full one.

**The timelines are a switch of their own, G, in the full view only, and remembered** (2026-12-02),
replacing the view "everything but the timeline" that Tab stepped through. Whether the timelines
are worth their width is a standing preference, not something changed as the song is played, so it
is a remembered switch, on in the Settings list too, rather than a view to step past on every
round of Tab. In the other views there is no timeline to show, so G does nothing there.
`--part-timelines on|off` sets it for a run.

**The columns of boxes are headed by pictures, not words, and are as wide as a box** (2026-12-02):
a play triangle over Play, a crossed-out speaker over Mute, headphones over Solo, falling notes over
Lane. Each column was as wide as the longest of the four words, so the list took room from the lanes
(two lanes at a 916-pixel window were both too narrow), and a longer translation would widen all
four. A picture is the same in every language. The words are not lost: the mouse over a column,
heading or boxes, shows its word under the pointer. The boxes keep their size, so they are no
harder to click; making them smaller as well was weighed and left, as it works against the touch
sizes a tablet needs ([the research](../research/mobile-port.md#the-screen-on-a-tablet)).

**Reset is on a line of its own under the parts list, at its right end** (2026-12-02),
superseding its place in the control strip below. Among the strip's buttons it was easy to hit by
mistake while reaching for the others, and one click undoes every part's switches. Under the list
it sits with the switches it resets, away from the buttons used while playing, and on its own line
it does not widen the name column as it did on the heading. It shows in every view of the list.

**Reset and the By channel switch are in the control strip, not on the parts list's heading;
the timeline column is 6% of the window wide, from 60 to 120 pixels** (2026-12-01). On the heading
they made the name column as wide as the heading, Reset and the switch together, wider than most
songs' names; in the strip they cost the list nothing. The switch is one button, lit when the parts
are by channel, as the strip's other switches are lit when on: *Curated* and *By channel* side by
side did not fit the strip of a 1280-pixel window. A fixed 120-pixel timeline took a tenth of a
small window; a share of it keeps the lane in step with the notes' room.

**Tab hides the strip with the parts list**, when it steps it to hidden (2026-12-01): they are the two things over the song a
player may want gone, and one key for both keeps them easy to remember. A narrow window leaves
groups off from the right (the lyrics and colors first), keeping the seek bar.

## The Settings list holds what is changed less often

> Replaced 2026-12-02 by [the layout](#one-layout-for-the-mouse-and-for-touch): the Settings panel holds these settings, Ctrl+`,` opens it, and the
> Experimental group was kept until 2026-12-03, when [no setting is experimental](#no-setting-is-experimental-each-is-in-its-panels-own-groups). The entry is kept for its reasoning.

**A Settings list over the song, opened with Ctrl+`,` or the Settings button beside Views at the
start of the control strip, shows the player's settings each with its value, and changes one with
Enter, Right or a click (Left or a right-click steps back)** (2026-12-02). Several settings were
reachable only by a key combination the person had to remember (Ctrl+L, Ctrl+Shift+L, Shift+K, Z,
D, N, `[` and `]`), and the views folder sat in the Views list, which is opened while practicing for
something chosen once. The list is the app's own, drawn as the Views and port lists are, not a
window of the system's: it is used with the same keys and mouse as the rest of the app.

- **The lines are grouped by rules**: the language and the instrument names; what the screen shows
  (note names, repeated note names, the keys' fit, the colors, the drum tracks); the
  count-in and the click's volume; the views folder; and, under an **Experimental** heading, what
  is still being tried (2026-12-02), so a feature can be used before it is settled without being
  mistaken for one that is. A heading is no setting: the arrows and a click pass over it.
  It holds the chords over the lyrics, the chords on the lanes, the last chord in their corner and the beat lines; a setting with more than two
  values, as the chords on the lanes (off, the song's chart, detected per part at the beat or where struck), cycles: Enter,
  Right or a click to the next, Left or a right-click back.
- **Every key keeps working**, and a strip button stays where it is: the list adds a way to each
  setting, it takes none away. A change made in the list shows the same notice the key does, and is
  remembered in `settings.json` the same way.
- **The list stays open after a change**, so its new value is seen and the next setting is a press
  away; the language line opens the language list over it, and the views folder line closes it for
  the system's folder dialog.
- **Only over a song, not the song list**: the display and practice settings act on the song's
  screen, and the song list keeps Ctrl+L for the language.
- **Later settings that need no key of their own go here first** rather than into the strip, which
  is kept for what is used while playing.

## The player's switches are remembered; a song's are not

**The switches that are the player's are kept in `settings.json` and come back at
the next start: the metronome, the count-in and its click volume, the lyrics, the note names, the
repeated names, auto-fit, the drum tracks always shown (D), the drum tracks kept narrow and
the color scheme** (2026-12-01; the drum tracks added the same day, being how the player
likes to see every song). Those that belong to the song open
are not: the speed, the transpose, the loop, the parts and grouping by channel, and the number of
lanes, which follow the song's parts. The speed and the parts are kept with the song instead,
[as it was left](parts.md#every-song-opens-as-it-was-left-and-views-keep-setups-by-name)
(2026-12-14 for the speed). A player who turns the lyrics off, or auto-fit on, means it
for every song, and setting them again at every start is the chore; a speed or a loop set for one
hard passage would be wrong for the next song.

- **Written when the person changes a switch in the app, never at the start**, so a person who
  changes nothing has no file. A command line switch (`--auto-fit off`, `--colors part`) is for its
  run only and is not written, as in KaraokeMachine.
- One file in the per-user config folder, as KaraokeMachine's `settings.json`: every field has a
  default, a missing or unknown key is no error, and a file that does not parse is kept as
  `settings.json.bad` and the defaults are used.
- `PM_SETTINGS` names another file for the run; set and empty, the run keeps none (see [trial
  runs](repository.md#trial-runs-keep-off-the-persons-own-ports-and-data)). A screenshot draws
  the defaults, whatever the person chose.
- **A song's parts can still be saved on purpose**, as a
  [view](parts.md#a-songs-parts-can-be-saved-as-views-kept-by-the-player) the player picks; nothing
  of a song comes back on its own.

## The window opens where it was left

**On a desktop the window opens at the place and size it had when the app was last closed, as
KaraokeMachine's does** (2026-12-02). A player who puts the window beside a score or on a second
screen means it to be there every time; moving it back at each start is the chore.

- **Written when the app closes, and only when the place or size changed**, into `settings.json`'s
  `display` section (`x`, `y`, `width`, `height`); a run with `PM_SETTINGS` empty keeps none.
- **A fullscreen, maximized or minimized window is not written**: none of them is a rect somebody
  chose, so the last ordinary rect is kept and the window opens at it.
- **A place that would put the title bar on no connected display is ignored and the window is
  centered**, so a monitor unplugged since cannot hold the window off screen.
- A tablet or a phone fills the screen and keeps nothing.

## The window title and the song list say which version is running

**The title bar reads `PianoMachine` and the version the app was built from, such as
`PianoMachine 0.11.0`** (2026-12-03). A player reporting a problem, or checking that an update took,
has to say which build they are running; the title is in sight whenever the app is, so it needs no
menu, no About box and no command line.

- **The version is the crate's own**, taken at build time, so it cannot drift from the build.
- **The title never changes while the app runs**: it says nothing about the song, which is already
  on the title row inside the window.

**The song list says the version too, as `v` and the number, at the right end of the line at the
bottom, left of the battery** (2026-12-14). A tablet, a phone and a television show no title bar, so
until then they named no build anywhere a player could read it. The footer is the one part of the
song list every layout draws: the title row gives the product's name up to the search on a phone in
landscape. It is dim and small, as the footer's hints are, and the hints wrap clear of it. A
screenshot leaves it out, so the README's pictures do not change at every release; this is how
KaraokeMachine's idle screen draws its version, in its corner.

## The keys for MIDI

**With the `midi` feature, `O` cycles the output and `I` the input; `T` turns thru on and off**
(milestone 6, 2026-11-30). O is for out, I for in, T for thru; all three were free. The output
cycles through the built-in synthesizer, then each MIDI output; the input through none, then each
MIDI input; the lists are read afresh at each press, so a device plugged in is there next time.
A cycle rather than a menu keeps the screen as it is, and most players have one or two ports.
`--midi-out NAME`, `--midi-in NAME` and `--midi-thru` set them at the start.

**`Shift+O` and `Shift+I`, or a click on "Out:" or "In:" in the status line, open a list of the
outputs or the inputs to pick from** (2026-12-01; since 2026-12-02 a click on the title row's port
tag, or Change in the Settings panel): the built-in synthesizer (or no input) first,
then the ports as the system lists them, read afresh, the one chosen marked. Up and Down move,
Enter or a click picks and closes it, Esc or a click outside closes it; while it is open it takes
every key. The cycle stays for one or two ports, but with loopback ports, a wavetable synthesizer
and an instrument or two, a player cycling blind passes through ports that make no sound; a list
shows them all and says which is chosen. Shift with the cycling key keeps the two together, and the
status tag is where the player already looks to see where the song plays. "In:" is only there
once an input is chosen, so the first is picked with Shift+I.

**`O` and `I` cycle through devices only, passing over the system's own software ports**
(2026-12-01): Windows' GS Wavetable and General MIDI synthesizers, its loopback ports, and
macOS's IAC bus and Linux's Midi Through, told by name. On a typical Windows PC those are four or
five of the outputs, so reaching the keyboard took as many presses through ports that play
nothing the player wants. The port lists (Shift+O, Shift+I) and `--midi-out`/`--midi-in` still
reach every port, so a player who does route through a loopback or the wavetable chooses it
there. A loopback a program creates under its own name (loopMIDI) is not told apart and stays in
the cycle.

**`W` turns thinning for a slow link on and off** (2026-12-01; a switch in Settings since 2026-12-02; [thinning](playback.md#midi-in-and-out-are-a-build-feature)):
W for wireless, since Bluetooth is the slow link it is for, and T is thru. `--midi-thin` turns it
on at the start. While it is on and an output is chosen, the status line says "Thin" beside
"Out:", as it says "Thru".

**The status line always says where the song plays** (the title row's port tags since 2026-12-02) ("Out: built-in", "Out: NAME", or
"Out: built-in (NAME missing)" while a chosen port is away), **and which input lights the keys**
when one is chosen ("In: NAME", "In: NAME missing"), and "Thru" when it is on (2026-11-30). A song
quietly playing on the built-in synthesizer when the player expects their module is the confusion
to avoid. Each change of port, and each port lost or back, is also a notice.

**On an iPad, the Settings panel pairs a Bluetooth MIDI keyboard: a Bluetooth MIDI row whose
Pair… shows Apple's own pairing sheet** (2026-12-02). iOS lists a Bluetooth MIDI device as a port
only once an app has paired it, unlike a computer, which pairs in its own settings. Apple's sheet
(`CABTMIDICentralViewController`) is what other music apps show, so it is familiar, and it costs
the app nothing to draw. Once paired the keyboard is a port as any other, chosen under MIDI out and
in; the row is left out where the system pairs on its own.

**A keyboard paired from Pair… becomes the MIDI output and the MIDI input at once** (2026-12-13).
Whoever pairs a keyboard means to play along on it, so the trip to Change under MIDI out and again
under MIDI in was two more steps every time. The pairing is the shell's or the system's, which
tells the app nothing, so for three minutes after Pair… the app reads the port lists once a second
and takes the first device port that was not there before: the output, and the input of the same
name (else the first new input). Choosing a port by hand meanwhile ends the watch, so nothing
changes under the player's feet; a device that is only an output or only an input gets that one.

**Keys held on the instrument are marked, not filled** (2026-11-30): an outline and a bar over the
key's own color, dark on light keys and light on dark ones. The key's fill already says which note
the song plays there; the mark says what the player is pressing, so where the two agree both show.
**Keys held on the instrument's drum channel (10) mark the drum pads, not piano keys**
(2026-11-30): an electronic drum kit sends drum sounds there, which on the piano would mark
meaningless keys. Each held drum key marks its track's pad (hi-hat, snare, kick...) while the drum
strip is shown, that is while a drum part is played (or always, with D); otherwise it marks nothing.

## The app has a control API, on the loopback address only

*Widened by [an API on the home network](#the-app-has-an-api-on-the-home-network-on-every-platform)
(2026-12-13): the loopback rules below hold for this computer's callers; the network has a password.*

**The app serves an HTTP API, KaraokeMachine's `km-api` in shape and paths, at
`127.0.0.1:7370`** (2026-12-01); `--api-port` moves it and `--no-api` turns it off. It takes a song
to play (`POST /api/v1/debug/play-upload`), which is what the Package Builder's ▶ needs;
KaraokeMachine's other routes come as PianoMachine needs them.

- **Off until the person turns it on** (2026-12-03). The Package Builder is the only client, and
  almost nobody curating packages is also the player at the keyboard: a socket listening for a
  program that is not installed is not worth opening by default. **A switch in Settings**,
  *Playing from outside*, starts and stops it and is remembered; `--api` turns it on for one run,
  and `--api-port N` turns it on at that port. A tablet has no Settings row at all, since no
  Package Builder can run beside it.
- ~~**There is no `discover` route**~~ (2026-12-03; *reversed 2026-12-15: `GET /discover` answers
  a remote's sweep, see [the remote finds the
  apps](#the-remote-finds-the-apps-on-the-home-network-and-asks-a-code-once)*). It said what the app was, for a Builder that was
  given an address to check; the Builder now reaches the loopback address at a port, so there is
  nothing to discover. What it answered (the app's name, version and song count) had no other
  reader; see
  [The Builder plays a song on the PianoMachine app](curation.md#the-builder-plays-a-song-on-the-pianomachine-app-when-settings-says-so).

- **Only this computer, and no web page**, since there is no password yet: it listens on the
  loopback address and refuses a request whose `Host` is not the loopback (a DNS name rebound to it)
  or that carries an `Origin` (a page posting a form or fetching). *Since 2026-12-13, an `Origin`
  naming the request's own `Host` is let through, for the app's own page; another site's still is
  not.* Passwords, access rules and
  discovery on the network, as KaraokeMachine has them, come with a reason to reach the app from
  elsewhere, such as one PianoMachine syncing with another over the home network. A phone remote is
  not that reason; see [There is no phone remote](#there-is-no-phone-remote).
- **A port in use is not fatal**: another PianoMachine may hold it, so the app starts without the
  API and says so in a notice.

## The app has an API on the home network, on every platform

**`pm-api` becomes the app's API in KaraokeMachine's shape: on every platform, reachable from the
home network when turned on, behind a password the app gives itself and shows on its own screen,
with a page on it for a phone's or a computer's browser. Its first routes bring packages in, and
take favorites and the open song's views out and in** (2026-12-13; widens [the loopback
API](#the-app-has-a-control-api-on-the-loopback-address-only); built the same day, see [the API
notes](../architecture/api.md)).

- **Why**: a television cannot be handed a file (no file manager, no file picker, no Downloads)
  and cannot read a QR code (no camera), so the network is its only way in. Once the app listens
  for a television, the same routes serve every device: an iPad's favorites to a computer, a
  computer's views to the television. An API rather than a page for one job, so later tools (the
  Package Builder sending to a television, one PianoMachine syncing with another) have somewhere
  to go.
- **On every platform; on by itself only on a television.** Elsewhere *Playing from outside* in
  Settings becomes a choice of off, this device only, or the home network, off at first as now. A
  television starts on the home network, since without it no song reaches it; its empty song list
  says how to add songs. A tablet and a phone gain the Settings row they lacked.
- **Port 7370, as now**: one listener, on the loopback address or on every address.
- **One password, and nothing more to the permissions.** The app makes a six-digit code at its
  first start and shows it on its own screen with the page's address and a QR code of it (in
  Settings, and on a television's empty song list); the page asks for it once in each browser.
  Reading it means being in the room, which is the trust a home network gets. It guards against
  another device on the network writing to a television that listens from its first start, not
  against anyone in the room. *The person may replace it with a password of their own since
  2026-12-18: see [a password of one's own](#a-password-of-ones-own-set-on-the-admin-page).*
- **From the network everything needs the code; from this device nothing does**, so the Package
  Builder's ▶ works as before, with the loopback rules (the `Host` and `Origin` checks) kept for
  it. There are no levels or roles: KaraokeMachine's exist for guests' phones, and this is an app
  for one person's practice. The paths are `km-api`'s wherever it has the route.
- **What it carries first**:
  - **packages, and MIDI or KAR files, in**, added as [an opened package
    is](distribution.md#opening-a-package-adds-it);
  - **favorites out and in**: out as the file the favorites list exports, in as [a received QR
    code is](#a-favorites-folder-or-a-songs-views-go-to-another-device-by-qr-code), adding only,
    the page asking which folder a received folder's songs go into;
  - **the open song's views out and in**, received as a QR code's are: views of the same name
    replaced, the others added, none taken away. With no song open the page says so;
  - and what the page needs to show them: the app's name and version, its packages and folders,
    and the song open.
- **A page served by the app**, in the app's language: *since later the same day, [the admin
  page](#an-admin-page-on-the-home-network-sets-up-everything-but-the-notes), which carries these
  three (Songs, Favorites, This song's views) among the rest.* It never shows a route or a status
  code.
- ~~**Still not a remote**~~: *reversed the same day by the admin page, which plays, pauses, seeks
  and opens a song and sets it up.* A route still comes with a reason for it.
- ~~**No discovery yet**~~: *since 2026-12-15 the app announces itself over mDNS and answers a
  sweep, for [the remote's list](#the-remote-finds-the-apps-on-the-home-network-and-asks-a-code-once).*
- **Wrong codes are counted** (2026-12-13): five wrong from one address, or twenty from all of
  them, within a minute, and every code is refused for the rest of it, so six digits cannot be
  tried through. A page gives the code once and keeps it in a cookie; a program sends it in a
  header.
- **The choice is named for who may**, *Off*, *This device*, *Home network* (2026-12-13), and the
  home network's row shows the address, its QR code and the code on a card, as the language list
  shows over either screen. `--api-network` listens on the home network for one run, as `--api`
  does on this device.
- **The address and QR card is one press away on every platform whenever the home network is on**
  (2026-12-13): the song list's **From a phone** button (with a QR icon) and a QR icon button on
  the song screen's title row left of the rule (and **From a phone** in a phone's folding menu)
  show on every platform while listening on the home network, not only in Settings or on a
  television's song list. On a television **From a phone** stays on the song list even while off
  (turning it on first), and the remote reaches the song screen's QR button alongside **Views** and
  **Practice**.
- **A command's reply says the version its change is in by** (2026-12-14, for [the app as its
  own remote](#the-app-is-its-own-remote-the-same-screen-with-no-notes)): every reply carries
  the version of the last change published, in a header so no body changes, and a command
  answers only once the app has applied and published its change (bounded, a refusal rather
  than a hang). A client that shows a press at once can then tell when the app's state has it,
  whether the reply or the live channel's event comes first. See [the API
  notes](../architecture/api.md#the-version-a-reply-carries).

## An admin page on the home network sets up everything but the notes

*Since 2026-12-14 [the app is its own remote](#the-app-is-its-own-remote-the-same-screen-with-no-notes),
with the app's widgets; the page stays, for a device without the app, and both are clients of the
same routes.*

*Since 2026-12-18 [the page is drawn as a settings window](#the-admin-page-is-drawn-as-a-settings-window-as-karaokemachines-owners-page),
as KaraokeMachine's owner's page: its layout below (a title row with the tabs, the song's screen
laid out as the app's, one screen at a time) gave way to a sidebar of tabs; what it sets, and how,
stands.*

**The app's page on the home network is an admin page: laid out as the app is, it sets up
everything the app's panels set, picks a song, and plays, pauses and seeks it, but never draws a
note. The notes are only ever on the app's own screen** (2026-12-13; widens [the API on the home
network](#the-app-has-an-api-on-the-home-network-on-every-platform)'s page, reverses [There is no
phone remote](#there-is-no-phone-remote) for a screen across the room; built the same day, see
[the API notes](../architecture/api.md#the-admin-page)).

- **Why**: a television's remote is five keys, and a song is set up by pointing (which part on
  which lane, where a lane stands, its clef, its colors), which a phone's or a tablet's screen does
  in a touch and a remote in a dozen presses, and placing a lane not at all. A page that sets up
  everything is also less to build than a highlight through every panel: the remote keeps only
  [what practice presses again and
  again](#on-a-television-the-remote-plays-the-song-and-reaches-practice-and-the-views).
- **Laid out as the app is**: a title row with the song and the tabs (Lanes, Parts, Practice,
  View, Settings), the panels as the app has them, and a bottom bar with Restart, Play/Pause, the
  time, the seek bar, Loop and the speed. Where the app draws the notes, the page draws the
  **Stage as a small map** (amended 2026-12-13, below): each lane a box with its letter and name,
  dragged to move and resized at its edges, as Arrange does. No falling notes, keys, lyrics or
  chords on it.
- **What it sets**: the lanes and the parts (a part's lane, mute, solo and color; a lane's I play,
  Solo, Hide and settings), Practice (speed, loop, transpose, metronome), View, Settings, and the song's
  views (save, put back, rename, delete), besides what [the API carried
  first](#the-app-has-an-api-on-the-home-network-on-every-platform): packages in, favorites and
  views out and in.
- **The song list**: search, the filters, favorites and their folders, and a tap opens the song on
  the app's screen. Starring, folders, renaming and deleting are done here, not with the remote.
- **The app is the one state, and the page follows it live.** The page sends each change; the app
  applies it on its own frame, as if pressed on its screen, and pushes what changed to every page
  open on it (server-sent events), so a change made with the remote, a mouse or another page shows
  at once. Two pages and the app may have the same panel open; the last change wins, as with two
  hands on one keyboard.
- **The panels are described by the app, not drawn twice.** The app tells the page what each panel
  holds (its sections, each control's kind, value, range or choices, and its words in the app's
  language), and the page draws any panel from that, so a setting added to the app is on the page
  with no page code of its own. Only the Stage's boxes, the song list and the bottom bar are drawn
  by hand, since their layout is their point.
- **The same listener, password and defaults** as [the API](#the-app-has-an-api-on-the-home-network-on-every-platform):
  on by itself only on a television, the six-digit code from the network, nothing asked from this
  device.
- **Everything the page does is an API route; the page is one client of it** (2026-12-13). The
  page uses no private route and posts no form of its own past the API, and nothing it can do is
  page-only: each command and each panel's description is a documented route, with a stable path
  and JSON in and out, listed in [the API notes](../architecture/api.md), except where an API makes
  no sense (the page's own files and words). A script, the Package Builder or another app can then
  do whatever the page does, and the page cannot grow a feature the API lacks. The names a client
  keeps (a panel's, a control's, an option's, an event's kind) are part of that contract.
- **On every platform**: a computer or an iPad on the music stand can be set up from a phone too,
  though the app's own panels stay the way to do it within reach.
- **The page is a script in the API's own crate** (2026-12-13): `pm-api` serves it with its words
  and files, rather than a crate of pages as KaraokeMachine's `km-admin-pages`, since it draws
  nothing on the server and calls only the routes beside it; a page that needs a route the API
  lacks is then a change to the one crate, with its test. The song's views (save, put back,
  rename, delete) came with the song list, as their routes are the song list's kind.
- **The Stage's boxes and the Lanes and Parts tabs are one description, not panels of rows**
  (2026-12-13): a lane is a card and a part a row of switches, so they do not fit the panels'
  rows and are given as the Stage (`GET /stage`), its lanes' settings and values taken from the
  Lanes panel's own lists. A box dragged on the page moves on the app as it would by Arrange,
  with no Arrange to start: the page is always arranging, and the app's screen shows the Stage
  for it. A divider dragged moves the app's boxes while the finger moves, not only when it lifts,
  since the point is to see the television change. Remove lane and Reset
  ask twice on the page as on the app's screen (2026-12-13; they first asked once, in a browser
  dialog): the first press lights the button with the screen's *Sure?* words, a second within the
  same few seconds acts, and an empty lane of notes goes at once. The API does each at once:
  asking is its client's part.
- **The song's screen is laid out as the app's, at any width** (2026-12-13): the panel docked at
  the right edge, the map at the left grown to about half the room the panel leaves (the same
  proportions, within a least and a most), and *All parts | Stage* in the title row between the
  MIDI tags and the tabs, in the app's amber as its switch, the open tab outlined as its panel
  buttons; a lane's card is compact, its settings side by side. A phone stacks the map over the
  panel. Asked by the person, who compares the page with the app side by side.
- **Nothing on the page or in the API picks a path** (2026-12-13): no control that picks, changes
  or opens a file or a folder on the app's machine (the views folder, a bank file, a folder shown
  in the system's file manager) is on the page or answered by the API, which refuses one sent by
  hand, nor does anything that changes who can reach the API (*Playing from outside* is shown, not
  set). A phone on the home network must not point the app at files or folders, nor widen the API
  to the network or cut it off; those are set on the app's own screen. Choosing among the app's
  own options (the default bank, a language, a MIDI port) is not a path, and stays.
- **A command from the page or the API never opens a menu, a list or a dialog on the app's
  screen; a choice is offered with its options and set directly** (2026-12-13; the language's
  Change opened the app's language list on the television until then). The person at the page
  does not see that screen, and a list left open there waits for the remote. The language and
  MIDI out and in are choices of their lists' lines on the page; the address card, the color
  guide, Bluetooth pairing and Check now (whose answer is a notice on the app) are not offered.
- **The page opens no browser dialog** (2026-12-13; it first named views, lanes and folders with
  `prompt()` and asked before deleting with `confirm()`): a webview with no dialogs answers them
  with nothing, so those buttons did nothing there. A name is typed in a field where it shows, as
  the app's lists rename a row (Enter keeps it, Esc drops it), and a view's or a folder's Delete
  asks twice, as Remove lane does.
- **The page's Stage is a small map of the Stage, and All parts only switches the app's view**
  (2026-12-13, the person's: "the admin page don't need to show 'all parts', the buttons are just
  to switch the view in the app"; it first drew the Stage's boxes across most of the page, and on
  All parts the lanes side by side in letter order, which is not what the app shows and was empty
  with no lanes). The page always draws the Stage's layout, in both views, as a map in the
  proportions of the app's screen and no larger than a thumbnail beside the panels, each lane a
  box with its letter and its name where it fits; *All parts | Stage* switches the app's screen and
  nothing on the page. The map arranges in both views, as the app's own rules allow: the layout is
  the Stage's whatever the screen shows, so a divider or a shape changes it under All parts, and a
  lane moved switches the app to the Stage, as Arrange does. With no lanes, the map is small and
  empty and says to add one with New lane in the Lanes tab.
- **The page shows one screen at a time, the app's: the song list, or the song's with ‹ Songs**
  (2026-12-13, the person's: "this page should not show the song list below, make it a 'back' to
  song list, like the main app"; it first showed the song list under the song's Stage and panels).
  The page follows the app's one state, so ‹ Songs on the page is the app's own ‹ Songs (`PUT
  /song/browsing`): the app's screen goes back to its list too, the song paused and kept open, as
  the app's button leaves it, and the list's *Back to the song* returns to it on both. The app
  going back from its own window or a remote takes the page with it. On the song list the page
  keeps the View and Settings tabs, which set up the app with no song open (a television's
  language and note timing); the song's tabs (Lanes, Parts, Practice, Views) are on the song's
  screen only.
- **The Lanes and Parts tabs wear the app's pictures, and keep only what the app's panels keep**
  (2026-12-13, the person's). A part's color is chosen by pressing its colored number, not a
  separate swatch; Solo and Mute carry the app's headphones and circle struck through, with their
  words as the app's full rows have them, and a lane's I play, Solo and eye are its header's
  pictures alone. Parts by channel left the page's Parts tab, as it left the app's Parts panel
  for View's Lanes section: the page shows it in View, drawn from the app's description, and its
  own route (`PUT /parts/grouping`) went with it.
- **The page's title row shows the MIDI ports as the app's does** (2026-12-13, the person's):
  the dot and the tags (*Out: built-in* or the device, the input, the level, Thru) in the app's
  words, followed live, hidden where the app has no MIDI. A click on the output's or the input's
  tag does what it does on the app, listing the ports on the app's screen, through the Settings
  row that does the same (`midi-out`, `midi-in`): the port is chosen on the app, where its list
  is, not on the page.

## The admin page is drawn as a settings window, as KaraokeMachine's owner's page

**The admin page looks and behaves like KaraokeMachine's owner's page since its overhaul: a
settings window, not a copy of the app's screen. A sidebar names the tabs with an icon each (Song,
Songs, then View and Settings, named as the app names those panels) and becomes a bar across the
top on a phone. A section is a small heading over rows: what a setting is on the left, its control
on the right, a hairline between rows; a switch sets on one press; what a change said is a toast at
the foot of the window** (2026-12-18, the person's: "karaokemachine completely overhauled its
km-admin, can we use a similar layout and flow?"; amends [the admin
page](#an-admin-page-on-the-home-network-sets-up-everything-but-the-notes)'s layout).

- **Why**: the page laid out as the app's screen was asked for while it was the only way to set up a
  screen across the room. Since [the app is its own
  remote](#the-app-is-its-own-remote-the-same-screen-with-no-notes), the app's own widgets are that
  way, and the page is for a device without the app: one look across the person's two apps' pages
  is worth more there than a second copy of the app's screen. KaraokeMachine's reasons for the window
  hold here too: settings read as rows, a switch needs no Save, and a toast at the foot is seen
  wherever the page is scrolled.
- **The Song tab is the song's screen**: the song open with ‹ Songs, its star and the MIDI ports;
  the Stage's map with All parts, the parts band and Shapes as rows beside it; then a strip of the
  song's panels (Lanes, Parts, Practice, Views) as KaraokeMachine's Machine tab has its panes, and
  the one chosen under it. With no song open it says to pick one on the Songs tab.
- **The Songs tab** holds sending songs, the song library and the song list with its favorites.
  **View and Settings** are tabs of their own, drawn from the app's descriptions as before, on any
  screen of the app.
- **The bottom bar stays while a song is open, on every tab**: playing, pausing and seeking are what
  a page across the room is reached for most, and a tab of settings is no reason to lose them.
- **The flow between the song and the list is the app's, as before**: ‹ Songs puts the app's screen
  on its list and shows the Songs tab; *Back to the song* returns both; a song opened from the list
  shows the Song tab; and the app moving between them by itself (its window, a remote) moves the page
  between those two tabs. View and Settings stay put, since the person is setting something there.
  While the app's screen shows the list over the song, the Song tab says so and offers *Back to the
  song*.
- **Still a script over the API, still no browser dialog.** KaraokeMachine's page is server-drawn
  with no script; this one stays [one client of the
  routes](#an-admin-page-on-the-home-network-sets-up-everything-but-the-notes) that follows the app
  live, so only the look and the flow are KaraokeMachine's. The tab shown is kept in the address
  (`#songs`), so a reload comes back to it.
- **The song library's page wears the same window** (its Library and Songs tabs in the sidebar), as
  KaraokeMachine's library is its owner's page: one stylesheet, the admin page's, serves both
  ([the library's page](library.md#the-librarys-page-is-a-page-of-its-own-in-the-admin-pages-look)).
- **The app's amber, not KaraokeMachine's**: the accent is sm-ui's dark theme's, as the app's own.

## A password of one's own, set on the admin page

**The code the home network is asked for may be replaced by a password the person chooses, on the
admin page's Settings tab (a section, Password, as KaraokeMachine's Access): four to sixty-four
letters, digits or signs of plain ASCII, with no space, typed twice. The app's screen never shows
it. The app's address card gets a New code line that drops it for a fresh six-digit code, the way
back in when it is forgotten** (2026-12-18, the person's: "I can't change the admin password in
the UI, I should be able to"; amends [the API's one
password](#the-app-has-an-api-on-the-home-network-on-every-platform)).

- **Why a password rather than a new random code**: the person asked to choose it, as
  KaraokeMachine's owner does; a code read off the screen each time is what they are replacing.
  Six digits are still a password, so the code the app makes passes the same rule.
- **Set on the page, reset on the app**: typing a password on a television's screen with a remote
  is slow, and the page already has a keyboard. The app's card makes a new code instead (Down, then
  Enter, or a click; Enter alone still closes the card), which is also how a forgotten password is
  undone: whoever is in the room reads the new code, the same trust as before.
- **Never shown, never in the remote's QR**: while a password is chosen the card says one is in use
  rather than showing it, and drops the QR code that makes another app its remote, which packs six
  digits only. A remote finds the app on the home network and asks for the password instead.
- **Changing it signs everyone else out**: the browser that set it keeps it as its cookie; every
  other browser, and every remote, is refused the old one and asked again. A remote forgets a code
  it remembered once it is refused, so it asks rather than failing each time.
- **The song library keeps its made code**: it has no screen to reset one from.

## The codes of the home network stay out of Android's backup

**Android's backup and its copy to a new device leave out the codes of the home network, and take the
rest of the app's settings** (2026-12-31): the code or password of this app's API, its id, the codes
of the apps it controls, and the song library's read token. A code opens a device at home, so it is
not the backup's to hold, and a restored app is another device: it makes a code and an id of its own,
and asks the codes of the others again.

- **They are in files of their own**, on every platform: `codes/home-network.json` beside
  `settings.json`, and `library/tokens`. A backup rule names files and folders, not parts of one.
- **An older build's settings are parted at the first start**, with every code kept. If an older
  build runs after that, it makes a new code, which wins when the newer one runs again.
- **A folder rather than one file**, so a file that did not parse, kept aside, stays out too.

## The app is its own remote: the same screen, with no notes

**The app on a phone, a tablet or a computer can control another PianoMachine on the home
network: it shows that app's song screen and song list with the app's own widgets (the title row
and its tabs, the panels, the Lanes and Parts panels, the Stage's lanes and the bottom bar), each
press a route of [the API](#the-app-has-an-api-on-the-home-network-on-every-platform), and an empty
box where the notes fall** (2026-12-14, the person's; built 2026-12-15, see [the remote's
notes](../architecture/remote.md)). It becomes the way to set up a screen across the room;
[the admin page](#an-admin-page-on-the-home-network-sets-up-everything-but-the-notes) stays,
for a device without the app.

- **Why**: the remote is used while playing, between two passes of a phrase, so a setting has to
  be one quick touch on a widget the hand already knows. The admin page, laid out as the app is,
  still answers as a web page: its controls, its drags and its touches go through HTML's limits
  and a webview's quirks (no dialogs, a scroll that takes a drag, a layout redone in CSS), and
  feel slower than the same controls on the app. Drawn with the app's own widgets, the remote
  looks and answers as the app does, and nothing on it is learned twice.
- **A mode of the same app, not a second app**: one install on every device, one set of words,
  updated together, as Pocket [became the app's compact
  layout](foundations.md#one-app-laid-out-for-the-screen-it-is-on-pocket-becomes-the-full-apps-compact-mode)
  rather than stay an app of its own. The song list offers it; while it controls another app it
  opens no song of its own and makes no sound.
- **What it shows**: everything that makes sense without the song's notes. The title row (the
  song, the MIDI tags, *All parts | Stage*, the parts band's button, the tabs), Practice, View,
  Settings and Views, the Lanes and Parts panels with their colors, lights and switches, each lane
  of the Stage as its box with its letter, name and header, standing as the app's do and moved
  and resized as Arrange does, the bottom bar with the time and the seek bar, and the song list
  with its search, filters and favorites.
- **What it does not**: no falling notes, keyboard, staff, lyrics, chords or parts band dashes,
  on any lane or in All parts. A lane's box is empty, in the lane's colors. The lights say what
  sounds, from the API's `sounding`.
- **The app controlled is the one state**, as for the page: the remote sends each change, the
  app applies it as if pressed on its screen, and every remote, page and the app's own screen
  follow it live. The remote shows a press at once and takes the app's answer when it comes, so a
  touch never waits on the network; where they differ, the app's wins.
- **The panels are the app's description of them, drawn with the panels' own widgets**: a
  setting added to the app is on the remote with no code of its own, as on the page. The Stage
  and the Lanes and Parts panels are drawn from the Stage the API gives, through the same layout
  of lanes the app stands its own in.
- **Everything the remote does is an API route**, as everything the page does is: no route of
  its own, so the page, a script and the remote can each do what the others do. What only the
  app's own screen may press (the bank file, the views folder, Bluetooth, the address card) is
  not on the remote, and nothing on it picks a path.
- **It connects by a QR code**: the address card shows a second code beside the page's, a
  `pianomachine://` link with the address and the six-digit code, which a phone's or a tablet's
  camera opens in the app as it opens [a favorites or views
  link](#a-favorites-folder-or-a-songs-views-go-to-another-device-by-qr-code), and a computer reads
  with its own camera. One code cannot serve both: a browser opens the page's address, the system
  only hands the app a link of its own scheme. Typing the address and the code stays for a device
  without a camera. The app it controlled is remembered and found again, and an app switched off is the
  normal case, said on the screen, not a failure. *Since 2026-12-15 [the remote finds the apps on
  the home network](#the-remote-finds-the-apps-on-the-home-network-and-asks-a-code-once), and the QR
  code is one way in of three.*
- **The routes over HTTP and server-sent events, no WebSocket** (2026-12-15, measured on a
  Google TV Streamer): a divider's step answers in 6 to 23 ms and play or pause in under 40, so a
  drag with one request on its way glides. A WebSocket carrying the same routes was held in
  reserve for a drag that stepped, and is not needed; see [the remote's
  notes](../architecture/remote.md#measured-on-a-television).
- **While it controls another app, the remote speaks that app's language** (2026-12-15), for
  every word it draws: its own (the tabs, the bottom bar, the song list's chips and hints, the
  Lanes and Parts panels, its cards) as well as the panels and MIDI tags the app describes. The
  described panels are the app's words, in its language, so a remote speaking its own beside them
  made one screen of two languages (*Pistas* and *Prática* beside *Practice*, *Speed* and *Out:
  built-in*); one screen is said in one language. It follows the app's language as it changes, a
  language it has no catalog for read as [a `locale` setting is](#the-app-speaks-a-language-chosen-in-it)
  (the system's, else English), and on leaving its own comes back. The remote's own choice is
  never written for it.
- **Each lane's box says what the lane is set to** (2026-12-15, the person's): its switches on
  and its settings with their values, as its "⋯" lists them, and a light by its name while its
  parts sound. The box has no notes, and a setting seen without opening a menu is a setting
  checked between two passes.
- **All parts is the app's screen's alone** (2026-12-15, the person's): its button switches the
  app controlled and is lit here, but the remote keeps its Stage, whose lanes are what it sets up;
  one box of every part, with no notes, showed nothing to touch.
- **The app's screen can be made to follow the remote** (2026-12-15, the person's): a
  right-click on a panel's tab opens or closes it there too, and a part picked or a lane unfolded
  in the Lanes and Parts panels is picked or unfolded there as well, so the person at the
  instrument sees what the remote is pointing at. A left click on a tab stays the remote's, so
  the remote can open a panel without covering the notes across the room.
- **What still holds from [There is no phone remote](#there-is-no-phone-remote)**: a screen
  within reach is driven on its own screen, and nothing there gives way to the remote.

## The remote finds the apps on the home network, and asks a code once

**The song list's Remote lists the PianoMachines on the home network: an app found is picked, and
connected to at once when its code is known, else its code is typed once and kept by the app's
id. An app listening on the home network announces itself over mDNS, as KaraokeMachine's
machine does, and answers a sweep of the network's addresses; the QR code and the address typed
stay** (2026-12-15, the person's; amends [It connects by a QR
code](#the-app-is-its-own-remote-the-same-screen-with-no-notes)).

- **Why**: the remote is real now, and reading a QR code off a television across the room, or
  typing its address, is the slow part of starting it. The address is the network's to find;
  the code is what proves someone is in the room, so it stays a thing read off the screen.
- **The code is never announced** and the discovery route never gives it: they say the app's id,
  its device's name and its version, what a list needs and what a QR code would show anyone in
  the room anyway. The code is typed once, from the app's *From a phone* card, and kept with the
  app's id, which the app makes at its first start and sends in its state; an app found again at
  another address (a new lease) is connected to without asking. Approving a remote on the app's
  own screen, which would ask for nothing typed, was weighed and left for later: it needs a route
  open to the network that changes something, and a prompt over the notes.
- **Two ways to find, one list**: mDNS (`_pianomachine._tcp`) where multicast works, and a sweep
  that asks each address of the remote's own network (a /22 at most, nearest first) for `GET
  /api/v1/discover` at its own API's port, as KaraokeMachine's remote sweeps for an iPad's
  machine. iOS drops multicast without an entitlement Apple grants only after review, so an app on
  an iPad or an iPhone neither announces nor browses; the sweep finds it, and lets its remote find
  the others. A network that blocks multicast is found the same way.
- **`/discover` answers without the code** (reverses [There is no `discover`
  route](#the-app-has-a-control-api-on-the-loopback-address-only), whose reason, nothing to
  discover, no longer holds): it says only what the announcement says, so it opens nothing the
  network could not already hear.
- **Only while needed**: the remote looks only while its list is open, and an app announces itself
  only while it listens on the home network. A checkout's runs and tests open no mDNS socket
  (`PM_NO_MDNS`, as KaraokeMachine's `KM_NO_MDNS`), since Windows asks its firewall about every new
  build.
- **Named by the device**: a computer's name, an Android device's model (`Google TV Streamer`),
  so a home with two apps tells them apart, with the address beside it. A name of the person's
  choosing is not offered yet.

## The app speaks a language chosen in it

**Every word the app shows comes from a message catalog, in US English and Brazilian Portuguese,
as the Package Builder's pages do** (2026-12-02): Fluent catalogs (`pm-locale`), one beside each
crate whose code says the words. **Ctrl+L, on either screen, opens the list of languages**, each
named in itself (`Português (Brasil)`, not "Portuguese"), after a first line that follows the
system's. The choice takes effect on the next frame, with no restart, is said in the language just
chosen, and is remembered (`locale` in `settings.json`).

- **The app's language belongs to whoever sits at it**, as KaraokeMachine's television language
  belongs to its room: one setting, not a page's cookie. **Unset, it is the system's** first
  preferred language that has a catalog, else English, so a Portuguese system speaks Portuguese
  from the first start with nothing chosen. A tag no catalog answers to reads as unset: a
  hand-edited file cannot stop the app starting.
- **A key and not a menu**, because the app has no menu bar; the keys sheet and the song list's
  footer name Ctrl+L, in the language spoken, so it is found by somebody who cannot read the rest.
- **What is data is never translated**: song titles, artists, part names written by a curator,
  port names, and errors the system words. The key caps (Space, Shift+O) stay as printed on keys.
- **A sentence already said stays as it was said**: a notice on screen, or a problem found at the
  start, keeps its language until it is said again.
- **Not yet translated**: the command line's usage and errors, which are for a terminal.

## The instrument names can stay in English

**The General MIDI instrument names that name a part ("Electric Bass (pick)", "Drums") are said
in the app's language, or kept in their original English, as a setting of their own**
(2026-12-02): `display.translate_instruments` in `settings.json`, translated by default, switched
in the app with **Ctrl+Shift+L**, which says which in a notice.

- **Apart from the app's language** because many players know the instruments by their English
  names, the ones printed on their keyboard's sound list, whatever language they read the rest in.
  So it is a switch, original or translated, and not a third language to choose.
- **What is translated is a name that is a General MIDI name**: the names `pm-song` gives a loose
  file's parts or a song played by channel, and a curated part left with the name the Builder
  suggested, which is the same name. The ` 2` that tells a second one apart is kept. A name a
  curator wrote ("Melody", "Piano") is data and stays as written.

## The click that brings the window to the front also acts

**A click on the window while another one is in front acts on what it lands on, as well as bringing
the window forward** (2026-12-03). SDL drops that click by default on every desktop it runs on
(Windows, macOS, X11 and Wayland), so a button or a key had to be clicked twice after switching
from another program, and the first click looked broken. The app has nothing a stray click could do
harm with that a second click would not, so the click goes through.

## A lane's settings are inside it, unfolded

*Replaced by [the Lanes panel as where a song is played](#the-lanes-panel-is-where-a-song-is-played-parts-is-its-configuration) and [lists for choices](#a-choice-of-more-than-two-values-opens-a-list) (2026-12-12, as the lanes work built them).*

**A lane's header in the Lanes panel keeps its number, its name and three pictures: Show/Hide,
Mute and Solo. A lane of chords' bass key, what the lane shows and Rename are buttons on one
line inside the lane, unfolded, over its parts, lined up at the right under the header's** (2026-12-05). What a lane shows was a text button on
the header, then a second one for the bass; with Rename beside them the header no longer fitted
the slim panel or a tablet, and every new lane setting would have made it worse. Show, Mute and
Solo are switched while playing, so they stay one click away; the others are set once for a song.
Each is a button that steps through its values, as on the header before, the Bass button's words
in the tiny size so it stays small; a line of a setting each, words at the left and a choice at
the right, was tried the same day and took too much room. A settings sheet behind a gear on the header was weighed and turned down: another layer
over a panel, for no room the unfolded lane does not already have. A lane of chords says so after
its name, in the accent, so a folded lane still tells what it shows.

## All parts is always in part colors, and Colors is only for the lanes played

**All parts (the every lane, and each box of its grid) always colors its notes by part; the
Colors choice colors only the lanes played, and All parts never changes it** (2026-12-06;
replaces [the left-click's colors](#the-keys-for-parts) in The keys for parts). Once All parts
became a lane of its own beside the player's, switching the one global choice to part colors repainted the player's own lanes too, which had been set up
in pitch or octave colors to read the notes by. The two sides now each keep the colors they are
for: All parts tells the parts apart, which only part colors can do with every part falling, and
the player's lanes keep the colors chosen for them. Nothing is switched, so nothing has to be put
back when All parts ends, and Ctrl+Tab no longer has colors to restore.

## Pocket's screens: the song list, All and the lanes

*From 2026-12-12 these screens are what [one app laid out for its screen](foundations.md#one-app-laid-out-for-the-screen-it-is-on-pocket-becomes-the-full-apps-compact-mode) becomes on a small screen: they hold as the compact mode's.*

*Its lanes (one or two, the Parts dialog, the four roles) become [the full app's, up to three in a
shape](#pockets-lanes-follow-the-full-apps-one-lanes-dialog-up-to-three-lanes-in-a-shape) (2026-12-12); the three screens and the rest hold.*

**[PianoMachine Pocket](foundations.md#pianomachine-pocket-is-a-second-app-for-playing-along) has
three screens: the full app's song list, All, and the lanes; a song opens in All**
(2026-12-06).

- **It opens on the full app's song list, with nothing left out**: the search, the filters, the
  language chip, Open file and Folder, as [the one list](#the-song-list-is-one-list-searched-as-you-type)
  has them. It is the same code, laid out for a phone's width. On a phone, Open file and Folder
  need the system's own picker; whether SDL's file dialog gives one there is to be tried, and if
  not, files come in through the Files app and Open in, as on the iPad. Recent and Favorites are
  [kept on each device](#recent-and-favorites-are-kept-on-each-device-and-shared-by-the-app-and-pocket), and on a computer shared with the full app.
- **A song opens in All: every pitched part in one lane, on the whole screen**, in part colors,
  with auto-fit's keys and the whole song heard. Under the lane are the bar (play, the time, the
  seek bar), a small lyrics strip and the drums' row of pads. It is the quick look: the whole song,
  seen and heard from the first tap on play, and any line of it played along. It is the full app's
  every lane ([Show every part](display.md#with-no-part-played-nothing-falls)) without its
  [grid](display.md#every-part-can-be-a-grid-a-box-per-kind-of-instrument). The grid was made
  because one lane stacks every part on keys too narrow for any of them, and that holds on a phone
  too; but a box per kind of instrument, each with its keys and its name, does not fit a phone's
  height, and one lane does. Two parts on the same note at once draw one over the other, as in any
  lane of several parts.
- **The lanes are for playing a part yourself: one lane or two, side by side in landscape and
  stacked in portrait, and the small lyrics strip if wanted.** They start as one empty lane,
  as the full app's do with [no part played](display.md#with-no-part-played-nothing-falls). The
  Parts dialog puts parts into the first lane or the second.
- **A part in a lane stays heard, and a switch mutes it for the player to play; a part in no lane
  stays heard, and can be turned off.** These are the full app's four roles (*Shown*, *I play*,
  *Heard*, *Off*), reached through the lanes rather than picked: a phone's parts dialog has room
  for a lane and a switch per part, and starting heard keeps the song whole until the player takes
  a part.
- **Each song's lanes are remembered on the device**, and its lanes screen opens with them the
  next time. They are not [song views](parts.md#a-songs-parts-can-be-saved-as-views-kept-by-the-player):
  nothing is named, exported or moved between devices.
- **A folding menu at the left, on All and on the lanes, holds everything else**: Songs, All,
  Parts, Speed and loop, Transpose, Metronome and count-in, and MIDI and sound. Folded, it leaves
  the screen to the notes; unfolded, it lies over them.
- **Every screen turns, portrait and landscape.** All in portrait has narrow keys (about 11 points
  a white key over a song's sections, [measured](display.md#pockets-all-keeps-its-notes-tall-and-its-keys-narrow-in-portrait));
  the player can turn the phone.

## Pocket's screens take the full app's names: All parts, Stage and Lanes

*The menu's Parts goes with the Parts dialog, into [one Lanes
dialog](#pockets-lanes-follow-the-full-apps-one-lanes-dialog-up-to-three-lanes-in-a-shape) (2026-12-12): the menu reads Songs, All parts,
Stage, Lanes, then the panels; the rest holds.*

**Pocket calls its two song screens *All parts* and the *Stage*, as the full app calls its two
views, and its dialog of each lane's mode and instrument *Lanes*, as the full app's panel of the
same settings** (2026-12-10; renames *All*, *the lanes* and *Lane settings* in
[Pocket's screens](#pockets-screens-the-song-list-all-and-the-lanes) and the entries after it,
whose words otherwise hold). The two screens are the full app's
[two views](display.md#the-two-views-are-all-parts-and-the-stage-and-all-parts-looks-warm), drawn
by the same code, and a person who uses both apps should meet one name for each.

- **The menu reads Songs, All parts, Stage, Parts, Lanes**, then the panels. *Lanes* was the
  menu's word for the Stage, and is now free for the dialog that sets up the lanes, which the
  command line already opened with `--panel lanes`.
- **`--screen all|stage`** names the screen a song opens on, replacing `--screen all|lanes`.
- **The keys stay**: E still switches between All parts and the Stage. F1 and F2 do not choose
  them as in the full app, where they are the title row's; Pocket has no title row.
- **The code keeps its names** (`pm_pocket::all`, `pm_pocket::lanes`), as the full app's kept
  `every` for All parts.

## Pocket's All: the lane over the pads, the lyrics and the bar, the menu at the bar's end

*Holds as the compact layout's All parts since [Pocket was retired](foundations.md#one-app-on-every-device-the-screen-chooses-the-orientations-and-pocket-is-retired) (2026-12-12).*

**All is the every lane on the stage, and under it, in order, the drums' pads, a strip of the
lyrics one line tall and the full app's bar (play, the time, the seek bar), the folding menu's
button at the bar's left end; in landscape the lyrics stand beside the bar. The window's safe area
is kept clear, and a song plays at once, with no count-in** (2026-12-06).

- **No title row.** A phone's height is what runs short (the title row and the bar took 36% of an
  iPhone's in landscape, [the phone research](../research/phone.md#the-space-from-the-layout-code)),
  and the song's title is read once, not while playing: the unfolded menu shows it at its top.
- **The menu's button is at the bar's left end**, not over the notes. Over them it would cover the
  lane's label and its leftmost keys' notes; in the bar it is in the row the thumb is already on,
  and the bar has the room, as Pocket's bar leaves out the full app's loop, speed and back-to-the-
  start buttons (Speed and loop come in the menu). Unfolded, the menu lies over the notes from the
  left edge with the notes dimmed beside it; a tap beside it, Esc or the button folds it. Its items
  are a list the screen lays out in order, so Parts, Speed and loop, Transpose, Metronome and
  count-in, and MIDI and sound are added as items.
- **In landscape the lyrics share the bar's row**, the bar on the left 45% (at least 320 points)
  and the line on the rest: a separate strip would take another sixth of the stage's height, about
  40 of 300 points, where the notes have only about 200. In portrait, where height is plentiful,
  the strip is a row of its own over the bar. A song without lyrics has no strip.
- **The safe area is kept clear**: the lane, the strip and the bar are laid out inside the window
  less the system's insets (the Dynamic Island's band and the home indicator's), and only their
  backgrounds reach the edges. On a desktop the insets are none, unless `--safe-area` or `--phone`
  fakes them ([the window's form](#a-windows-size-and-touch-sizes-can-be-chosen-for-a-run)).
- **The drums' row is always under the lane** when the song has drums (the full app's "drum tracks
  always" on), as the decision on Pocket's screens puts it under the lane.
- **Play starts the song at once, with no count-in**: All is the quick look at a song, heard from
  the first tap. The count-in comes back with the menu's Metronome and count-in, for the lanes.
- **Back to the songs pauses the song**, as the full app's ‹ Songs does; the menu's All, or the
  song list's way back, returns to it where it was.

## Pocket's lanes: the Parts dialog, a panel at a time, each song's lanes kept on the device

*Its Parts dialog, its two lanes, its number keys and what a song's file holds become [one Lanes dialog and up to three lanes in a shape](#pockets-lanes-follow-the-full-apps-one-lanes-dialog-up-to-three-lanes-in-a-shape) (2026-12-12); the panels, the count-in, the keys but the numbers, and a file a song hold.*

**Pocket's lanes are one or two lanes of the parts the player puts there in the Parts dialog,
side by side in landscape and stacked in portrait. The menu opens the Parts dialog and four panels
of the full app's controls, one at a time; each song's lanes are kept in a small file of their own
on the device, by the parts' names and programs, and opened with next time** (2026-12-06).

- **The Parts dialog lists every part with three places, 1, 2 and None, and its role.** A part in
  a lane shows *Shown* (heard, and seen to follow) and its button mutes it to *I play*; a part in
  None shows *Heard* and its button turns it *Off*. These are the full app's four roles
  (`pm_display::Role`), the place and the button standing for its Play and Mute switches and its
  lanes. Moving a part between a lane and None puts it back to heard, so a part is never off in a
  lane nor waiting silent outside one; moving it from lane to lane keeps its mute. Every part
  starts in None and heard: the song is whole until the player takes a part.
- **There are two lanes while a part is in lane 2**, one otherwise; a part put in lane 2 makes
  it. There is no count of lanes to set: on a phone a third lane's keys would be too narrow to
  play, and an empty second lane would only take half the stage.
- **The dialog lies at the right over the notes, at most 440 points wide**, a row per part with
  its picture, its name, the places and the role, on one line where it is wide enough and the name
  over the rest on a phone in portrait; the lyrics' switch heads it when the song has lyrics. It
  scrolls, by the wheel or a finger's drag, and a tap on the notes beside it closes it. The Parts
  item opens it over the lanes, from All too: parts are put in lanes where the lanes are seen.
- **Speed and loop, Transpose, Metronome and count-in, and MIDI and sound are the full app's
  Practice and Settings panels' rows** (`pm_display::Sheet`), laid out by the same code with every
  control a finger's size, one panel at a time at the right. Their switches are kept in
  `pocket-settings.json` as the full app keeps its own: the metronome, the count-in, the click's
  volume, the lyrics, the note timing, the MIDI level, the bank, the folded sections. The speed,
  the loop and the transpose are the song's and start again with each song, as in the full app.
- **A panel stops above the bar**, so play, the seek bar and the menu's button stay in reach with
  it open.
- **The count-in is heard on the lanes only.** All is the quick look and plays at once
  ([Pocket's All](#pockets-all-the-lane-over-the-pads-the-lyrics-and-the-bar-the-menu-at-the-bars-end));
  the lanes are for playing a part, where a bar of clicks to come in on is what the full app gives.
  All hears the whole song; the lanes hear the parts as the dialog set them.
- **MIDI and sound has the output (the built-in sound or a port), the input, thru, the volume
  sent, fewer messages and the bank** (choose a file, the bundled bank, Colombo's download), as
  the full app's Settings, when Pocket is built with MIDI; without it, the bank and the note
  timing. Keys held on a keyboard light the lanes' keys, as in the full app.
- **The keys are the full app's where it has them**: Space or Enter play, Home, the arrows, `-` and
  `=` the speed, Up and Down the transpose, A, B and Backspace the loop, M and Shift+M the
  metronome and the count-in, `[` and `]` the click, L the lyrics, and with MIDI O, I, T,
  Shift+O and Shift+I. A part's number steps its place (None, lane 1, lane 2) and Shift with it
  mutes it, from All too, which then shows the lanes; P opens the Parts dialog, E goes between
  All and the lanes, Tab folds the menu, Esc closes what is open, then goes back.
- **A drum part is drawn only in a lane**, in tracks of its own as the full app draws it; the
  pads' row is All's.
- **Each song's lanes are a file `pocket-lanes/<song id>.json` beside `pocket-settings.json`**,
  the song id being the hash of its MIDI bytes, as the full app's [views are kept
  by](parts.md#a-songs-parts-can-be-saved-as-views-kept-by-the-player). It holds each part's name,
  program, lane and mute, and is written at every change. Read back, each part kept is matched to
  the song's first part not yet matched with the same name and program, in order: a package edited
  in the Package Builder can keep a song's bytes and change its parts, and a part number would then
  put the wrong instrument in a lane. A kept part nothing matches is dropped, and a new part starts
  heard in None. A song put back as it started deletes its file, and a file that does not read
  starts the song as new.
  - *Why a file a song, not a list in `pocket-settings.json`*: the settings file is written whole
    at each change of a switch, and a player who sets up many songs would make it grow with each;
    a file a song is written alone, at once, and a broken one loses one song's lanes.
  - *Why not the full app's views*: views are named, exported and chosen; these are only where the
    player left the song. A run that keeps no settings (`PM_SETTINGS` set and empty) keeps no
    lanes either, and a screenshot keeps none.

## Pocket keeps its own settings, and shares the songs, banks, Recent and Favorites

*Replaced by [one app laid out for its screen](foundations.md#one-app-laid-out-for-the-screen-it-is-on-pocket-becomes-the-full-apps-compact-mode) (2026-12-12): one program keeps one settings file; Pocket's is read once into it.*

**PianoMachine Pocket keeps its own settings file, `pocket-settings.json` beside the full app's
`settings.json`, with its own window and language; the data folder, with the packages, the folder
of loose songs and the downloaded banks, is the full app's, and on a computer so are Recent and the
favorites folders** (2026-12-06).

- **One data folder**, because the songs and the banks are the same files for both apps: a
  package installed in one is listed in the other, and Colombo is downloaded once.
- **A settings file of its own**, because each app writes its whole file whenever the person
  changes something, from what it read at the start: two apps open at once on one file would each
  undo the other's changes. And much of the full app's file is its own screens' (lanes, panels,
  views), while Pocket's window is a phone's shape where the app's is a desktop's.
- **Recent and Favorites are shared with the full app on a computer** (2026-12-06, later the same
  day), in `song-lists.json`, which both apps change one edit at a time on a fresh read and read
  again when it changes: see [Recent and Favorites are kept on each
  device, and shared by the app and Pocket](#recent-and-favorites-are-kept-on-each-device-and-shared-by-the-app-and-pocket). On a phone or a tablet
  each app's container keeps its own. They were Pocket's own at first:

  > Recent and Favorites are Pocket's own too. They are kept on each device as habits there, and a
  > phone has only Pocket; on a desktop with both apps, the favorites move between them by export
  > and import, as between devices. Sharing them would need a file both apps lock or merge, which
  > nothing else needs.

  A person starring a song in one app expects it starred in the other, so the file both apps lock
  and merge was made.
- **On a device the file is in the app's container**, as the full app's is on the iPad.
- **If Pocket gains a kind of view, its files are its own**, never the full app's views folder or
  view files (2026-12-06). Pocket's screens are laid out for a phone, so a view saved by one app
  would be wrong in the other, and each would overwrite what the other saved. Its lanes are kept
  apart already, in `pocket-lanes/`.

## Pocket's controls: desktop rotation, part families, lane settings, View panel, and lyrics position

*Its Lane settings dialog becomes part of [one Lanes dialog](#pockets-lanes-follow-the-full-apps-one-lanes-dialog-up-to-three-lanes-in-a-shape),
each setting a list (2026-12-12); C opens that dialog, and the rest holds. When [Pocket was retired](foundations.md#one-app-on-every-device-the-screen-chooses-the-orientations-and-pocket-is-retired) (2026-12-12) the part families came to the app as **F** and a tap on a compact All parts; the desktop rotation key did not.*

**Pocket gains desktop orientation toggling, part-family cycling on All, a Lane settings dialog, the
full View panel, and top-by-default lyrics positioning** (2026-12-06; amends Pocket's All and
Pocket's lanes above).

- **Desktop portrait/landscape toggle (`Ctrl+R`)**: on desktop, `Ctrl+R` swaps the window's width
  and height on any screen (song list, All, or lanes), keeping `--phone` safe-area insets in step,
  so desktop users and developers can switch orientations without dragging the window edge.
- **All parts cycles part families**: clicking or tapping the stage on All (or pressing `F`) cycles
  through every part, then each distinct `PartKind` family present in the song (Keys, Guitars, Bass,
  Drums, etc.), and back to every part, while keeping the whole song heard.
- **Lane settings dialog (`C`, menu *Lane settings*)**: toggles each lane's visibility (Show/Hide),
  Mute, and Solo, and configures its mode (`Notes`, `Chart`, `Parts`), chord instrument (`Keys`,
  `Guitar`, `Ukulele`, `Staff`), slash chord bass, and staff clef. Settings are saved per song
  alongside the parts in `pocket-lanes/<song id>.json`.
- **View panel (`V`, menu *View*)**: exposes `pm-display`'s View sections in Pocket's sheet layout
  (lyrics, falling notes, color schemes, chords, keyboard auto-fit, guide lines, grid, drum pads),
  saved in `pocket-settings.json`. Fresh Pocket installs still default `every_grid` off so All opens
  as one lane.
- **Lyrics position (top or bottom, default top)**: `display.lyrics_position` (`top` or `bottom`,
  default `top`) lets the player place the lyrics' strip at the top of the screen above the notes or
  at the bottom over/beside the bar. On All and on the lanes, the lyrics switch controls whether the
  strip is shown.

- **Language panel (menu *Language*)**: exposes the Settings panel's Language section (app language
  picker and translated/original instrument names), and `Ctrl+L` / `Ctrl+Shift+L` work on every
  screen.

## A window's size and touch sizes can be chosen for a run

**Both apps take `--window WxH` (in points), `--touch on|off` and `--phone portrait|landscape`, an
iPhone 15's 393×852 or 852×393 with the touch sizes, for a run and for `--screenshot`; none is
remembered** (2026-12-06). **`--safe-area L,T,R,B` fakes a safe area in points, and `--phone`
fakes an iPhone 15's: 59 at the top and 34 at the bottom in portrait, 59 at either side and 21 at
the bottom in landscape** (2026-12-06), so a screen that keeps the safe area clear is drawn as an
iPhone would leave it; `--safe-area 0,0,0,0` after `--phone` draws the whole screen. The
iPhone's numbers are its documented insets (both sides in landscape, as iOS keeps both clear
whichever way the phone is turned), not measured on a device. Only a screen that reads the safe
area keeps it clear: Pocket's All does, the full app does not yet. The touch sizes were chosen at compile time, by the platform, and a
screenshot drew at the desktop's 1280×720, so a phone's screen could only be worked out, not seen
([the phone research](../research/phone.md#a-first-step)). With these, every screen Pocket gains
is drawn and checked at a phone's size in both orientations on the desktop, before a phone runs
it. Whether text input brings up an on-screen keyboard stays the device's: a desktop window drawn
with a finger's sizes still has a keyboard. Pocket's window opens, the first time on a desktop, at
the iPhone 15's size in portrait, and where it was left after that.

## The Lanes panel is where a song is played; Parts is its configuration

*A song opens with no panel open since 2026-12-14, the parts band over the Stage being where its
parts are found ([the decision](display.md#all-parts-is-an-onoff-button-beside-the-parts-bands-and-a-song-opens-on-the-stage)).
The rest holds.*

**The Lanes panel comes first: in the title row, on Tab, and open when a song opens (over All
parts, as today). Each lane is a card (its letter badge, its name, a badge for what it shows
that opens its settings, I play, Solo and Hide, its parts inside it, and *Add a part*), then
*New lane*, then the parts on no lane under *Not on a lane*, each with its lane chip. The Parts
panel becomes the song's configuration** (Solo, Mute, color, timeline, lane chip, by channel, the
chord part, the lyrics' tune) (2026-12-12; built in phase 1 of
the lanes work; replaces [a lane's settings inside it, unfolded](#a-lanes-settings-are-inside-it-unfolded)).

- **Why**: while playing, the person reaches for lanes, not parts; and a part's place is set where
  its lane is. With the parts on no lane listed under the lanes, nothing needs the Parts panel
  while playing.
- **One button for a lane's settings**: the line of stepping buttons inside an unfolded lane took
  a whole line of the panel and grew with every setting. A badge saying what the lane shows
  ("Notes", "Chart · Guitar") opens all of them in one list, and a folded lane still says what it
  shows.
- **A lane reads as a lane**: a stripe and a badge in its color, its parts indented inside the card
  and drawn as the Parts screen's rows are, so which parts are on which lane is plain.
- **A part's lane chip opens *No lane*, the lanes by letter and name, and *New lane*** with the
  letter it would take. *A dedicated lane, of the song's chords or of the lyrics, is left out,
  since parts cannot go there ([the
  decision](display.md#the-songs-chords-and-the-lyrics-are-dedicated-lanes), 2026-12-13; it was
  listed dimmed before).*
  *No lane* comes first (settled 2026-12-13), so it stays in the same place however many lanes
  there are, rather than moving down as lanes are made.
- **New lane opens a list** (settled 2026-12-12): the song's parts, then *Chords*, then *Lyrics*.
  A lane of notes exists only while a part is on it, so it is made with its first part; it shows
  the letter it would take, and is dimmed with six lanes.
- **A lane not made yet does not look like one** (2026-12-13): *New lane*, the button and the item
  in a lane chip's list, leads with an outline of its letter's badge, in that letter's color, with
  a **+** in it. A filled badge read as a lane already there, listed beside the lanes that are.
- **Rotate goes** (settled 2026-12-12), with Alt+`]` and Alt+`[`: it moved every lane's parts to the
  next lane, which lettered lanes that keep their letters no longer allow; phase 2's *Arrange*
  swaps two lanes' places instead.
- **The chord part moves to the Parts screen** (settled 2026-12-12), as a list, from the View
  panel's stepper: it is a setting of the song's parts.
- **Page Up and Page Down stay where the player is** (settled 2026-12-12 while building phase 1):
  with the Lanes panel open, the cursor's part is selected there and its lane's card unfolds, as
  [a part picked on the screen](#the-keys-for-parts) already was; with any other panel or none,
  the Parts panel opens on it. Opening Parts from the Lanes panel would throw away the panel the
  song is played from for a part it already lists.
- **By channel moves to the View panel** (2026-12-13; from the Parts panel's foot): *Parts by
  channel*, the last row of *Lanes and grid*, for a packaged song. It is seldom wanted, closer to a
  look at how the file is made than to setting a song up, and at the foot of the panel every song
  is set up from it read as something to set, which confused. C still switches it.
- **A part's lane chip list ends in *Set as chord part*, under a line** (2026-12-13), on the Parts
  and the Lanes panel alike: checked while the part is the song's chord part, when a click on it
  goes back to Auto; dimmed for a part that names no chords. The chord part is a setting of a part,
  and the chip's list is where the part is already in reach, without going to the Chord part group
  at the Parts panel's foot, which stays. The line sets it apart from where the part goes, which
  the rest of the list is about. The phone's Lanes sheet leaves it out, as it leaves out the chord
  part.
- **Chords and lyrics no lane shows are listed under the parts on no lane** (2026-12-13): the
  chords while no lane shows them, and the lyrics for a song with them while no lane shows them,
  each with the chip a part on no lane has, a click on which makes a lane showing it. *Not on a
  lane* then says everything the song has that the Stage does not show, not only its parts. Where
  a part has its number, each has a square in a color with a picture: blue with stacked note
  heads for the chords (the chords' blue), pink with a speech bubble for the lyrics (the sung
  line's note), as do *Chords* and *Lyrics* in *New lane*'s list, which led with nothing.
- **Edit, a pencil in the header, shows or hides what makes and fills lanes** (2026-12-13): each
  lane's + (*Add a part*, below), *New lane* and *Not on a lane*. Off, the panel is the lanes and their parts
  alone, which is what a player looks at once the lanes are set up; a part's lane chip still
  moves it. With no lane yet the panel is edited whatever Edit says, and Edit is dim, since a lane
  is made only from there. On at first, so a new player sees how lanes are made, and remembered.
  The slim panel is wider by a button to keep it; Pocket's sheet has it beside Close, and keeps
  *Shape* on a row of its own while it is off, as the shape makes no lane.
- **A lane's letter badge swaps its letter with another lane's** (2026-12-13): a click opens a
  list of the other lanes, headed *Swap letters with*; the one picked and this one trade letters,
  each keeping its name, settings, parts and unfolding, and so trade places on the stage, whose
  boxes are by letter, and colors. **Why**: the letter is what places a lane and colors it, so
  it is how a lane is moved to where another stands without arranging the boxes again. Offered
  with two lanes or more, editing or not, as it makes nothing.
- **A lane's *Add a part* is a + in its header, while editing** (2026-12-13; it was a line under
  its parts): left of I play, a picture alone, opening the same list, which is headed *Add a part*
  to say what it does. A part goes on a lane without unfolding it, and an unfolded card is its
  parts alone, a line shorter. Dim with every part on the lane. A lane of chords with no part has
  it too, and no chevron: it unfolds only to its parts.
- **A lane made or filled from the panel unfolds** (settled 2026-12-12 while building phase 1):
  *New lane* with a part, a lane chip's choice and its right-click unfold the part's lane's card,
  so the part is seen where it went.
- **A right-click on a part's lane chip, or a long press on a touch screen, puts the part alone on
  a new lane** (settled 2026-12-12 while building phase 1), on the Lanes and the Parts panel alike:
  moving one part clear of the rest is the common case, as the chip's right-click was before the
  letters.
- **Ctrl+Tab, or a long press on the Lanes button, clears the Stage** (settled 2026-12-12 while
  building phase 1; the long press was on Parts' button while Parts came first): it hides the
  panel open and All parts, and the next one brings back what it hid; with nothing hidden, it opens
  the Lanes panel, as Tab does.
- **Alt+`[` and Alt+`]` do nothing** (settled 2026-12-12 while building phase 1): with Rotate gone
  they are left inert rather than falling through to `[` and `]`, so a press from habit does not
  change the click's volume.

## A choice of more than two values opens a list

**Every setting that steps through three or more values on each click opens a list instead, under
its button, the current value checked; a tap picks and closes it. On/off switches stay switches**
(2026-12-12; built in phase 1 of the lanes work). A button that steps
hides what the other values are and how many clicks away the one wanted is, and was the main
complaint about the lane's settings. A list for on/off too was weighed: it adds a tap to every
switch for nothing a switch does not already show.

**A list is for a choice among named values** (settled 2026-12-12). A number stepped up and down
(the speed, the transpose, the click's volume, a size, a level, the timing) stays a stepper: its
value is on the button and the next one is plain. A choice already drawn as segments, every value
on the screen at once (the color scheme, the lyrics' position, when the screen stays on, the
chords on the lanes), stays as it is. Lists replace what stepped through named values: a lane's
settings, a part's lane, and the chord part. Pocket's dialogs took lists when phase 3 replaced
them with [one Lanes dialog](#pockets-lanes-follow-the-full-apps-one-lanes-dialog-up-to-three-lanes-in-a-shape); Pocket had no other
button stepping through named values, so nothing else changed there (settled 2026-12-12).

## A right-click on a lane on the Stage opens its menu

**A right-click on a lane on the Stage, or a long press on a touch screen, opens a menu there,
hung from the pointer: the lane named, its I play, Solo and Hide ticked while on, and under a line
the rows of its settings list on the Lanes panel, Rename and Remove lane included** (2026-12-14).
A lane's settings were only on its card in the Lanes panel, so changing one meant opening the
panel, finding the card, and closing the panel again to have the Stage back; the lane on the
Stage is where the player is already looking. The menu is the panel's settings list, built by the
same code and answered by the same clicks, so the two never drift apart; a row with a **›** opens
its values in the menu's place, as on the panel. The switches come first because the card that
holds them is not on the screen, and a lane of chords or of lyrics has Hide alone, as its card
does. Hide stays in it although it takes the lane off the Stage: the Lanes panel shows it again.

A right-click keeps its older meanings where they are more particular: on a part's picture in a
lane's label it still solos the part, and on a drum pad it still solos the drum; anywhere else on
the lane, from its label to the foot of its keys, it opens the menu. All parts and a box of its
grid are no lane, and have none. A menu for the lane alone, without the settings, was weighed and
turned down: the settings are what the person asked to reach.

**Each lane has a "⋯" button at the top right of its falling area that opens the same menu at a
click or a tap, on every device** (2026-12-14). On the iPad the long press was the only way in,
and nothing on the lane said it was there; a button is seen, and a tap is quicker than a hold. It
stands at the right, across the lane from its label, so it covers no more of the notes than a
corner: a dark square the notes show through, three light dots on it, as tall as the label's chip.
The label stops short of it, and a lane too narrow for both keeps its label and has no button, the
right-click and the long press still opening the menu. The last chord, where it is named in that
corner, moves left to end short of the button rather than under it. It is shown on desktops too, as the same
screen runs there and a button is easier to find than a right-click; not while arranging, where a
box is moved and not opened, and not on All parts, which has no menu. A button beside the lane's
name was weighed and turned down: the name and the parts' pictures after it change length, so the
button would move, and it would sit over the notes the player reads first.

## Pocket's lanes follow the full app's: one Lanes dialog, up to three lanes in a shape

*Holds as the compact layout's since [Pocket was retired](foundations.md#one-app-on-every-device-the-screen-chooses-the-orientations-and-pocket-is-retired) (2026-12-12).*

**Pocket takes the full app's lanes: parts on lanes A to C or none, I play on the lane, lanes of
notes, chords or lyrics, in one Lanes dialog with the parts in their lanes and *Not on a lane*
under them; the lanes stand in a shape picked from a list, turned with the phone, with no
dragging** (2026-12-12; built in phase 3 of the lanes plan; replaces the
Parts dialog of [Pocket's lanes](#pockets-lanes-the-parts-dialog-a-panel-at-a-time-each-songs-lanes-kept-on-the-device)
and the Lane settings dialog of [Pocket's
controls](#pockets-controls-desktop-rotation-part-families-lane-settings-view-panel-and-lyrics-position)).

- **Three lanes, not two**: three still fit a phone in landscape and stacked in portrait, and the
  six shapes for three lanes are a short list. More would leave keys too narrow to play.
- **A shape turns with the phone**: every split flips its direction, so *A over B beside C* in
  portrait is *A beside B over C* in landscape, and one layout serves both.
- **Shapes only**: dragging boxes on a phone's screen, over the notes, is fiddly and rarely
  wanted; the list is enough.

Settled while building phase 3 (2026-12-12):

- **The dialog is the full app's Lanes panel laid out as a sheet** (`pm_display::LanesLayout::sheet`):
  at the right over the notes, at most a phone wide, every control a finger's size, scrolling by
  the wheel or a finger, its lists hung from the buttons that open them. Its header is its name
  and Close; the full app's pin, slim, views, unfold-every and Arrange buttons are not there, as
  Pocket has no side panels, no views and no dragging. A lane's card starts unfolded; its header
  folds it.
- **No Rename**: a lane is its letter and color on a phone, and naming one would bring up the
  on-screen keyboard over half the screen for a label the badge already gives. A lane shows
  *Lane* after its letter.
- **Shape is a button beside New lane, with two lanes or three**, drawing the shape the lanes
  stand in as the Stage shows it now; its list draws every shape the same way, the one in use
  checked, and a pick stands the lanes in it. With one lane there is nothing to pick.
- **The shape is kept in landscape terms**, one layout a song: a stage wider than tall draws it as
  kept and a taller one turned, and a new lane halves the largest box along its longer side,
  measured as in landscape. So a phone turned does not change what was picked.
- **P and C both open the Lanes dialog**: they opened the Parts and Lane settings dialogs, which
  it replaces, so neither key a player learned goes dead. The menu's Lanes opens it over the
  Stage, from All too.
- **The number keys are the full app's**: a part's number puts it on a lane or takes it off,
  Shift with it its own Mute, Ctrl its Solo, Alt the next lane and Alt+Shift a new one; from All
  they show the Stage. A part keeps its own Mute and Solo beside its lane's I play and Solo, as in
  the full app, and `--mute` sets a part's own Mute.
- **The lyrics' switch leaves the dialog**: L and the View panel show or hide the lyrics' strip,
  and a lane of lyrics, made from New lane, is the dialog's.
- **A song's file takes the full app's lanes** (`pocket-lanes/<song id>.json`, its second form):
  each lane by letter with its settings, each part's lane and its own Mute and Solo, matched by
  name and program as before, and the shape. A file of the old form starts the song as new: lanes 1
  and 2 and the four roles do not say which lane a player plays, and setting the lanes again takes
  a few taps.
- **`--lane` names lanes by letter, A to C** (`--lane A:1`); a number is refused with a message
  naming the letter form, as the full app's `--lane` refuses one.
- **How far ahead the Stage shows follows its shortest box**, as All's follows its height, so the
  notes stay tall enough to read in a box of three.

## The compact layout keeps Pocket's menu and sheets

**On a compact screen ([one app laid out for its
screen](foundations.md#one-app-laid-out-for-the-screen-it-is-on-pocket-becomes-the-full-apps-compact-mode))
the full app has Pocket's folding menu in place of the title row, with Pocket's items, and each
item opens what Pocket's opened, as a sheet over the notes; what Pocket's menu did not hold is
left out there, and stays in a larger window's panels** (2026-12-12; built in milestone 2 of
the one-app plan, recorded in [the app's notes](../architecture/app.md#the-compact-layout)).

- **The threshold is measured**: compact where the window, less its safe area, is narrower than
  the title row's least (every tab and both sides of the view switch as pictures, the star, ‹ Songs
  as its arrow, 96 points of the title), or where three lanes in the app's own shape would leave
  one under 231 × 220 points (three octaves at Pocket's narrowest playable key, 11 points; a
  second and a half of notes falling at 130 points a second over the keys). Measured with a
  finger's sizes, every phone is compact either way up and a 7-inch tablet (600 × 960) is whole
  either way, which is where Android's own line for a tablet falls; with a mouse's, a window under
  about 640 × 480.
- **The menu reads Songs, All parts, Stage, Lanes, View, Speed and loop, Transpose, Metronome and
  count-in, MIDI and sound, Language, Updates**, as Pocket's. The title row's keys still work: a
  tab's key opens its sheet, Practice's on Speed and loop, Settings' on MIDI and sound.
- **Practice is three sheets and Settings three**, as in Pocket: one control a sheet is what fits
  a phone's height without scrolling past the bar.
- **There is no Parts sheet**: the Lanes sheet lists every part, on a lane or not, with its lane
  chip, which is what Pocket's phone needed; Parts' key opens Lanes. Left out on a compact screen:
  a part's color, Solo, timeline and the by-channel switch, the chord part and the lyrics' tune
  (Parts); the views folder, the control API and when the screen stays on (Settings); Views (the Lanes panel's bookmark); and Arrange, whose place on the
  Lanes sheet is *Shape*.
- **A song opens on the notes, with no sheet over it**, as in Pocket: on a phone the Lanes sheet
  would hide most of them. In a larger window it opened with the Lanes panel until 2026-12-14,
  and with no panel since.
- **Tab folds and unfolds the menu** there, as in Pocket, since there is no title row whose first
  panel it would open; Esc folds the menu before it closes anything else.

## The full app keeps the compact layout's choices, and takes Pocket's settings in once

*Pocket's settings are no longer read since [nothing of Pocket's is carried
over](foundations.md#nothing-of-pockets-is-carried-over-no-upgrade-from-it) (2026-12-13); the
compact layout's choices hold.*

**The compact layout's own choices are keys of `settings.json`: the lyrics' place
(`display.lyrics_position`, Pocket's key, offered in the View sheet on a compact screen only) and
the window, which stays the one rect the app already keeps. `pocket-settings.json` is read into
`settings.json` once, where the app holds no value of its own; the lyrics' place is Pocket's
whatever the app's file says** (2026-12-12; built in milestone 3 of
the one-app plan, recorded in [the app's notes](../architecture/app.md#the-compact-layout)).

- **The lyrics at the bottom are the compact screen's**: a larger window shows them at the top, in
  the screen's row, as before; the choice is kept and comes back when the window is small again.
  At the bottom they are laid out as Pocket's strip: over the bar, or in landscape, when one line
  without chords, in the bar's row beside it.
- **One window, not one a layout**: the compact layout follows the window's size, so a window
  closed small opens small and compact, and one closed large opens whole. A second rect, kept for
  the compact layout, could only disagree with the first about which window to open. Pocket's
  window is taken only where the app has kept none, on a computer that ran Pocket alone.
- **What the app's file holds stays the app's**: its file is written whole, so a key it holds is
  one its person used, or the default of one they never changed; either way, the full app is the
  program they keep. Pocket's fills only the gaps: the language where the app follows the system,
  the bank where the app has none chosen, every key on a computer that ran only Pocket.
- **The lyrics' place is the exception**: before this, the full app's file held `top` as a
  default it offered no choice of, so only Pocket's value is anyone's choice.
- **The song lists are not taken**: Recent and the favorites already live in `song-lists.json`,
  shared by both programs; what Pocket's file kept of them from before is Pocket's to move.
- **Once, marked in the file** (`pocket_read`), not each start: until milestone 4 both programs
  run, and a change made in Pocket afterwards is Pocket's own. The marked file is written at once,
  so the mark holds even if the person changes nothing; Pocket's file is left in place, as its
  lanes are.

## The Parts panel's header holds Color by; the part timelines are the View panel's

**The Parts panel's header holds Color by, a palette whose list picks how the notes are colored
(Pitch, Part, Octave), in the place the timelines button had; the part timelines are a switch in
the View panel's Lanes and grid section** (2026-12-13). G still shows and hides them, and they stay
on at first.

- **Why Color by here**: setting up the parts is when the colors matter, Part above all, which tells
  the parts apart on the lanes; the View panel's Colors was a panel away. A list, not a button that
  steps through the three, as [a choice of more than two values opens a
  list](#a-choice-of-more-than-two-values-opens-a-list).
- **Why the timelines go**: whether the timelines show is set once and kept, a setting like the
  View panel's others, not something reached for while working on the parts; it took header room a
  button used often deserves.
