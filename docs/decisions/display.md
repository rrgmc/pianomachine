# The screen

> Product decisions, each with the reasoning that produced it: what the product must do, and why
> it is that way. Part of [`docs/decisions/`](README.md); how the thing is built is in
> [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md).

## Only the parts being played are drawn

**The notes of the parts the player plays fall; the accompaniment is heard but not drawn**
(2026-11-30). Drawing everything would bury the player's notes under the rest of the song. Muting
does not change what is drawn; see
[Playing a part and muting it are separate switches](parts.md#playing-a-part-and-muting-it-are-separate-switches).

## A part is no longer hidden

**A part can no longer be hidden** (2026-12-02; until then a right-click on the Mute box muted it
and hid it, its notes falling nowhere while not played, the box crossed). Hiding only changed what
was drawn for a part not played, in watch mode; since one part is always played, watch mode is not
reached from the parts list, so hiding did nothing a player could see but cross the box. The
right-click went to [the mouse buttons' common meaning](interface.md#the-keys-for-parts). Watch
mode itself went on 2026-12-03 ([with no part played, nothing
falls](#with-no-part-played-nothing-falls)), and hiding stays gone: a part's role says what falls.

## With no part played, nothing falls

**When the player plays no part, the lanes show no notes** (2026-12-03; replaces watch mode,
which drew the part in focus, and before 2026-12-01 every note of the song, dimmed). A song opens
with its busiest part played, so an empty screen is something the player asked for, part by part;
drawing a part they had just taken off the screen read as the switch not working. The lanes keep
their keyboards and stand empty. A
lane whose own parts are none of them played was already drawn empty, so this is the same rule
with nothing left out.

- **Every part can be taken off the screen** (2026-12-03): the last part played is no longer kept,
  so *Heard* and *Off* are refused on no part, and no notice is needed. Until then one part always
  fell ([the layout](interface.md#one-layout-for-the-mouse-and-for-touch)).
- **With Show every part on and no part played, the every lane takes the whole width**
  (2026-12-03). The parts' own lanes would all be empty beside it, each an octave of dimmed
  keys; the one lane that has notes gets the room instead. It is the quickest way to watch a
  whole song: Show every part, and no part played.

## All parts toggles between the whole song and the selected lanes

**All parts is a toggle between the whole-song view and the player's selected lanes, never drawn
beside them** (2026-12-07; replaces [beside the lanes](#every-part-can-be-a-grid-a-box-per-kind-of-instrument)
and the three-state All parts button from 2026-12-03/04). Showing the All parts grid or lane beside
the player's own lanes—often alongside a pinned panel—made the layout confusing and cramped on both
desktop and tablet screens, and hid the whole-stage view behind a right-click or touch long press.
Now **All parts** is a plain two-state toggle: on, it takes the whole stage (as the grid or one
lane, with no player lanes and no lyrics lane beside it); off, the player's selected lanes take the
whole stage.

- **Assigning parts never closes All parts** (2026-12-09; a song opens on the Stage since
  2026-12-14, see [All parts is an on/off button](#all-parts-is-an-onoff-button-beside-the-parts-bands-and-a-song-opens-on-the-stage); replaces the 2026-12-07 auto-close and
  its **Auto-close All parts** setting from 2026-12-08): a song opens with no part played and All
  parts on, and giving parts *I play* or *Shown*, the first included, leaves All parts on; the
  player switches to the Stage themselves (F2, the title row's switch). Closing it on the first
  part pulled the player off the whole-song view in the middle of picking several parts, and a
  setting to stop that only moved the annoyance; one rule with no setting is simpler. A setting
  still in `settings.json` is ignored.
- **Toggling All parts off with no part played shows empty lanes** (2026-12-07), matching
  [with no part played, nothing falls](#with-no-part-played-nothing-falls).
- **No lyrics lane beside All parts** (2026-12-07; amends the lyrics entry below): while All parts
  is on, it takes the whole stage on its own, and the lyrics lane appears only on the lanes view
  (lyrics still draw in the row above the stage when shown).
- **The parts band is not All parts beside the lanes** (2026-12-14): see [the parts
  band](#the-stage-can-show-a-parts-band-a-row-per-part-a-few-seconds-long). It has no keys
  and no falling notes, and its height is capped. It picks parts out, and nobody plays from it.

## The Stage can show a parts band, a row per part, a few seconds long

**A strip across the top of the Stage, the parts band, has a thin row per part of the song: a
light, the part's picture and name, the lane it is on, and its notes over the last 1.5 seconds
and the next 6, scrolling toward a *now* line** (2026-12-14). All parts was mostly used to find
which part plays what the player hears, but while it shows, the Stage is hidden, so putting a part
on a lane showed nothing of what that did. All parts beside the lanes was taken away because it
crowded the screen ([above](#all-parts-toggles-between-the-whole-song-and-the-selected-lanes)).
The band is much smaller: finding a part asks only who plays now, who comes in next and the shape
of their notes, not a keyboard.

- **No piano roll.** A note is a short dash as long as the note, set higher or lower in its row
  by its pitch within the part's own range, so a tune still rises and falls while a pad holds
  and a drum part ticks. Time runs across rather than down, so the band never passes for a lane,
  and each row has room for its name.
- **It shows the moment, not the song.** The parts' timelines in the Parts and Lanes panels
  already show the whole song. The band is the few seconds around now that the timelines cannot
  show.
- **The rows keep the parts' order** (the Parts panel's), never sorted by what plays: a row that
  moved would move what the player is about to click. A part silent for the whole window keeps
  its row, its name dimmed.
- **Its height is capped, at a quarter of the Stage, and a song of many parts takes columns
  first** (the player's choice, 2026-12-14). One column of rows while they fit, then two, then
  three, as long as a column keeps room for a name and a timeline. Then the rows thin down to a
  line of text, and only then does the band scroll. Width is cheap on a computer's screen, and
  height is what the Stage plays in.
- **No drums** (2026-12-14): a drum kit or an unpitched percussion part has no row. Its dashes
  only tick, and they never help tell which part plays a tune.
- **A click on a row picks the part**, as its notes do on All parts, so the Lanes panel opens on
  it and it can go on a lane while the Stage shows. **Holding the mouse button on a row sounds
  that part alone until it is let go**: hearing it settles which part it is faster than reading
  the band. Nothing of that solo is kept.
- **Each row has a lane box, which a click opens** (2026-12-14): the lane's badge for a part on
  one, an empty box for a part on none. The list is the Lanes panel's own for a part: *No lane*,
  each lane and *New lane*. Choosing lanes from the band was the point of it, and an empty box
  says where to click.
- **A right-click on a row soloes its part, and only that part** (2026-12-14; it put the part on
  a new lane until then): soloing a row takes every other part's Solo off, and a right-click on
  the one soloed takes its Solo off. On a touch screen a long press does the same. Listening to
  one part after another is how a part is found; two soloed at once would hide which one sounds.
  It is the parts' own Solo, so the Parts panel shows it and the song keeps it.
- **It shows whenever the Stage has no lane, whatever the switch says** (the player's choice,
  2026-12-14). With no lane the Stage is empty and the band is the only way to choose from it.
  With lanes, a remembered switch, on at first, decides: the title row's *Parts band* button
  beside All parts, F1, `--parts-band` and the API's `PUT /stage/band`. If it were off at first,
  the band would vanish the moment the first part went on a lane, in the middle of picking
  several. Hidden with no lane, it stays hidden for that song only.
- **Its switch is a button on the title row, not a row in the View panel** (2026-12-14; a View
  panel row, with P, was tried first and never released): the band is reached for while a song
  is set up, as All parts is, and a switch in a panel was not found.
- **Not on All parts**, which shows every part already, and **not on a compact screen** (Pocket),
  which has no room for it.

## All parts is an on/off button beside the parts band's, and a song opens on the Stage

**The title row has two on/off buttons left of the rule, Parts band and All parts, each lit while
it is on, in place of the two-sided *All parts | Stage* switch; every song opens on the Stage,
with All parts off** (the player's choice, 2026-12-14; replaces [the
switch](#the-two-views-are-all-parts-and-the-stage-and-all-parts-looks-warm) and opening on All
parts). All parts was mostly used to find which part plays a tune, and [the parts
band](#the-stage-can-show-a-parts-band-a-row-per-part-a-few-seconds-long) now does that over the
Stage. All parts became something looked at now and then, so it is an on/off button like the
band's, and a song opens where it is played.

- **Parts band first, then All parts** (the player's choice, 2026-12-14), All parts by the rule.
  **F1 shows or hides the parts band, F2 turns All parts on and off**, in the buttons' order; E still turns All
  parts on and off. The API's `PUT /stage/every` and `PUT /stage/band` set them, and the admin
  page has the same two buttons.
- **The band's button on All parts goes back to the Stage with the band shown**, as the band only
  shows on the Stage.
- **A song opens on the Stage whatever its last setup was**, with or without lanes: with none,
  the band is over it.
- **A song opens with no panel open** (the player's choice, 2026-12-14; it opened with the Lanes
  panel since 2026-12-12): the band is where a new song's parts are found and put on lanes, so
  the Lanes panel beside it only narrowed the Stage. A click on a band's row still opens the
  Lanes panel on its part, and Tab opens it.
- **Narrow windows drop the band's words, then both words, then the band's button**: F1 still
  shows or hides the band, and All parts' picture stays.
- **A click on the lit side no longer puts the side panel away**: that came with the switch
  (2026-12-12), and an on/off button's click turns it off. Ctrl+Tab still clears the screen of
  panels.
- **A right-click on All parts, a long press on a touch screen, clears the screen as Ctrl+Tab
  does, and so does one on Lanes** (the player's choice, 2026-12-14). A touch screen had lost its
  way to the whole Stage with the switch's second click: the long press on Lanes that also did it
  was nowhere a player would look. A tap on All parts still only turns it on and off.

## The two views are All parts and the Stage, and All parts looks warm

*The two-sided switch became two on/off buttons, Parts band and All parts, on 2026-12-14: see
[All parts is an on/off button](#all-parts-is-an-onoff-button-beside-the-parts-bands-and-a-song-opens-on-the-stage).
The names, the warm look and the edge hold.*

**The view of the player's own lanes is named the Stage, and the title row switches between All
parts and the Stage with a two-sided switch, *All parts | Stage*; All parts is drawn on a warm
background edged in the accent, the Stage on the cool dark it always had** (2026-12-09; amends
[All parts toggles](#all-parts-toggles-between-the-whole-song-and-the-selected-lanes) and its
lit button in [the title row](interface.md#show-every-part-is-a-picture-in-the-title-row-left-of-parts)).
Both views fill the same room with lanes of falling notes over keys, and the only difference was
the All parts button lit in yellow, far from where the eyes are: it was often hard to tell which
view was showing. Naming both sides of the switch says where one is and where a click goes, and
the color of the whole area says it without reading anything.

- **Stage**: where the player performs; it pairs with *All parts* and is short enough for the
  title row. Where the words mean the area between the bars in both views, they call it *the
  screen* (2026-12-09).
- **All parts first, then Stage**, in the order of their keys, F1 and F2, with Parts' F3 after
  them ([the F keys](interface.md#f1-to-f7-are-the-title-rows-buttons-and-shift-with-f1-to-f4-colors-the-notes)).
- **The side showing is filled in the accent, Stage's as much as All parts'** (2026-12-10;
  was the Stage's side in the chosen gray): the switch is one control, and a lit side that
  changes color with the view read as two different kinds of lit. The edge and the warm
  background still tell the views apart.
- **A warm background, not a bright one**: the stage behind All parts and the room between its
  boxes are the Stage's darks warmed toward the accent (`EVERY_STAGE`, `EVERY_GAP`), and the
  back behind its notes (`EVERY_BACK`) as light as it was but warm rather than blue-gray, so the
  notes, always in part colors, look the same on it. A 2-point edge in the accent runs around the
  whole screen while All parts shows.
- **Narrow windows keep both sides as long as they can**: words with pictures, then words alone,
  then pictures alone (the four squares; the Stage a box over a row of keys); only where even the
  two pictures would crowd the title does the switch fall back to the one All parts picture, lit
  while it shows.
- **A click on the side already showing closes the side panel open, and the next opens it again**
  (2026-12-12): with a panel open, the falling notes are narrowed beside it, and closing it to
  see the whole screen meant finding its own close button; the side of the switch already lit did
  nothing. Now it puts the panel away and brings back the same one, so the player can glance at
  the full screen and return. Clicking the other side only switches views, as before, and F1 and
  F2 still only choose. A new song forgets the panel put away.
- **Pocket's All parts is warm too**: it is drawn by the same screen as the full app's, so its
  All parts and its Stage read apart the same way, and since 2026-12-10 they share the full app's
  [names](interface.md#pockets-screens-take-the-full-apps-names-all-parts-stage-and-lanes); Pocket
  has no switch or edge, as its menu says which screen is up.

## In All parts, a part on a lane has its lane's color in its picture's corner

*The lane's color is its letter's, and the square carries the letter where it reads ([lanes lettered A to F](#the-lanes-are-lettered-a-to-f-and-a-lane-keeps-its-letter), 2026-12-12). A part is marked while it is on a lane, whatever its lane's I play.*

**In All parts, each part's picture in a box's label, or over the every lane, has a small square
in its lower right corner, in the color of the lane it is on, while it is played (Play or Shown);
a part on no lane has none** (2026-12-10). All parts shows every part, so without it the screen
could not tell which parts are already on the Stage, or where. The lane's color is the one its
number box has in the Lanes panel, so the mark also says which lane. The Stage's own labels show
only parts on their lane, so they carry no mark. Pocket's All is drawn by the same screen and has
the marks too.

## A song opens on the whole song

*It opens with no part on a lane, and with [the Lanes panel](interface.md#the-lanes-panel-is-where-a-song-is-played-parts-is-its-configuration) open beside All parts rather than no panel (2026-12-12, as the lanes work built it; with no panel again since 2026-12-14, [over the Stage](#all-parts-is-an-onoff-button-beside-the-parts-bands-and-a-song-opens-on-the-stage)), and `0` no longer acts on the cursor's part but [takes every part off its lane](parts.md#a-part-goes-on-a-lane-or-on-none-and-the-lane-says-who-plays-it); the rest holds.*

**A song opens with no part played, Show every part on beside the lanes, and so the grid**
(2026-12-04; replaces opening with the busiest part played, below). Opening a song is mostly
looking at it first: what instruments it has and how they play together, before choosing what to
learn. With nothing played the every lane is alone on the screen, and drawn as the grid, a box
per kind of instrument; playing a part brings its lane in beside it. The notes are colored by
part, as when Show every part is turned on by a click, and the colors before come back when it
ends. The cursor still starts on the busiest part, so Enter and `0` act on it, and its box is
framed while the Parts panel is open. Reset goes back to the same parts; it leaves the panels as
they are. A view put back keeps its own roles.

- **The grid and its full speed are on at first** (2026-12-04; both switches stay in the View
  panel and are remembered).
- **Every new song opens with no panel open**, whatever panel was open over the one before
  (2026-12-07; replaces opening with the Parts panel, from 2026-12-04): All parts takes the whole
  body, so the song is seen whole and at full size before anything is set up. Tab opens the Parts
  panel when it is wanted. The same song regrouped by channel keeps its panel.

## Every part can be a grid, a box per kind of instrument

*The grid of All parts holds. What this entry says of the player's own lanes (rows of lanes, the fixed 4 × 4 grid and its cell numbers, the lane picker, the row heights and Equal boxes) is replaced by [lanes lettered A to F](#the-lanes-are-lettered-a-to-f-and-a-lane-keeps-its-letter), [what a lane shows](#a-lane-shows-notes-chords-or-lyrics) and [a layout of boxes split in two](#the-lanes-stand-in-a-layout-of-boxes-split-in-two); until that layout was built the lanes stood in one row, each as wide as its keys (2026-12-12, as the lanes work built them; the layout since phase 2). A box per kind of instrument is replaced by [a box per part](#a-box-per-part-not-per-kind) (2026-12-13).*

**A switch draws Show every part as a grid: a box per kind of
instrument, each with its own keys** (2026-12-04). On one lane every part shares one keyboard
over the whole song's range, so the bass, the pianos and the strings stack on keys too narrow for
any of them, told apart only by color. A box per kind gives each its own keyboard fitted to its
own parts (its own auto-fit too), and its name over it, so the arrangement reads as its sections.

- <a id="a-box-per-part-not-per-kind"></a>**A box per part, not per kind** (2026-12-13; replaces
  a box per kind of instrument, all the pianos in one box and all the basses in another, of
  2026-12-04). A kind with many parts, five strings or three guitars, put them back on one
  keyboard told apart only by color: the very thing the grid was made to end, moved into a box.
  A box per kind was chosen because a 16-channel song would be sixteen boxes too small to read,
  but the grid has since learned to live with many small boxes: a box is only as wide as its own
  keys, which for one part are narrower than for its family, and a small box's keys shrink to a
  strip so its notes keep the room. Most songs have few parts, and for them a box each is better
  outright: the box says the part's name, a click in it picks that part, and a part on a lane
  marks the one box.
  - **The boxes stand in the Parts panel's order**: by kind, the keys first, and within a kind in
    the order the parts first play, so a family's parts stand together and still read as a
    section.
  - **A box is named after its part**, cut short to leave its picture room, and drawn over the
    notes rather than on a chip: a part's name can be long, and a solid chip as long hid the
    notes falling under it. The name is outlined in dark so it reads over a note of any color,
    and it and the picture sit on a faint band the notes show through. The drums' box keeps its
    kind's name on a chip, as it holds every part of drums.
  - **The drums stay one box**: their hits fall in tracks, not on keys, so parts of drums share
    them without crowding.
  - **A part with no melodic note has no box**, and a song of a single melodic part keeps the
    one lane, which shows the same, unless it has drums and they have a box (below): then it is
    a grid of two.
  - **A song of many parts is read a family at a time**: [one family
    alone](interface.md#pockets-controls-desktop-rotation-part-families-lane-settings-view-panel-and-lyrics-position)
    (F) is drawn as the grid of its own parts, each in its box with the whole stage to share,
    where the grid is on and the family has two parts or more with melodic notes; otherwise it is
    one lane of them, as before. The family's grid keeps no row of drum pads, as its lane kept
    none.
- **The drums are a box of their own, last in the grid, their hits
  falling in tracks onto pads at its foot, as on a lane of drums; a remembered switch, on at
  first, turns them back into the row of pads below** (the View panel's *Drums in the grid*,
  Shift+D, `--grid-drums`; 2026-12-09, amending the row of pads of 2026-12-04). The row was
  chosen for the players who are not looking at the drums, but PianoMachine is for any
  instrument, and drummers use it too. The grid is what a song opens on, and in it every kind
  showed its notes coming except the drums, which only flashed: a drummer could not read the
  groove ahead, and the tracks that do show it needed the drum part played on a lane of its own
  first, which is a setup made before anything has been seen. So the box is there at first, and a
  pianist who would rather have the room turns it off once.
  - **A box like the others, not the width of the grid**: the box of 2026-12-04 was dropped
    because a short last row gave it the whole width of the grid. Boxes now take the width their
    keys use, no more ([below](#every-part-can-be-a-grid-a-box-per-kind-of-instrument)), so the
    drums' box is as wide as any other and stands where the arrangement puts it.
  - **The parts with drum notes and no melodic note are the box**, whatever kind their program
    names: the box is a lane of drums only while no melody falls in it. A part with both keeps
    its melodic box, and its hits light the pads as before.
  - **Its pads are drawn as the row's are**: a box's pads are as short as its keys, so each shows
    its drum's name where it reads and its picture where it does not, rather than a tall pad's
    stripe, picture and name squeezed. They are a pad per drum sound, as the tracks over them are.
  - **The row of pads under the grid goes while the box shows**: the box has pads of its own, and
    two rows of the same pads would say the same thing twice.
  - **So does the screen's own row, whatever *Drum pads always* says** (2026-12-09; until then
    the switch still drew it under the grid): the grid shows the whole song, and the box already
    shows its drums, so a row across the foot repeated the box's pads a hand's width below them
    and took a line from every box. The switch still draws the row under the lanes and beside a
    lane of drums, where nothing else shows the drums.
  - **The box is there with the drums played on a lane too**, as a melodic kind's box is with its
    part played: the grid is the whole song, whatever is played beside it.
  - **Not in Pocket**: Pocket's All keeps the drums' row under its lane
    ([Pocket's All](interface.md#pockets-all-the-lane-over-the-pads-the-lyrics-and-the-bar-the-menu-at-the-bars-end)),
    where a phone's height is what runs short, and its View panel has no switch.
- **With *Drums in the grid* off, the drums are a row of pads across the foot of the grid, with
  nothing falling into them** (2026-12-04, the only way until 2026-12-09; a strip of tracks down
  the left of the boxes since 2026-12-05, a box of their own since 2026-12-04). The grid is where a player looks for the part to play, and the drums are the
  one kind most of them are not looking for: as a box they filled a short last row the width of
  the whole grid, and as a strip they took a third of its width the whole height of it. Neither
  earned the room. A pad lights while its drum is being hit, which is all the grid needs to say
  the drums are there and what they are doing. A part with only drum notes takes no box, as
  before.
  - **A band one line of text tall, and no taller**: the row is the height of a readable label
    with a little room around it, so the boxes keep nearly all of the grid. A pad shows its
    drum's name where the name reads across it at four fifths of its size or better, and the
    drum's picture where it does not, since a shrunken name reads worse than the picture does. A
    pad is a dark shade of its drum's own color until a hit lights it, so the row reads as the
    kit laid out in order even while nothing plays; the stripe and picture a tall pad carries
    have no room here.
  - **At the foot, not the head**: pads sit under what falls into them everywhere else in the
    app, so the eye finds them where it expects them, and the boxes' own keyboards are the same
    kind of thing on the same line.
  - **A pad per drum, the six tracks, however wide the row** (2026-12-14; it was a pad per drum
    sound, thirteen, wherever each was wide enough to read): thirteen pads one line tall split the
    hi-hat and the toms three ways each into names too close to tell apart at a glance, while the
    row is there to show what the kit is doing, which the six drums do. It is what a lane of drums
    and the drums' box show unless asked for every sound. A pad mutes or solos its drum with a
    click, as any pad does.
  - **The row is there whatever *Drum pads: always* says** (2026-12-04): a grid that hid the
    drums entirely would be read as a song without them, and a band of pads costs the boxes one
    line of text. Asked for by that switch, [the screen's own row](#drums-are-a-row-of-pads-and-fall-in-tracks-only-on-a-lane-of-their-own)
    spans the width under the grid and the lanes played alike, and the grid draws none of its
    own.
- **A box's keys are shorter than a stage's, and its notes narrower** (2026-12-04). A box is read
  to find which instrument a part one hears is on, so what has to be seen in it is notes going
  down, not the keys under them or the letters on either. The keys of a box take an eighth of its
  height rather than the stage's fifth, and a white key stays capped against that height, so the
  notes are narrower as well. A key or a note too small for its name simply loses the name: the
  letters are the first thing a box gives up, the falling notes the last.
  - **A small box gives up its keys before its falling notes** (2026-12-04; a fixed floor of 36
    pixels the same day). A box too short for a comfortable keyboard is lifted toward one, but
    never past a fifth of its own height, and below that the keys shrink with the box to a strip
    twelve pixels tall. A fixed floor was the wrong shape: in a grid of many small boxes it took
    a third of each one and more, which is exactly the room the notes needed. The keys never
    vanish, since a box with no keyboard under its notes no longer reads as a part's roll.
  - **A box is no wider than its keys need, and the grid no wider than its boxes**
    (2026-12-04). A box's keys are capped against their height, so a box given more width than
    that drew its keyboard in the middle of a band of dark, and the grid wore one such band per
    box. The boxes now take the width their keys use, the grid takes the width its boxes use, and
    the lanes played beside it take the rest. A short last row still shares the width among its
    boxes, but no box past the width its keys need. The grid alone keeps the stage it is drawn
    on: the width it does not use stays empty rather than becoming a lane of its own.
  - **Alone, the grid stands in the middle of the stage** (2026-12-06; until then at its left
    edge). With a panel open whole on an iPad, a grid of six kinds stood left with some 190
    points of dark between it and the panel, and with no panel at all the dark was wider still.
    The width left over is now split on either side of the grid, as a lane's keyboard stands in
    the middle of its lane, and its row of drum pads stands under it. The boxes were not widened
    to fill it, as Pocket's lanes are: the full app caps a white key against its height
    everywhere, and a box past its keys would only draw fatter keys than a lane of the player's
    own. Beside the lanes played, the grid stays left, where the every lane stands.
  - **Short keys never make unreadable notes**: a white key is capped against the keys' height,
    so shortening them would narrow the notes without end. The cap holds at the width below which
    a lane calls itself too narrow to read, which a stage's taller keys never reach, so a box
    warns only when it is genuinely narrow.
- **Beside the lanes too** (2026-12-04; only alone the day before): with parts played, the grid
  takes the every lane's place, left of them, an even share of the width with them but at least
  two fifths, since it holds several boxes. Turning the grid off for every lane played was a
  surprise: the switch says how All parts is drawn, wherever it is.
- **A switch, remembered** (the View panel's *All parts as a grid*, Shift+A, `--every-grid`), on at
  first since 2026-12-04 (off the day before); the All parts button keeps its three states.
- **The box of the part under the Parts panel's cursor is framed** as the cursor's lane is, in
  the same blue, inside the box's edges (the boxes have no gap of their own to frame in), down to
  the keys (2026-12-04).
- **On the Stage, the lane of the part under the cursor is framed the same way** (2026-12-13):
  each lane stands in a box of its own, drawn as a stage of one lane, so the frame that marked the
  cursor's lane among the others on one stage never showed there. The quiet gray frame every box
  has turns the cursor's blue, inside the box's edges and around its keys, with more than one
  lane shown, as the grid's boxes are; with the cursor on the Chords or Lyrics line, the lane
  showing them is framed.
- **The lanes can be laid out in rows of their own, as a remembered setting**
  (`--lanes-per-row N|all`, *All* at first; 2026-12-04, set with the grid picker since
  2026-12-05). Side by
  side, every lane shares one width, so four lanes leave each a quarter of the keys. A player
  who wants two wide lanes over two more now sets how many stand on a row, and the rest wrap onto
  rows under it, each row a stage of its own with its own keys, the lyrics still one row over them.
  *All* keeps the one row the app has always had, so nothing changes until it is asked for. The
  setting is the player's, not the song's: it is remembered like the other View choices, and a view
  does not carry it. It is independent of *All parts as a grid*: where the every lane shows
  beside the lanes played, it is the first of them and wraps with them; where it is a grid, the
  grid keeps its place and the lanes played wrap in the room left.
- **In a row of lanes and in a box, a lane of drums is framed inside its edges** (2026-12-09):
  its tracks take the whole width, so a frame just outside them fell off the edge of a box.
- **A lane of drums takes a row like any other** (2026-12-04): the rows shared one strip of
  drum tracks down their left for a day, so that each row would not draw tracks of its own and show
  the drums once a row. With [no strip](#drums-are-a-row-of-pads-and-fall-in-tracks-only-on-a-lane-of-their-own)
  there is nothing to share, and a lane of drums falls in its own row.
- **In a row of lanes, and in a box of the grid, every lane is framed around everything it
  holds**, its keys included, in a quiet gray (2026-12-04). Side by side, one line of keys ran
  across the screen and told the lanes apart; in rows and in boxes a lane meets a different one
  under it or beside it, and the thin line between two lanes was too little to read. The frame is
  drawn only there, so the one-row screen is unchanged.
- **The line notes reach, and the hit line, are drawn over the keys and the drum tracks alone**
  (2026-12-04), not across the room left of a lane, between two lanes or right of the last. A
  line in the dark belongs to no lane, and with the lanes in rows or boxes it ran on past the
  box it was drawn for.
- **The hit line is dashed and green, and the line at the keys stays solid and white**
  (2026-12-04). Both lines were pale gray, and so are the note names, the edge of a hit that
  sounds and much else on the stage, so the line to play on did not stand out from the line the
  notes fall to. Green is used nowhere else on the stage, and the dashes read even on a lane too
  narrow for the color to tell.
- **The grid itself is the shape the lanes stand in, and a click on a cell toggles it**
  (*Grid* in the Parts panel, three cells a side; 2026-12-06; replaces the count and the lanes a
  row of the day before, which replaced the *Lanes* and *Per row* steppers). The lanes were a
  count and a width, two numbers that cannot say which of two shapes four lanes stand in: a row
  of three with one under it, and a 2 × 2, are both *four lanes*. So the picker needed rules to
  turn a click into that pair, and the rules were what the player met: a click on an empty cell
  beside a 2 × 2 took a lane away rather than adding one, because it filled the rectangle
  through that cell. The grid is now held as it is drawn, the lanes on each row, so there are no
  rules left: a click lights a cell, and a click on a lit cell puts it out. The lanes are the
  lit cells in reading order, and a lane's number is its place among them.
  - **Three cells a side**, which is exactly [the nine lanes there can
    be](#busy-parts-can-fall-on-lanes-of-their-own); a lane's number stays one digit and the
    nine lane colors are unchanged.
  - **A row is filled from the left, and no row is empty above a full one** (2026-12-06): the
    lanes are a prefix of the cells in reading order, so there is no hole for the stage to
    reserve room for and no lane standing nowhere. Lighting a cell fills its row out to it, and
    a cell below the last row lands on the first row with nothing on it. Putting a cell out takes
    the rest of its row with it, and the row itself where it was the first cell on it, the rows
    under it staying where they are. So *2 + 2* and a click on the cell beside the first row is
    *3 + 2*, five lanes, and a click on the last lit cell of *2 + 2* is *2 + 1*. The last lane
    standing is never put out.
  - **A row of its own width is a shape the picker can now reach**, which is what the pair could
    not hold: *3 + 1 + 3* is as pickable as *3 + 3*. More than three lanes on one row is still
    never offered, since side by side a fourth lane leaves each a quarter of the keys, which is
    what the rows were added for.
  - **The picker stays open while the shape is edited** (2026-12-04): a shape takes as many clicks
    as it takes cells, and closing on the first would make the second a reopening. The chip closes
    it again, as a click anywhere off it does.
  - **Nothing is said about the shape at all** (2026-12-06; a notice said it once as the picker
    closed, from 2026-12-04, and one was said for every click before that). Three things draw the
    shape as it is picked, the picker, the chip and the screen itself, so a notice could only
    repeat them, and reading one aloud takes a shape that is plain to look at and puts it in
    words: *5 lanes, in rows of 3 + 2* says less than the five lit cells do. The parts moving
    off a lane is the one thing a click can do that none of the three shows, so that notice
    stays (`lanes-grid-moved`), and so does the refusal that names how many lanes are in
    use.
  - **The picker opens from a chip, over the rows** (2026-12-05; it stood open in the panel
    until then, and closed on a click until it became an editor). Even at 106 points a side the picker took
    a part's row and more from a panel that is a third of an iPad's screen, for a control set once
    a song. So the bar is a line: the *Grid* label, and at its right a chip drawing the shape the
    lanes stand in, small. A click opens the picker under the chip, over the rows; picking a cell
    sets the shape and closes it, and a click anywhere else closes it and does nothing more, as a
    click off a menu does. The shape is still read at a glance, since the chip draws it.
  - **The grid bar stays put while the parts scroll** (2026-12-05). It is laid out under the
    header, apart from the rows, so the shape is one click away however far down a long list of
    parts the player is: a song whose instruments are listed below no longer pushes it out of
    reach.
  - **A cell is 32 points on a touch screen, not the whole 44-point touch target** (2026-12-05).
    Nine targets of 44 make a picker 138 points a side, which is wider than the slim panel; 32
    points with a 5-point gap keeps the picker to 106, and a
    tap that falls short lands in a gap and does nothing rather than picking the cell beside it.
    This is the one place in the panel under the touch target, and it is a choice that is undone
    by picking again.
  - **The grid never has fewer cells than the lanes in use; a right-click takes them away all
    the same** (2026-12-05). A click that collapsed every part onto lane 1 would cost a song's
    whole arrangement, and the first answer to it, a grid that kept the lanes it no longer
    showed, hid state the player could not see: a part would sit on a lane that was nowhere on
    the screen. So a left-click on a cell with no room for the lanes in use is refused, saying
    how many are in use, and a right-click on that cell does it anyway, moving the parts off the
    lanes it takes as Alt+`-` does. Nothing is remembered and nothing is hidden: what the grid
    shows is every lane there is. Rotating settles a part past the lanes onto the last one,
    since it trades the places of the lanes drawn.
  - **A shape the picker cannot draw is drawn as the nearest it can**: the flags and a view may
    still carry any count, and the panel approximates rather than refusing to show it.
  - **A lane added or taken away keeps the width the player picked** (2026-12-06; the rows were
    evened out until then): a lane added to a row of three stands under it, *3 + 1*, rather than
    becoming *2 + 2*. The shape is the player's, so what was asked for is what is kept. Only a
    width that cannot hold the lanes in three rows gives way, and then the lanes stay as wide
    as they can.
  - **Each row's height is the player's too: dragged on the stage, or stepped in the picker**
    (2026-12-06). The rows shared the height evenly, so a row of a part being learned was no
    taller than a row of one only watched. The grid now holds each row's share of the height in
    percent, even until it is changed, and a view saves it with the shape. Two ways in, with no
    edit mode: the room between two rows is dragged up or down on the stage (the pointer says
    so over it), which needs no panel open and moves only those two rows; and the picker has a
    line a row with its share and a stepper of 5%, the other rows giving or taking in proportion,
    and *Even* to put them back. An edit mode was weighed and not needed: the room between two
    rows does nothing else, so a drag there cannot be mistaken for a click on a note or a lane,
    and it is grabbed a few points either side of it, more on a touch screen. A row keeps at
    least 10%, since a thinner one has no room for notes to fall in. A shape that gains or loses
    a row is even again, since the shares were for rows that are no longer the same ones; one
    that changes within its rows keeps them. The setting is written once a drag is let go, not
    at every step of it.
  - **The lanes can be equal boxes, as the boxes of All parts are** (*Equal boxes* in the grid
    picker, off at first; 2026-12-06). Off, a lane is as wide as its keys ask, every white key as
    wide as on the other lanes and none wider than the keys' height allows, so a lane changes width
    whenever auto-fit changes its keys and the lanes of a row come out of different widths. On,
    every lane is a box as wide as a cell of the widest row, its keys fitted across it however
    many they are, so nothing moves sideways while a song plays; a short row's boxes are as wide
    as a full row's, centered, as the grid stands its boxes. The rows' heights stay the player's
    either way. It is part of the shape: a view saves it, and it is remembered; a change of shape
    keeps it.
  - **`--lanes-per-row` is a width, not a shape** (2026-12-06): the flag and a settings file
    written before the grid was kept say how wide a row is, and the rows that width needs are
    found once a song is open. *all* is as wide as a row reaches, which is three.
- **The lanes use a fixed 4 × 4 reference grid with no upfront grid configuration** (2026-12-07;
  to be replaced by [a layout of boxes split in two](#the-lanes-stand-in-a-layout-of-boxes-split-in-two)
  and [lanes lettered A to F](#the-lanes-are-lettered-a-to-f-and-a-lane-keeps-its-letter), 2026-12-12;
  replaces the configurable 3 × 3 grid picker, `Alt+-`/`Alt+=`, `--lanes`, and `--lanes-per-row`).
  Configuring grid dimensions before placing parts added friction and required managing empty lanes.
  Instead, the lane picker always shows all 16 cells of a fixed 4 × 4 grid (rows 1–4, cells 1–16
  in reading order; 16 distinct lane colors).
  - **Only occupied lanes appear on the stage and in the Lanes panel**: empty cells and empty rows
    close up automatically. Putting parts in cells 1 and 4 produces one row of 2 boxes (identical to
    1 and 2); cells 1 and 9 produce two rows of 1 box (identical to 1 and 5). Hiding a lane from the
    Lanes panel leaves it listed there while removing it from the stage compaction.
  - **First-time placement opens the 4 × 4 picker; afterward Play/View remembers the lane**:
    clicking **Play** or **View** on a part (or **View** on Lyrics or Chords) that has not been
    placed on a lane yet in the current song opens the 4 × 4 picker so the player picks where it
    lands. Once placed, toggling a part to **Hear**/**Off** remembers its cell so clicking **Play**
    or **View** restores it in one click; switching **Play** ↔ **View** stays one click; clicking
    the lane chip (or re-clicking the active **Play**/**View** button) opens the 4 × 4 picker to
    move it. Occupied cells render bright in their lane color; empty cells render dimmed.
  - **Equal boxes and row heights move to a compact Layout popup in the Lanes panel** (and direct
    dragging of the divider between stage rows stays active).
  - **A standalone Chords row sits in the Parts panel beside Lyrics** (when the song has a chord
    chart), with **View / Off** and a 4 × 4 lane chip, so a chart chord lane can be placed without
    first assigning a part to an empty cell.
- **A lane is drawn because it is there, not because a part stands on it** (2026-12-04; superseded
  2026-12-07 by [the fixed 4 × 4 reference grid](#every-part-can-be-a-grid-a-box-per-kind-of-instrument); a
  lane with nothing on it was left out of the screen until then, though it was still counted).
  How many lanes there are is now the player's own, picked on the grid, so an empty lane is
  room they made and expect to see. Hidden, it made the picker lie twice over: picking a 2 × 2
  grid changed nothing on the screen until a part was moved, and moving a part to an empty lane
  looked like making a lane rather than filling one. Every lane there is, is drawn and shares
  the width; the way back is to cut it on the picker, which costs one click. This holds with the
  drums alone on the screen too (2026-12-04; they kept the screen to themselves until then, the
  other lanes dropped so no keyboard would be drawn for a lane played in none). Dropping them
  collapsed the grid the moment the last melodic part went off, and a drum part moved from one
  lane to the next was not seen to move, since the only lane drawn was its own wherever it
  stood. An empty lane of keys is room the player made, which is as true with drums playing as
  without.
- **A step walks every lane there is, empty ones included** (2026-12-04; it walked only [the
  lanes in use and the first empty one after
  them](#a-lane-chip-walks-only-the-lanes-in-use-and-the-first-empty-one-after-them) until
  then). That cap was written while [a lane with nothing on it was left out of the
  screen](#a-lane-is-drawn-because-it-is-there-not-because-a-part-stands-on-it): walking into
  one meant walking off the screen. Now every lane there is, is drawn, so an empty lane is a
  place the player made and can see, and a step that skipped it would put half the grid out of
  reach of the keyboard and the role button. **Alt** with a number, **Alt+Enter** and a second
  click on *I play* or *Shown* now go 1, 2, 3 and round to 1 in a three-lane grid, whatever
  stands on them. A step still makes no lane: it never reaches past the count the grid picker
  set.
- **A lane chip walks only the lanes in use, and the first empty one after them** (2026-12-05).
  A grid is a room to fill, not a count to step through: in a 3 × 3 grid a chip would otherwise
  walk a part through nine lanes, six of them empty, which is the count the picker was meant to
  take off the player's hands. One past the last in use is always offered, so a click can still
  open the next lane; a right-click still puts a part alone on a new one. This replaces [how many
  lanes there are being set on its
  own](#busy-parts-can-fall-on-lanes-of-their-own) only for where a chip can reach: a click still
  makes no lane. The walk is now the keyboard's and the role button's, not the chip's, since [the
  chip opens a picker](#a-lane-chip-opens-a-picker-of-the-lanes-rather-than-stepping-one-on).
- **A lane chip opens a picker of the lanes, rather than stepping one on** (2026-12-04). The
  lanes there are, laid out as the grid stands them, each cell in its lane's color with its
  number on it and the lane the part is on now ringed; a cell moves the part straight there, and
  a click anywhere else closes the picker and moves nothing. Stepping asked the player to click
  once a lane and count as they went, and with the grid holding up to nine lanes, saying which
  lane to go to is one answer where stepping is several. The cells are the lanes' own colors
  because that is how a lane is read everywhere else, on the stage and on the chip itself, so the
  picker teaches the colors rather than adding a second way to name a lane. It is laid out in the
  grid's shape, not a row of numbers, so a cell says where on the screen the lane is as well as
  which one it is, and it reads as the same thing as [the grid
  picker](#the-lanes-and-the-lanes-a-row-are-set-together-by-picking-a-shape-on-a-grid-picker).
  It opens under the chip, or above it where the chip is near the foot of the list, and only one
  picker is ever open. Every row carries a lane chip, in every density and in the slim panel, so
  the picker opens the same way in all of them; wider than the slim panel, it stands at the
  panel's right edge and reaches out over the notes, as the grid picker may. The cost is that moving a part between two lanes is two clicks where it
  was one: **Alt** with the part's number, **Alt+Enter** and a second click on *I play* or *Shown*
  all still step one lane on, so the quick way is kept for the player who wants it. Only the
  lanes there are are offered, since the picker is for moving a part, not for making a lane: a
  right-click still puts the part alone on a new one, and the grid picker is where lanes are
  made.
- **A box's notes fall as fast as on the whole stage, as a remembered switch** (*Boxes and rows at
  full speed*, the View panel, `--grid-speed`, on at first; 2026-12-04). It covers a row of lanes
  too, which is short for the same reason a box is; one switch answers both, rather than two
  switches for one question. A note takes the lookahead to
  fall whatever the height, so in a box half as tall notes moved half as fast and the song looked
  slowed down. On, each box shows as much less of the song ahead as it is shorter than the stage;
  off, each shows the whole lookahead, slower. Which matters more, the speed the eye is used to or
  seeing far ahead, is the player's to choose.
- The boxes are laid out in rows nearest a shape wider than tall (1.6 to 1), with full rows
  preferred, and a short last row sharing the whole width. The lyrics stay one row over them.
  - **The shape is judged on the box as it is drawn, not on the room it is given** (2026-12-04):
    a box is never wider than its own keys need, and that cap was left out of the choice. Six
    kinds on a wide stage stood two across in boxes trimmed to half the room, a third of the
    screen left dark, and two arrangements often came out so close that the lyrics row or a
    pad row decided between them: a grid that jumped from two across to one as a lane was
    added beside it, for no reason the player could see.
  - **Alone on the screen, width left over counts against an arrangement**, as a share of the
    room. Beside the lanes played, width the grid does not take is theirs, so it costs the
    grid nothing; alone, it is only dark, and an arrangement that fills the stage is worth boxes
    further off the shape.
  - **A box is laid out no shorter than a keyboard and three times that of notes over it.** The
    notes coming are what a box is read for, and a row of boxes too short for them is taken only
    when no arrangement keeps them. This is what caps the rows, rather than a number of rows.
  - **That shortest box is counted in lines of text, not in pixels** (2026-12-04): six of them.
    The window is drawn at the display scale, and the font the app loads is the only thing in a
    stage that says how large a pixel reads to the player. Counted in pixels, the floor asked an
    iPad at twice the scale for half the box, so the grid stood all six kinds of an eight-part
    song in one narrow column there while a computer kept two across.

**Beside the parts' own lanes, the every lane is framed in its own color** (2026-12-04). Its
falling notes looked like any other lane's, so which was the whole song was told only by the
chip's 0. The frame runs around its falling area, down to the line notes reach, as the cursor's
lane's does, thinner and in the every lane's neutral color; the keys stay unframed. Alone
it is not framed: there is nothing to tell it from.

**The area showing every part is backed a shade lighter than the stage** (2026-12-04): the every
lane, and each box of the grid. A frame alone still read as one more lane, since every lane
in a row of lanes is framed too; a different backdrop says the area is not one of the player's
lanes before any number or label is read. The wash is (31, 33, 43) against the stage's
(16, 18, 24): enough to see as its own area, not enough to lift the notes off it.

**A rule divides it from the player's own lanes** (2026-12-04), down the gap between the every
lane's keys and the first lane's, and down the gap between the grid and the lanes beside it;
with no lane of the player's shown there is nothing to divide, and none is drawn. The gap
between two lanes is the same gap wherever it falls, so the edge of the area showing every part
was told only by the backdrop changing. The rule is two pixels of (140, 140, 160), the ink that
divided the drum strip from the keys: the stage already uses it to say that what is left of it is
not a lane.

## One part on the screen, the rest on a timeline

**The screen shows one part at a time, the part in focus, and the rest of the song as a timeline
in the parts list** (2026-12-01). In practice, every part falling on one lane stacked instruments
that are never played together onto the same keys: ten parts' notes over each other say nothing
about any of them. Learning is one part at a time, and the screen should say so. For a few hours
the earlier screen stayed behind a `--view all` option, to try the two in turn; once a click on
the Play heading could show every part, the option was removed (the Play all button does it now).

- **One part is in focus: the parts list's cursor, or, before it has moved, the busiest melodic
  part**, the one with the most notes, so a song just opened shows one clear part rather than
  an empty screen or all of them. Page Up and Page Down, or playing a part, move the focus; so
  does a click on a part's name or its row of the timeline, which selects its line (2026-12-01).
- **With no part played, only the part in focus falls**, and the keyboard fits it. Played parts
  are drawn as before, so playing two hands at once is still two parts played.
- **The Play all button plays every part**, and so draws them all, as the earlier screen did,
  until it is clicked again; see [the keys for parts](interface.md#the-keys-for-parts).
- **Only parts played fall, on any lane** (2026-12-01; until then parts on any lane but the
  first fell there unplayed, as a reference beside the part in focus). A part's lane says where it
  falls, not whether: putting a part on a lane and finding it drawn without its Play box checked
  was one more way for the screen to change without a switch showing it. To keep a part in view
  beside the one learned, play it on another lane; playing changes nothing that is heard.
- **The parts list gets a timeline column: where in the song each part plays, with a line at the
  current moment** (gone 2026-12-02 with
  [the layout](interface.md#one-layout-for-the-mouse-and-for-touch), which keeps the Parts panel
  to one row a part). The rest of the arrangement is still seen (where the strings come in, where
  the guitar drops out) without its notes on the keys.
- **Each bar of the timeline stands as high as how many of the part's notes start there**
  (2026-12-01), on one scale for all the parts, the square root of the busiest stretch's count, so
  a dense drum part does not flatten the rest; a stretch with only held notes is a low bar. An
  on-or-off bar drew a held chord and a run of quick notes alike; notes started per stretch is
  what a player feels as busy, where time sounding would favor long held notes.
- **The line across a timeline at the current moment is a faint green, and is not drawn before
  the song starts** (2026-12-13; on the parts' timelines and the one under the seek bar). It was
  a gray, which beside a part's name read as the text, and at the start stood just before the
  name like a text cursor. The green is the hit line's, which already means *now* on the stage,
  but mixed toward the background as far as the gray was: the hit line's full green was too loud
  for a panel.
- The focus changes only what is drawn, never what sounds or which parts are played.

## Each part's kind of instrument is drawn before its name

**A small picture before each name in the parts list says what kind of instrument the part is**
(2026-12-01), from its GM program: keys (pianos and organs), mallets, guitar, bass, strings,
voice, brass, winds, synth, drums and effects. A list of program names reads slowly ("Electric
Piano 2 2", "Overdriven Guitar"); a shape is told at a glance, which is what a player looking for
the bass or the drums wants.

- **Broad kinds, not a picture per instrument.** The sixteen GM families are folded into eleven
  shapes that stay distinct at the height of a line of small text: pianos and organs share the
  keys, reeds and pipes share the winds, the plucked ethnic strings go with the guitars, the
  unpitched percussion programs with the drums. A picture per program would be too small to
  tell apart.
- **On both layouts of the whole Parts panel, one-line included, but not the slim panel**
  (2026-12-04; until then only the roomiest, two lines a part). The slim panel's narrow rows keep
  their room for the name. The picture is how a part is found in the list at a glance, and
  how a row is matched to the pictures over the lanes and the grid's boxes; the name, cut short
  with an ellipsis where it must be, gives up the room.
- A part with no program is a drum part. The picture is in the part's color when notes are colored
  by part, otherwise in its name's, and it dims with it.

## The part playing the sung line is marked in the parts list

**A part that plays the sung line has a small note after its name in the parts list** (2026-12-01).
The sung line is the channel KaraokeMachine's melody detection names (`pm-suitability`, the same
detection the Package Builder's scan runs and shows on a song's page); the app runs it on the song
as it opens, so a loose MIDI or KAR file is marked as a package's song is, and a package carries
nothing more. A part is marked when any of its notes is on that channel, so a channel split
between parts marks each of them, as the Builder's parts page does.

- **No part is marked when the detection names no channel.** It declines where its signals do not
  agree, and many karaoke files leave the tune to the singer; a guess would point a learner at the
  wrong part.
- The mark is a picture (`pictures::note`), not a ♪ in the text, as the debug font the text falls
  back to has none. It is pink, dimmed while the part is silent.
- It only marks: which part a song opens with is still the busiest
  ([with no part played, nothing falls](#with-no-part-played-nothing-falls)).

## A part's notes fall in one color, played or not

**A part's falling notes are drawn in the same color whether it is played, watched or a guide**
(2026-12-01), the color its name's chip has in the parts list. Until then a played part fell at
full brightness and every other note at under half: the colors changed under the player at every
click, which read as another part, and with one part on the screen there is little left to tell
apart by brightness. A note still lights its edge as it sounds, and a part played is told in the
list by its name's brighter writing.

**That color is the part's full color, and the Parts panel's number and timeline are drawn in it**
(2026-12-03). The notes had been kept at the old dimmed shade, under half, while the panel drew
the part's number in its full color, so a part's notes and its row did not match. Full color tells
the parts apart best, which is what coloring by part is for; the letters on a note switch to dark
on a light color. A note sounding lights its edge white, twice as thick (a dark shade of its color
on a fill too light for white): the lighter shade of the note's own color it had been lit with
stood out on a dimmed note, but hardly on a full one.

## A note can say how hard it is struck, as a drum hit does

**The falling notes can show the three levels of [a drum hit](#drums-are-a-row-of-pads-and-fall-in-tracks-only-on-a-lane-of-their-own): the View panel's
Note strength, or `--note-strength on|off`, remembered as the other switches are** (2026-12-04).
The levels had been the drum tracks' alone, where ghost notes and accents are half of how a groove
is played; a melody's dynamics are as much of how it is played, and nothing on the screen said
anything about them.

- **A strong note is marked by the same triangle a strong hit is**, across the top of its box, in
  the same white (2026-12-04). The shape says it without touching the fill, which is what tells
  the pitch. The mark had been drawn in the ink of the note's name, so that the mark and the
  letter read as one hand; that ink is dark on any fill brighter than half, and over the dark
  stage a dark triangle at the top of a note read as a notch bitten out of it rather than a mark
  on it. It is white on every note and whatever the look, so the mark is one shape in one color
  wherever it is met. The lit edge's rule, white falling back to a dark shade of the note's own
  color on a fill too light for white, was tried here first and dropped: it left the yellow note
  the only one marked dark, and one mark read alike everywhere is worth more than the contrast
  that rule buys on that one color.
- **A soft note is lifted toward white, never darkened** (by 0.35). Darkening is what the drum
  tracks do, but a track's color is its drum, while a note's is its pitch and the stage behind it is
  dark: a darker note is simply harder to see, which is the opposite of what the level is for.
- **Only where the colors are the pitches'** is a soft note lifted. By pitch there are twelve
  fixed colors, and a pale one is still read as its pitch class; by part the colors are whatever
  the parts were given, so a lifted note of one part can land on another part's color. By part
  only the triangle is drawn, and a soft note is drawn as a normal one.
- **Off at first**: the colors, the names and the lit edge already carry what a note is, and the
  extra mark is for someone working on dynamics.

## A note can go dark once it sounds, so the next one stands out

**The View panel's Darken sounding notes, or `--dim-sounding on|off`, draws a note dark from the
moment it starts until it has fallen out of sight; off at first, remembered as the other
switches are** (2026-12-05). At full color, a long held note is as bright as the notes coming,
and the eye goes to it, though nothing is left to do with it but hold; a run in the other hand
next to it is harder to read. Dark, the brightest things on the stage are the notes still to
play. The idea is another learning app's (Keywise), tried here as a switch before deciding on it
as the default.

- **The whole note goes dark once it starts**, not only the part below the line: without the hit
  line a note is eaten by the keys as it sounds, so there is no part below the line to darken. A
  repeated key is a new note each time, so the next strike is still bright.
- **Taken 0.6 of the way to the stage, with no edge** (no lit edge, no line of another color):
  dark enough that the notes to play lead, light enough that a held note, and the low octaves'
  dark colors, are not lost on the stage. An edge in the note's own color was tried first and
  dropped the same day: a bright outline around a dark bar still drew the eye to it.
- **The key it lights keeps the full color**, so what sounds now is still said, on the keys.
- **Drum hits are left alone**: a hit is a flash, with nothing to hold.

## A bent note keeps its box on the key struck, and the key it bends to gets one of its own

**A note its channel's pitch bend moves half a semitone or more keeps its box on the key struck;
each key the bend takes it to gets a box of its own, in that key's color, from the moment the
pitch is halfway there to the moment it is halfway back, with a white arrow into it from the key
the pitch comes from. While it sounds, that key lights in a softer shade (0.55 of the way from
the key's own color to its pitch color). The View panel's Show bends, or `--bends on|off`, turns
it off; on at first, remembered as the other switches are** (2026-12-14, the look settled with the
person). A saxophone's B in a pop song bent at once to C sounded as C and fell as B: the screen
named a note that is barely heard. The sound already followed the bend.

- **The box stays on the key struck**: it is the key to press, and on a keyboard with a
  pitch-bend wheel the arrow is when to roll it. Moving the box to the key it sounds as would ask
  for a key that plays the wrong note.
- **The key bent to is a note like any other**, in its own color and named: what is heard is a C,
  so it reads as a C. A ribbon following the pitch was tried first and dropped the same day: in
  the struck note's color it named the wrong pitch, colored by key it read as a strange shape, and
  neither looked like a note. A corner of the box cut on the side the bend comes from was tried
  with the arrow, and dropped: the arrow said it alone.
- **From halfway there** (`Bend::keys`): the moment the pitch is nearer that key than the one
  before, as a key is named by the nearest pitch. A bend that jumps, as most in files do, starts it
  at the jump; a slide, part way through. The moment it starts moving and the moment it is
  there were the other two choices.
- **A key a slide only passes, for under 40 ms, gets no box**: a glide from B to C# is a C#, not a
  C and a C#.
- **Half a semitone or more** (`Bend::SHOWN_CENTS`, 50 cents): where the pitch is nearer another
  key than its own. A file's expressive wobble is mostly a few cents to a fifth of a semitone (116
  of the 159 notes of that saxophone part), and drawing it would mark nearly every note.
- **The curve keeps four points** (`Bend::POINTS`), enough for a bend up and back or a scoop and a
  fall; a drift of under 15 cents from a step is the same step. A bend is a held step until the
  next message, so a bend held still and then moved is not drawn as a slow glide.
- **The bend range is the channel's own** (registered parameter 0, two semitones until a file
  sets it), as the synthesizer reads it.
- **On at first**: what is drawn is what is heard, and a song without bends draws nothing new.

## A bend to the next key can be one box cut corner to corner, off at first

**The View panel's Join bent notes, under Show bends (or `--bend-join on|off`), draws a bend to
the next key as one box over both keys for the bent stretch, cut from its top corner on the struck
side to its bottom corner on the other: the struck key's color below the cut, the bent key's
above. Off at first: the arrow stays the look until this one has been played with** (2026-12-14,
asked for by the person). Lower is earlier on the falling notes, so the cut says the note starts
as the key struck and turns into the other with no arrow to read.

- **Only to the next key**: a box over a key and the one past the next would cover the key
  between, which would read as a note on it; those bends keep the arrow.
- **A black key and a white one join as two white keys do**, over both notes' boxes: the box
  reaches past the white key's column by what the black note's box does, and is drawn over the
  black note's own box, which would otherwise hide the cut.
- **The cut runs the whole bent stretch**, though most bends jump: it shows which note becomes
  which, not how fast. A slanted band of both colors from the struck box into the bent one, with
  both boxes kept, was sketched beside it and dropped: in a bend early in its note it was a sliver,
  and said less than the arrow.
- **A switch of its own**, not a third choice in Show bends: Show bends stays the one switch for
  whether bends are drawn, and remembered settings keep their meaning.

## What is being played is edged in white on every lane

**On every lane, not only the falling notes, what is being played is marked as a falling note
being played is: in white, its own color kept** (2026-12-13, asked for by the person). Until then
only the falling notes said which note sounds now; a lane drawn as a staff, and a lane of chords
on keys, a guitar's neck, a staff or as names, showed it only on the keys or the neck below, if at
all, so the eye had to leave the lane to find its place.

- **A staff's heads are ringed** just outside the head, so the head keeps its pitch color inside,
  and a note's line along the staff is edged; the ring is as thick as a falling note's lit edge.
- **A chord's card and its length are edged**: the pressed keys of a card of keys, edged as a
  falling note is, twice over where there is room; a pixel's frame just outside each bar of its
  length (a key's, a string's, the staff card's band, a name's bar), so a thin bar keeps its color;
  the frame of a fret row or a staff card.
- **Always white**: these are drawn on the dark stage, where white always shows; the dark fallback
  of a falling note's edge is only for a fill too light for white, which a frame outside never
  sits on.
- **The same rules as a falling note**: not in a part that is muted or left out of a solo, and not
  with [Darken sounding notes](#a-note-can-go-dark-once-it-sounds-so-the-next-one-stands-out) on,
  which darkens what has started so it does not draw the eye.

## A struck note lights up, and fades back to its color

**What is struck is lightened at its start and goes back to its own color over a second**, on every
lane: falling notes, a staff's heads, and a chord's keys, strings and name (2027-01-02, asked for by
the person). The white edge says what sounds, but not what has just started: a long note looked the
same when struck and seconds later. The idea came from [Muskey](../research/muskey.md#smaller-ideas).

- **0.4 of the way to white, half of it gone in the first 0.3 seconds.** At 0.55, tried first, a
  dark note lost its color, which says its pitch.
- **It goes by the song's time alone**, so it is right after a pause or a jump, and slower at a slower
  speed.
- **The white edge stays** for as long as the note sounds.
- **Not with Darken struck notes on, nor in wait mode**: there what has started is not to draw the eye.
  Not in a part that is muted or left out of a solo.
- **Drum hits are left alone**: a hit is a flash already, and its brightness says how hard it is.
- **The keys below keep their full color**, and there is no switch.

## Guitars and basses are written an octave up on the staff

**A staff lane of guitars alone, or of basses alone, writes its notes an octave above where they
sound, with a small 8 under the clef** (2027-01-02, asked for by the person). Their printed music is
written so. Written where it sounds, a guitar part falls between the two clefs and a bass line hangs
under the bass clef, and neither stands where its player knows it. The idea came from
[Muskey](../research/muskey.md#smaller-ideas).

- **The clef is the instrument's**: the treble for guitars, the bass for basses, whatever the notes
  would pick.
- **The 8 is drawn**, though guitar music often leaves it out: other lanes show the same notes where
  they sound, so the staff has to say that it does not.
- **Only when the whole lane is one of the two.** The parts of a lane share its staff, and one staff
  cannot be written in two octaves.
- **It belongs to Auto, and has no switch.** A clef picked by hand is a plain one, which every note is
  written on where it sounds.
- **The keys held are moved with the notes**, so a right key still stands beside its note.
- **By General MIDI's guitars and basses**, programs 25 to 40. A banjo or a sitar is not included:
  their music follows other rules.
- **Lanes of chords are left alone**: a chord card's octave is chosen for reading, not a part's.

## A piano roll for every melodic part, behind a view per part

**Every melodic part is drawn as a piano roll in v1: notes falling over a keyboard**, whatever the
instrument (2026-11-30). The renderer draws each part through a per-part view, so instrument views
can plug in later without changing the screen; which come next is
[the entry below](#after-v1-a-fretboard-a-pitch-track-and-chord-boxes).

## The places parts fall on are lanes; a piano roll is what one shows

**The side-by-side places a part falls on are called lanes** (2026-12-05; "columns" from
2026-12-02, and "piano rolls", or "rolls", before that), everywhere: the screen, the Lanes and
Parts panels, the keys' help, the command line, the code and the docs. A lane says where a part
is drawn; the piano roll is how it is drawn, the melodic part's view, and other views may come (a
fretboard, a staff), which would make "Roll 2" wrong for a lane showing one.

- **"Column" did not say what it was**: as the name of a panel's tab it read as a table's
  columns, not as the strips the notes fall down. "Lane" is the word falling-note games use for
  that strip, and it suits a drum lane, with pads instead of keys, as well as a keyboard's.
- **The drums' own lanes became tracks** to free the word: a drum lane is split into thirteen
  tracks, one a drum sound, and the six-track row of pads mutes or solos a whole track; the pitch
  view planned for after v1 is a pitch track.
- **Views keep their name**, though View is also a role and a panel: renaming them was weighed
  (Layouts, Setups, Presets) and left, since the clash had not confused anyone, and "Layout"
  would read as the grid's shape.
- "Panel" was turned down because it already names the Parts, Practice, View and Settings panels;
  "section" and "frame" were already taken too; "keyboards" does not fit a lane of drums, and
  "players" one person playing two lanes.
- **What still names the piano roll is about the drawing**: the `PianoRoll` view, and the chords
  and beat lines drawn on it (`--roll-chords`, `roll_chords` in `settings.json`), keep their names.
- **The old names are not read** (2026-12-05): `--columns`, `--rolls` and the rest, and views
  and settings saved with `column` or `roll` names, stopped working with the rename; no one but
  the app's author had used them, so keeping them only kept clutter.

**The Views button is in the Lanes panel's header, with its other buttons** (2026-12-05; at the
foot of the Parts panel until then). A view keeps how the parts stand on the lanes, so it is found
with them, and the header keeps it in reach however far the lanes scroll. It is a picture alone,
as the header's other buttons are; the view put back is named in the list it opens. The pin is
its picture alone there too, lit while pinned. The Parts panel's foot
keeps only Reset and Rotate.

## After v1, a fretboard, a pitch track and chord boxes

**The next views are a fretboard for fretted parts, a pitch track for the sung line and other
parts without fixed pitches, and chord boxes beside the lanes** (2026-12-02). They come after v1,
which keeps the piano roll and the drum tracks
([what v1 does not do](foundations.md#what-the-first-version-does-and-does-not)). Each serves
a whole family of instruments the keyboard tells nothing, and most of what each needs is already
there: the parts' instrument families, the sung line's mark and the chords on the lanes. Chosen
from what other apps draw ([the research note](../research/view-modes.md)).

- **A fretboard is a lane's view: the strings are its tracks, and notes fall onto a neck at the
  lane's foot, where the keyboard is, each carrying its fret number and lighting its fret as it
  sounds.** Falling as the piano roll falls, so one lane reads like the next; it is the shape
  Yousician's tab track and Chordify's player give, turned to fall. Rocksmith's 3D highway was turned
  down: perspective adds no information the flat tracks lack, and costs the room at the top.
  - **For guitar, bass and ukulele**, each with its usual tuning; a part in the guitar or bass
    family opens on its fretboard and can be switched to the piano roll, and back.
  - **Each note needs a string and a fret**, as one pitch has up to five places on a guitar. Where
    a file gives each string a channel of its own (as tab software writes them), that settles it;
    otherwise they are chosen to keep the hand in one place as long as the notes allow. How is
    open, and is measured on the corpus before it is settled
    ([first measurements](../research/fingering.md)).
- **A pitch track is a lane's view for the sung line: its notes fall as bars at their pitch, with
  no keyboard, each with its syllable written on it.** As UltraStar and SingStar draw a song for
  singers, turned to fall with everything else, so the singer reads one time axis; a thin scale of
  note names at the foot takes the keyboard's place. It suits a part whose pitch the player makes,
  such as violin, trombone or fretless bass, as well as voice, and can be picked for any melodic
  part.
  - **No microphone, no line of the singer's own pitch**: nothing rates the player
    ([no grading](foundations.md#no-grading-of-the-player)), so the track is a guide only.
  - The lyrics row above the lanes is kept: it reads the line ahead, the track the notes.
- **Chord boxes are finger diagrams, for guitar, ukulele or bass, of the chord sounding and the
  next, beside the lanes** while chords are shown (the song's chart or detected per part, as
  [on the lanes](#chords-can-be-shown-on-the-piano-rolls-from-the-chart-or-detected-per-part)).
  A chord name is a voicing from a table, open positions first; a chord the table lacks shows its
  name alone. The player picks the instrument, whichever view the lanes show: a guitarist can
  read a piano part's chords. Yousician, Chordify, Guitar Pro and Rocksmith+ all show them.

Not decided: which comes first, and whether sheet music, wind fingering charts or a sideways view
of the whole arrangement follow (see [the research note](../research/view-modes.md)).

## Busy parts can fall on lanes of their own

*Its numbered lanes, up to nine, become [lanes lettered A to F](#the-lanes-are-lettered-a-to-f-and-a-lane-keeps-its-letter), and its widths [boxes of a layout](#the-lanes-stand-in-a-layout-of-boxes-split-in-two); rotating the lanes goes, [since lanes keep their letters](interface.md#the-lanes-panel-is-where-a-song-is-played-parts-is-its-configuration) (2026-12-12, as the lanes work built them).*

**There can be several lanes side by side, each with its own keyboard, and each part falls on
one of them** (2026-12-01; a single second lane until then). Some parts have so many notes that,
sharing the keys with the rest, they get in the way of the part being learned; moved aside, they can
still be followed without burying it. Several parts can share a lane. Where a part falls changes
only where its notes are drawn, never what sounds or which parts are played.

- **How many lanes there are is set on its own, never as a side effect of moving a part**
  (2026-12-01). A click that moves a part on past the last lane and so makes a new one was found
  too easy to set off by accident; so a part's left-click only cycles [the lanes in
  use](#the-lanes-and-the-lanes-a-row-are-set-together-by-picking-a-shape-on-a-grid-picker),
  and the shape they stand in is set on its own (see [the
  keys](interface.md#the-keys-for-parts)). The one way a lane is made with a part on it is the
  right-click that asks for exactly that.
- **Up to nine lanes, whatever the window's width** (2026-12-02): the keys narrow to share the
  room. Until then a lane was added only while every white key stayed at least 22 pixels wide,
  but the check refused a right-click's new lane that was then drawn with keys well wider than
  that, while adding an empty lane and moving the part onto it went unchecked; the player can
  judge narrow keys on the screen and take the lane away. Nine keeps a lane's number one digit,
  which the parts list's column is sized for.
- **A lane whose white keys are under 12 pixels says it is too narrow** (2026-12-02): an amber
  band under its number reads "Too narrow: widen the window" (shortened to fit). With nothing
  refusing a lane, the screen has to say when one has become too cramped to read, rather than
  leave the player to puzzle over tiny keys; 12 pixels is about where the keys' names and the
  notes over them stop reading. It only warns: the lane is drawn as usual.
- **Taking a lane away takes the rightmost empty one**; with none empty, the last lane's parts
  join the one before it. Nothing is lost from the screen without a place to go.
- **The lanes can be rotated as a whole** (2026-12-02): every part moves to the next lane and the
  last lane's parts to the first (1 to 2, 2 to 3, 3 to 1), or the other way, so the lane on the
  right comes to the left without moving its parts one by one. Empty lanes rotate too, so the
  lanes keep their order round the circle; each part takes its new lane's color, as the color
  belongs to the lane's number. It never adds or removes a lane.
- **Every lane is labeled, even alone** (2026-12-03; until then only with several lanes or a
  name): its number and its parts' pictures say what is falling, and the label is where a click
  names the lane.
- **The pictures over a lane are drawn in their parts' colors whatever colors the notes**
  (2026-12-04; until then a plain gray unless the notes were colored by part): the picture over the
  lane is how a part falling there is told from the next one, and coloring by pitch leaves it
  nothing to tell them apart by. The color is the one the part would have were the notes colored by
  part, softened as they are, so a scheme changed on the keys does not change what the pictures say.
  The picture before a name in the parts list is not touched: the panel has the name beside it.
- **A lane can be named, and the name is drawn at its top after its number** (2026-12-02): a
  number says nothing of what a lane is for ("Right hand", "Bass"). The name is typed after a
  click on the lane's label, or Alt+N for the lane of the part in focus; Enter keeps it, Esc
  drops it, empty takes it away. The name belongs to the lane's place, as its color
  does, but moves with the parts when the lanes rotate, as it names what is on it. **A view keeps
  the names**; nothing else saves them. **A lane taken away keeps its name for the next lane
  added**, the most recent first, so Alt+- by mistake is undone by Alt+= with nothing retyped;
  that memory lasts only while the song is open, and Reset or a view put back clears it.
- **Each lane runs C to C over only the keys its own parts play** (of those, the parts played; see
  below), over the whole song, so it does not move while the song plays: a lane takes only the
  width its parts need. With one lane, the keyboard is those keys in whole octaves, at least three.
- **A lane with no melodic part played on it shows the octave from middle C, dimmed, with its
  number**: it was asked for, so it stays in its place rather than vanishing, and a lane that moved
  when it emptied would lose the player's sense of where each lane is. With more than one lane each
  is numbered at its top left, matching the digits in the parts list.
  - **A lane by itself on a row of lanes counts as one of several** (2026-12-04): it keeps
    that octave, rather than the whole song's keys. One lane is given the song's keys because
    it is the screen; a row holding one lane is not the screen, it has the other rows to answer
    to, and taking the song's keys there gave the lane with nothing on it the widest keyboard
    on the screen, over the lane being played.
- **A lane with no melodic part on it at all, played or not, is not drawn** (2026-12-01): an empty
  octave with nothing that could ever fall there only took room from the lanes in use. The lanes
  left keep their own numbers and colors, so lane 3 stays lane 3 with lane 2 gone, and the lane is
  still counted: moving a part onto it brings it back in its place. The rule above stands for a
  lane whose parts are all unplayed, as it is where they fall once played. A drum part keeps its
  lane only while it is played there with no melody played beside it, as a [lane of
  drums](#drums-are-a-row-of-pads-and-fall-in-tracks-only-on-a-lane-of-their-own); otherwise its
  notes fall nowhere and the row of pads is all that shows them. With every lane empty, the
  first is drawn.
- **Every lane has the same key width**, so the room between them is shared by how many keys each
  shows, and a note looks the same on any.
- **A lane with no part played on it shows no notes** (2026-12-01, the same day it was made to
  show its parts' notes dimmed): only parts played fall, on any lane (above).
- Stray keys (below) are left out of every lane, as they are out of the one.

## The keyboard fits the parts played

**The keyboard spans only the keys the parts played play, over the whole song** (2026-12-01;
watch mode's own fit went with it on 2026-12-03). Only the parts played are drawn, so the keys
of the rest only made every key narrower: over 8,000 songs, one part played gets keys about 1.8
times as wide. The range follows the choice of parts, never the song's progress, so the keyboard
does not move while the player plays; following the song is a switch of its own, off by default
(below). Beside other lanes, a lane with no melodic part played on it is the empty lane's octave;
alone, it keeps the song's keys, so a screen with no part played is the song's keyboard, empty.
Keys the player presses outside the range are not marked here; [the band of your own
keyboard](#your-own-keyboard-can-be-a-band-across-the-foot-of-the-screen) marks every one of them.

- **On a short screen the keys are shorter** (2026-12-05). The lanes' keys take 18% of the
  height on a screen at least 850 points tall, going down to 11% at 600 points or less, still 60 to
  200 pixels. Counted in points, not pixels: an iPad in landscape has as many pixels of height as
  a desktop window but about 640 points of it, and there the keys ate the room the notes need to
  fall in. A row of lanes is a short stage too, and its keys follow the same rule.

## Your own keyboard can be a band across the foot of the screen

**With a MIDI instrument connected, a band across the foot of the screen draws your own keyboard in
full, from its lowest key to its highest, and marks every key you hold** (2026-12-04). The lanes'
keys fit the parts played, so a press outside that fit is not marked there (above), and a player
whose hands sit an octave below the part saw nothing at all. Folding such a press into the drawn
range was weighed and refused: it breaks the shape of a chord that straddles the edge, it says you
played a key you did not, and the chord named above the keys would read the wrong bass. The band
answers it instead, by giving every press somewhere true to land.

- **The lanes keep their rule.** Their keys still fit the parts played, and a press outside them
  is still unmarked there: what they show is the song's notes, which are right as they are.
- **Under the lanes' keys, over the row of drum pads.** Your hands belong beside the song's keys,
  where the two can be compared, and the pads stay at the foot, where they have always been.
- **It takes a tenth of the window, 40 to 110 pixels**, against the 18% the lanes' keys take:
  across the whole width its keys are wide enough to read while short. It is dropped when what
  would be left for the falling notes is too little.
- **Held keys light in their pitch-class color** (2026-12-05; until then drawn with the held outline
  and bar over white/black keys): no song note lights this band, so filling each pressed key in its
  pitch-class color (softened when *Softer colors* is on) lets the player see at a glance which notes
  they are holding without the outline competing with narrow keys.
- **Its range is set, not guessed**: the usual sizes in the View panel (25 to 88 keys, each from
  the note a keyboard of that size starts on), `--input-keys C2:C7` at the start, and any range at
  all in the settings file. Asking for the lowest and highest key and learning the range from them,
  as Synthesia does, is the better way and is not built yet.
- **Played chords sit at the left and right of the band** (2026-12-05; until then only above the
  lanes' keys): when *Name the chord you play* is on, the band reserves a slot on its left for the
  left-hand chord (below the split) and a slot on its right for the right-hand chord (at and above
  the split), so the keys stay still as chords come and go and the names do not overlap the lanes'
  keyboards above.
- Off at first, and remembered when changed. With no MIDI input connected there is nothing to
  show, so the band is not drawn; the View panel keeps its rows, so a keyboard can be set up
  before it is plugged in.

## Auto-fit: the keys can follow the song, in sections of fifteen seconds

**Z, or the Auto-fit button, fits each lane's keys to the section of the song being played rather
than to the whole song; on by default, remembered when changed, and `--auto-fit off` at the
start** (2026-12-01; off by default until the same day, when it proved the better view for most
songs, and was made one of the [switches remembered](interface.md#the-players-switches-are-remembered-a-songs-are-not)). In many
songs a few passages stretch the keyboard for the rest; but a keyboard that changes under the
player gets in the way, so it is a switch, and it changes seldom:

- **The song is split into sections of at least fifteen seconds**, each with only the keys its
  notes need, chosen to show the fewest keys over the song with each change costing as much as a
  key shown for thirty seconds more. Each section holds every note in view while it lasts, so no
  note falls outside the keyboard, and a move between distant ranges passes through a section wide
  enough for both.
- The `roll_fit` experiment (8,000 songs) chose this over refitting as soon as the notes allow,
  which changes about every seven seconds, and over a minimum time between changes, which needs
  about as many changes for the same gain. Over a whole song's keys (every part played) it makes
  them about 1.2 times as wide with a change every forty seconds or so; with one part played,
  about 1.9 times against 1.8 for the part's own range, a change every three or four minutes.
- **A change is announced and glides** (2026-12-01): a change swapped every key in one frame,
  too sudden to follow. Now it falls with the notes as a blue line across the lane, the keys it
  drops shaded above it and arrows at each end that moves, pointing out where keys come in and in
  where they go; then the keys slide and zoom to the new range over 0.7 seconds of the song. A
  change that only adds keys glides just before its section starts, so the keys are there as its
  notes arrive; any other glides just after, once the notes needing the dropped keys are past.
- Sections are made again when the parts played or hidden, their lanes or the number of lanes
  change; with several lanes, each has its own, C to C.
- **Beside other lanes, a lane with no note in view for a while shrinks to the empty lane's
  octave** (2026-12-02): a stretch with no notes took the lane's whole-song keys, so a lane whose
  part had ended, or rested for a minute, kept its full width and squeezed the lanes still
  playing. Such a stretch is now a section of one octave, by the same costs, so a rest is worth it
  once it outlasts a section and the change costs, and the time after a lane's last note almost
  always. A lane alone keeps its keys over a rest, as it has no one to give the room to.

## The keyboard leaves out stray notes

**The keyboard spans the keys the song's melodic notes play, in whole octaves, leaving out stray
keys at either end: a few notes (at most 1% of the melodic ones) an octave or more from every other
note** (2026-12-01). A broken file can put a handful of notes far from the rest, such as six notes on
key 0 in one part; fitting the keyboard to them left two octaves of it empty for the whole song and
made every other key narrower. Stray notes are still heard, but not drawn.

## Drums are a row of pads, and fall in tracks only on a lane of their own

**The drums are a row of pads across the foot of the screen; a part with drum notes falls in
tracks only on a lane given to it** (2026-12-04). The strip of tracks down the left of the
keyboard is gone. It was there whenever drums were drawn, and it took a third of the width from
the keys the person is playing, for a part most people are not playing. The row of pads the
all-parts grid had been given since 2026-12-04 said what the kit was doing in the height of one
label, and read better than the strip did in far less room. So the pads are now how the drums are
shown everywhere, and tracks are what a person asks for by giving the drums a lane, or, since
2026-12-09, what [the all-parts grid's drums' box](#every-part-can-be-a-grid-a-box-per-kind-of-instrument)
shows.

Drum keys are still sounds, not pitches: drawn on the piano keys they are numbered as, a kick
would land on a B and a snare on a D, which tells the player nothing. So drum notes fall on no
keyboard; where no lane of drums shows them, no drum note falls at all.

- **The row is across the foot of the whole screen, drawn once** (`Screen::pads_band`): under the
  grid and the lanes played alike, with everything else laid out in the height left above it.
  Where only the grid asks for pads, they stay [the grid's own row](#every-part-can-be-a-grid-a-box-per-kind-of-instrument)
  across the foot of the grid, so the lanes played keep their full height; asked for by the
  switch, that row gives way to the screen's, which spans the width. Two rows of the same pads,
  one under the grid and one under the lanes, would say the same thing twice.
- **Every drum hit of the song lights its pad**, whatever part it is in and whether or not it is
  played: the row says what the kit is doing, not what the person is playing. A silenced part's
  hits and a muted track's light nothing, as before.
- **A silent part's hits fall in their full color; only a drum muted on its pad falls dark**
  (2026-12-23). With *I play* on, a lane's part is silent because the player carries it, and its
  hits were drawn at a quarter of their color, so a drummer could hardly read the part they were
  to play. Notes of a silent part never darkened. The hits now follow the same rule, whether the
  part is silent by *I play*, by Mute or by another part's Solo: they keep their color and light
  neither themselves nor their pad. A drum muted on its pad, or left out of a drum's solo, stays
  dark, as its pad does.
- **D now says whether that row is shown** (`--drums`), remembered: on, it is there whenever the
  song has drums; off, only the grid keeps one. The switch used to keep the strip of tracks shown.
- **Dropped with the strip** (2026-12-04): the tracks that narrowed when the keys needed the room,
  the 60% width while no drum part was played, *Narrow drum tracks* (Shift+D, `--narrow-tracks`,
  since 2026-12-03), the bright rule dividing the tracks from the keys, the drum guides that fell
  dimmed for parts not played, and [the one strip the rows of lanes
  shared](#every-part-can-be-a-grid-a-box-per-kind-of-instrument) (2026-12-05). Each of those was
  a way of paying for width the strip took; with no strip there is nothing to pay. A lane of
  drums takes a row like any other now, and falls in it.
- **A lane of drums shows thirteen tracks across it** (2026-12-03; the screen's own rule from
  2026-12-01, and since 2026-12-04 the only place tracks are drawn). A lane is a lane of drums
  when the parts played on it are all drum parts; with a melodic part played beside them it stays
  a lane of keys, where no drum note falls. With the width of a lane to spare, each drum is
  split into the sounds a drummer tells apart: closed, pedal and open hi-hat; side stick, snare
  and clap; kick; high, mid and floor toms; crash and ride; other. The finer tracks keep their
  drum's color and picture and stay in the six tracks' order, a little brighter line between two
  drums; a pad still mutes or solos its whole drum, as muting is by drum. A lane of drums takes
  an even share of the width, as many as there are lanes, and the lanes of keys share the
  rest; with no melody falling anywhere the lanes of keys are drawn empty beside them, as [any
  empty lane is](#a-lane-is-drawn-because-it-is-there-not-because-a-part-stands-on-it). Its label shows the drums' picture, and the part under the cursor
  frames it. Lanes have a kind (keys or drums) so that other kinds of lane can follow the
  same way.
- **Six drums, thirteen sounds**: General MIDI's 47 drum sounds group into six drums (hi-hat,
  snare, kick, toms, cymbals, other), hi-hat to cymbals roughly as a kit is laid out from the
  drummer's seat, and those six into the thirteen sounds a lane of drums set to every sound
  shows. Six keeps a row of pads readable; a track per sound would be too many to follow.
- Each track has its own color, in every scheme (2026-12-01; until then drums took their part's
  color in the color-per-part scheme). The tracks already set the drums apart from the keyboard's
  parts, and one part color over every track hid which drum is which, the colors also tying each
  hit to its pad's picture and stripe.
- The six were a rainbow that echoed the pitch palette of the day, track for note: snare red, kick
  orange, hi-hat yellow, toms green, cymbals blue, other purple. The pitch palette has moved twice
  since (see [a note's color is its pitch class](#a-notes-color-is-its-pitch-class)), so each track
  now stands beside a different note: kick is 2.1 from G where it was 2.1 from D, toms 4.8 from C
  where it was 4.8 from F, and only hi-hat still answers E. Noted (2026-12-04) so the echo is not
  taken for a rule the next time either palette moves: nothing rests on it. The tracks, the parts
  and the pitches each keep to their own part of the screen, so a kick never falls beside a G, and
  the tracks stay far apart from each other whatever the notes do (closest pair 24.1).
- A hit stays lit on its pad for at least 150 ms, so a drum note shorter than a frame is still seen.
- **A hit sounding lights its edge too** (2026-12-04), white and two pixels thick, exactly as [a
  note's does](#a-parts-notes-fall-in-one-color-played-or-not), for the same moment that lights
  its pad: the falling boxes had said nothing about which hit is being played, so the eye had to
  leave the track it was reading to find it on the pads. For that moment the box waits at the hit
  line instead of leaving the track the instant it reaches it, as a note held past the line does,
  so there is something there to light; after it the hit is on the pads alone, as before.
- **A strong hit is marked by a triangle pointing down, not a line across the top** (2026-12-04).
  The line was white along the top edge, where a lit edge also falls: lit, the two read as one
  thicker line rather than as a hit being played, and the lit edge was barely noticeable. A
  triangle is a shape rather than an edge, so it is never taken for one, and it keeps the white,
  which reads on every track color. Its base is the whole top of the box, inside the edge, and its
  point is below the middle; it is at most ten pixels tall, and never more than two fifths of the
  hit, since a triangle as tall as a wide track is across would take the hit over. It sits
  against the inside of the edge, with no gap: the shape is what says "strong", and a gap only
  made the mark look like a second, floating edge.
- **Each pad shows a picture of its drum** over its name (2026-12-01), so the tracks read at a glance,
  before the names are learned; the pictures are TickTapDrum's, one per track.
- **Each falling hit shows how hard it is struck, as TickTapDrum's three levels: a strong hit is
  its track's color lighter, with a white line across its top; a soft one darker; a normal one is
  as before** (2026-12-01). Ghost notes and accents are half of
  how a groove is played, and a box of one color said nothing of them. The bands are TickTapDrum's:
  soft up to velocity 60, its soft step; strong above 100, its normal step, as it rounds any
  louder step up to an accent. The line is there so the level does not rest on color alone. One
  to three dots in each box were tried first and dropped the same day: they cluttered the tracks
  and read less at a glance than the hit's own shade.
  A strong hit is brightened in its own hue, lifted only a little toward white, and a hit too
  short to show color around the line has none (both 2026-12-01): lightening toward white and a
  line over a short box washed the drums' colors out, so a track could not be told by color.
  A soft hit has no line (2026-12-01): its darker shade already reads as lighter playing, and a
  second line at the bottom only added clutter; the one line marks what most needs it, a strong
  hit.
- It is the one instrument view in v1, drawn through the same per-part view as the lane.

## A note's color is its pitch class

**By pitch class, each pitch class has a fixed color, the same in every octave**: every C one color, every F
another (2026-11-30). Keys and falling notes are labeled with the note name.

**Each white key has its own color: C green, D red, E yellow, F blue, G orange, A magenta, B teal**,
and a sharp a darker shade of the note below it (2026-12-04; before, the rainbow's colors in order
up the scale, C red, D orange, E yellow, F green, G blue, A purple, B pink, and before that, C
green, D yellow, E orange, F blue, G purple, A red, B cyan). C, D, E and F take the colors
MidiLearn gave them, the earlier program these colors come from, and G and A follow it. The colors
are drawn at this palette's own lightness and chroma, not MidiLearn's full saturation, which
suited the white background it drew on. The pitch colors are their own palette, apart from the
part colors.

B is the one note chosen on its own terms. MidiLearn's brown for it lands 12.5 from G's orange,
the worst reading anything tested gave, and a purple lands 18.7 from A's pink, close enough to
read as one color at a glance. Teal is where the other six leave a gap: they sit at hues 30, 65,
97, 142, 287 and 342, so 145 degrees of the wheel go unused while three of them crowd the last 55.
Putting B at hue 184 takes A against B from 18.7 to 52.0 and costs nothing elsewhere. Its chroma
of 39 is below the palette's 56 to 79, because sRGB holds no teal as saturated as its reds and
greens; its lightness of 68 keeps it in step with C's 70 and G's 69.

The rainbow's order was what the palette before this one traded on, and this one gives it up: the
order has to be learned key by key. It buys two things. Red no longer falls on C, the note that
appears most, since most songs sit in C major or A minor, so the one hue that already means wrong
or stop on a screen is no longer the most frequent on it. And the mapping is one already read
fluently here.

It is also the better separated of the two. Its closest pair is F against F# at a CIEDE2000
distance of 18.2, where the rainbow order's closest was G# against A# at 16.6; under protanopia
the worst pair improves from 4.3 to 6.5, and under deuteranopia from 3.1 to 5.6. Both are still
poor for a dichromat: twelve hues cannot be told apart on the one hue axis they have, so a note's
place on the keyboard and the part scheme carry that case, not the color.

**The red is a softer one, `#E15F5A` rather than `#EB3C3C`** (2026-12-04). Red is the one hue that
already means something on a screen, whichever note it falls on. The softer red keeps the hue but
drops its chroma from 78 to 58 and lifts its lightness from 53 to 57, which is enough to take the
alarm out of it, and it costs no readability: it is in none of the palette's closest pairs. A
darker red is the one direction ruled out, as it closes on its own sharp.

**A is magenta, `#E155D7`, rather than pink, `#EB5AB9`** (2026-12-05). D# and A# were hard to tell
apart on screen: darkened, D's red and A's pink both read as a dark red, at hues 29 and 341 and a
CIEDE2000 distance of 20.0. Moving A from hue 342 to 330 takes D# against A# to 24.6 and leaves A#
at 26.2 from F#, the dark blue on its other side, so it sits between the two rather than closing on
either. The palette's closest pair stays F against F# at 18.3. A sharp is still a darker shade of
the note below; moving A rather than A# alone keeps that rule whole. A's chroma rises from 69 to 80,
at the top of the palette's range, and its lightness stays at 59 to 60.

**Every name is shown whole: one too wide for its key or note is stacked, its letter above its
sharp** (2026-12-01; before, a sharp's name was left off a narrow key or note). The name is what
the player reads to find the key, and a black-key note was the one left unnamed. Only a box too
small for even the stack, a very short note or a key on a very crowded keyboard, goes unnamed.
**K**, or the Names button, hides the names on the falling notes, and `--note-names off` at the
start, for a player who reads the keys by position; the keyboard's own labels stay.

**A sharp's letter is as large as a natural's while there is room: the sign shrinks, not the
letter** (2026-12-13). On an iPad a black-key note, 0.6 of a white key wide, was too narrow for
C# at the size a white key's C is written in, so its name dropped to half that size or was
stacked, and the player could not read it at a glance while the white notes beside it read easily.
The letter is what says the key, and a sharp is already told by its narrow note over a black key,
so a name too wide for its note keeps the letter at the large size and writes the # at half of it:
raised beside the letter, as a superscript, or, where even that is too wide, centered just over
it. Only a note too narrow or short for those falls back to the small size and then to the stack.
The # is never smaller than the debug font's own size, which loses strokes below it, so the
small-sign layouts are only taken at the large size.

**Shift+K, or the Repeats button, names only the first note of a run of one key in a part**
(2026-12-01), and `--repeated-names off` at the start; every note is named by default. A run is
the key's notes in chord after chord of the part (starts within 30 ms are one chord), so a
repeated E under a moving line is named once, while a key the line leaves and comes back to is
named again. Once its first note is read, the rest of a lane of one letter is noise. Where the
run's first note is too short for its name, the next with room is named, so no run is left bare.

**A run's name stays on its first note, and a key back after a rest of a second starts a new run**
(2026-12-01; before, once a run's first note had passed the keys, the next note still falling took
the name, so a letter kept appearing in the lowest box of the run as each passed, which read as
noise). A note starting a second or more after the key's last note ended is named again, even
straight after it in the part: by then the name before it is too far up to read.

**Each C on the keyboard carries its octave number, small, above its letter** (2026-12-01): C4 is
middle C (MIDI 60), as scientific pitch notation counts. The C itself is drawn exactly as every
other key's letter, at its size and place, so the row of letters stays even; the digit, at the
smallest text scale, is left off a key too small for it.

**The octave number is written in its octave's hue** (2026-12-06): the hue that octave has when
notes are colored by octave, in every color scheme, so the numbers along the keyboard tell the
octaves apart the way that scheme does. Its shade is dark or light, whichever stands further from
the key's color, so it reads on an unlit key and on a key lit in any color, its own octave's
included. A chip in the octave's color behind the digit was tried first and was too heavy.

**A black-key note is always drawn over the white-key notes beside it, whatever their part**
(2026-12-01; before, only within a part, so another part's white-key note could cover a black-key
note and its name). It is how the keys themselves sit, and the black-key note is the narrower:
drawn on top it hides only the edge of a white-key note, never the other way round. The dimmed
layers still go under the bright one, each drawn white keys first, then black.

Selectable schemes come with the practice aids: pitch class (the default) and a color per part
(built 2026-11-30):

- **Part**: a color per part, taken from the part's kind of instrument; notes in no part gray.
  - **A part's color is its kind of instrument's** (2026-12-04; before, a ranked palette handed
    out in the parts' order, so the same piano was orange in one song and teal in the next). The
    color now says what the part plays, so a player who learns that the red line is the bass keeps
    that reading from song to song, which is what the scheme is for; an order-based palette gave
    the first part the most distinct color but told nothing about it. The kinds are the same
    eleven the pictures before the parts' names use, so the picture and the color agree.
  - **Which kind gets which color follows what a color a person can name is worth to it**
    (2026-12-04, later the same day; until then the hues were spread evenly around the wheel and
    each kind fell where the arithmetic put it). The bass leads and takes red: it is in 97%
    of songs, it carries the beat, and it is usually the first part a player picks out. Then
    guitar green, keys blue, strings gold, synth cyan, winds violet, voice pink, brass orange.
    Spreading the hues evenly had put half the kinds in the green-to-cyan arc, where few colors
    have a plain name, and had given the drums a bright green and the mallets a red while the bass
    got a dull orange, which is the opposite of what those parts are worth to a player.
  - **The last three kinds give up a color a person can name, as they are the ones that least need
    one**: a drum part's notes fall in the drum tracks' own colors, so its color reaches only its
    name and its chip, and it takes a khaki; the effects are in a tenth of songs, and take a
    brown; and nine vivid families do not fit between green and blue, so the mallets, the
    third-rarest kind, took a quiet mauve rather than crowd the guitar and the synth, where a
    vibraphone could be read as neither green nor blue.
  - **The exact hue, and how many shades a kind has, come from a census of the package's 1,196
    songs** (2026-12-04): a pair of kinds is held apart in proportion to how often one song holds
    both, and a kind has as many shades as the number of parts of it a song usually has. The
    guitar runs deepest, with four, since only a third of the songs with a guitar have just one,
    while the bass is in nearly every song but has exactly one in 87% of them. Green affords four
    steps that all still read as green, which is why the guitar has it: yellow and orange turn
    olive and brown as they darken.
  - **A kind's second and later parts take the next shade of its one color** (2026-12-04): its one
    hue at several lightnesses, each as colorful as the gamut allows there, repeating past the
    last. Songs with three pianos are common and must still be told apart; stepping the one color
    keeps them plainly of one family, which is the point of coloring by kind, where another hue
    would read as another instrument. **The pale step comes before the deep one** (2026-12-04): a
    second piano drawn deep read as a part dimmed or turned off rather than as a second piano,
    since dimming is what the screen does to a part it is not showing. A shade may turn a few
    degrees off the kind's hue where that is what buys the separation.
  - **The bass leads with the lighter of its reds, and the pure red waits for a second bass**
    (2026-12-04, later the same day; the pure red (253, 1, 24) had led). The pure red glared, and
    a note name drawn on it stood only 3.1 : 1 clear of it, under the 4.5 : 1 a name needs, so the
    names in the part a player reads most were the hardest to read. The lighter red (254, 111,
    106) stands 5.0 : 1 clear and is still plainly the bass's red. The bass is the one kind this
    was worth reordering for: it draws more notes, for longer, than any other part, and 87% of
    songs have exactly one, so the pure red is rarely reached at all.
  - **Every shade is as colorful as its lightness allows, and its lightness is whatever that
    takes** (2026-12-04): a vivid yellow is light and a vivid blue is dark. An earlier set held
    every kind to one middling lightness and then darkened each at whatever chroma was left over,
    which read as dull, its deeper steps olive and dusty.
  - **No part color may be near-white** (2026-12-03): a cream (255, 255, 180) was only 21
    CIEDE2000 apart from white, which is what the keys, the note names and the panel's text are
    drawn in, so that part's notes washed out over the keyboard and its number read as one more
    light label. A color has to be at least 28 from white. The rule is why the ladder darkens
    further than it lightens.
  - **A drum part is colored by its kind like any other, and that kind is last in line**
    (2026-12-04; from 2026-12-02 drum parts took the ranked palette from the end, for the same
    reason). Its notes fall in the drum tracks' own colors, so the color reaches only its name and
    its chip, which is why the drums take the khaki and leave the named colors to the parts a
    player reads off the screen.
  - The colors stay put for a song, whatever is played or watched: a color that changed at a
    click read as another part.
  - The ranked palette of sixteen, each color the farthest (CIEDE2000) from every color before it
    and from their darker shades, is **kept for the song browser's covers**, where a title picks
    one and nothing but distinctness matters.
  - **Every note of a part falls in its one color, black keys too** (2026-12-02). The color says
    whose note it is; a darker sharp read as another part, and a black-key note already stands
    apart by its narrower width. Darkening sharps belongs to the pitch-class scheme, where the
    color names the key. From 2026-12-01 a part's black-key notes were turned about 22° round the
    color wheel and darkened, which carried them toward the next part's color (orange toward
    yellow, red toward pink); for a few hours on 2026-12-02 they were only darkened.

**A third scheme colors the notes by octave** (2026-12-05; from 2026-12-01 only pitch class and
part were offered, after pitch class shaded by octave, and a color per hand, blue left and green
right, built 2026-11-30, were removed). Pitch class names the key to press and part says whose
note it is; neither says where on the keyboard a note is, which is what a player reaching for a
far key needs, and the old octave shading answered it only faintly under twelve pitch colors.
The hand colors stay gone.

- **Each octave has its own hue, and its notes climb in lightness from C, darkest, to B,
  lightest.** The hue is the octave, the lightness the place in it, so a C is always an
  octave's darkest note and a run up the keys gets steadily paler until the next C turns the
  color. Middle C's octave is green; each octave up turns the hue 135° on, eight hues 45° apart
  in an order that puts every pair of neighbors 135° apart, so a B never runs into the C above
  it.
- **The colors are worked out in OKLCH**: lightness 0.54 at C to 0.84 at B, chroma 0.15 where
  sRGB holds it. Every hue then has the same lightness at the same note, which HSV would not
  give (a yellow C would be far lighter than a blue one). The darkest C is kept at 0.54, not
  darker, so it stands at a contrast of 3.4 or more against the stage; the cost is steps of
  under 3% between neighbors, so the letters on a note, not its shade, tell E from F.
- **B stops at 0.84, not near white** (2026-12-05; 0.92 at first, the same day): at 0.92 the
  gamut leaves so little chroma that every octave's A and B came out nearly white, and the top of
  an octave no longer said which octave it was.
- **Sharps are not marked by color**: they sit in the ramp between their neighbors, and a
  black-key note already stands apart by its narrower width.
- **It is not the default**, and pitch class stays the one the guide teaches: naming the key is
  what most practice needs.

The colors follow the keys notes sound on, so a transposed song is colored as it sounds.

## Every note color can be drawn softer

**A setting draws every note color at 45% of its brightness: Shift+F3 (F3 until 2026-12-09), the View panel's Softer colors,
or `--soft-colors on|off` at the start; off by default and remembered** (2026-12-03).

- **Why**: the pitch colors and the part palette are bright by design, so a wall of
  falling notes glares, above all in a dark room. Players who find them too strong can take the
  brightness down without giving up the colors that name the key or the part.
- **45%**: the brightness dimmed notes are already drawn at, so the softened screen is a shade
  the app is known to read well at, and the colors stay far enough apart to tell one from another.
  It scales each color, so each keeps its hue and the palette keeps its ranking.
- **One setting, the whole screen**: both schemes, the drum hits and their tracks' pads, the keys
  the notes light and the Parts panel's swatches, numbers and timelines. Softening the notes alone
  would leave everything that stands for them brighter than the notes themselves.
- **Not a second palette**: the softer colors are the same colors scaled, not colors of their own,
  so nothing has to be picked or ranked twice.

## The note colors have a guide

**A sheet over the screen shows what each color means: the twelve pitch colors on keys with their
names, the part colors with the kind of instrument each is given to, the octave colors from C1
to C7, and the chords' blue; the scheme in use is marked. Shift+H opens it, as does the View
panel's Color guide; Esc, H or a click closes it** (2026-12-12).

- **Why**: the colors carry most of what the screen says, and a new player has to learn them from
  the notes as they fall. The keys sheet says which key changes them; nothing said what they mean.
- **Every scheme at once, the one in use marked**: a player switching schemes compares them on one
  sheet, and the sheet does not change under them. It is drawn in the colors as they are, softened
  when Softer colors is on, so it matches the screen behind it.
- **A sheet, like the keys sheet, not a panel**: it is read once in a while and closed, so it
  takes no room while playing. It takes the keys while open, as the keys sheet does, so a key
  pressed to close it does nothing else.
- Pocket has no guide yet: its menus have no place for it.

## Lyrics are shown as KaraokeMachine shows them

**When a file has lyrics, they are drawn as KaraokeMachine draws them, in a row of their own above
the falling notes** (2026-11-30; the row 2026-12-01).

- **One line of text, the lines alternating left and right, with a wipe** (2026-12-01; two rows
  over the notes before): the line being sung on one side, the next already waiting, dimmer, on
  the other; even lines on the left, odd on the right, so a line keeps its place from waiting to
  sung, as KaraokeMachine's two rows alternate. A line too long for half the row is drawn alone,
  centered, and the next waits until it is sung. The sung part turns KaraokeMachine's amber as
  each syllable is sung. A line more than six seconds away is not shown, so an instrumental shows
  no words.
- **Never over the notes** (2026-12-01; over the falling notes, at the top or a key away in the
  middle, before). Words over the lane hid the notes they sat on, and a dark band behind them hid
  more. The row is between the control strip and the falling notes, across the whole window, in
  a font 1.6 times the size of the rest of the text; it is kept only while a song with lyrics
  shows them, so a song without, or with **L** off, gives the room to the notes.
- **Words written all in capitals are drawn in sentence case: KaraokeMachine's rule is taken
  whole** (2026-12-01). A screen of capitals is harder to read at singing speed, and a file whose
  letters are nearly all capitals (under 8 lowercase in 100) says nothing with them; each line in
  capitals becomes lowercase with its first letter a capital, while a line in both cases (a credit)
  and a file that writes both cases keep theirs. No name or pronoun gets its capital back, since
  that takes a dictionary; a chord chart (no run of five letters) and a handful of capitals (under
  twenty) are left alone. It runs after the banners are dropped, so a credit at either end does
  not hold the words in capitals. Over the first 60,000 files of the corpus it changed the first
  line of 621 of the 26,327 with lyrics.
- **Words in a script the screen's font lacks are drawn in a system font that has it**
  (2026-12-01), as KaraokeMachine does: Japanese, Korean, Chinese and Thai faces stand behind the
  font and draw each character it has no glyph for, so a line mixing scripts reads as one line.
  Japanese comes first, so kanji take Japanese forms; Korean second, because the corpus holds Korean
  files by the hundred. Nothing is bundled: where the system has no such font the characters are
  boxes, as before.
- **The words are drawn as they are sung, without the file's markup or its maker's advertisement:
  KaraokeMachine's clean-ups are taken** (2026-11-30). Space marks (`_`) become the spaces they
  stand for; a key signature before the first word, chord marks and harmonica tabs are notation
  and go; an email or web address, and a telephone number beside one, are masked with a dash; a
  line that is only a publisher's notice goes wherever it is. A file that spaces every syllable,
  or none, says nothing true about its words, so its syllables are drawn a narrow space apart.
- **Credits, labels and ornaments are dropped from both ends of the words, at most eight lines at
  each** (2026-11-30). KaraokeMachine skips them only at the front of a preview; over the falling
  notes a sequencer's sign-off at the end is as unwanted as its banner at the start. Only the ends,
  because a banner rule's false positive mid-song would lose a sung line; a file whose words are
  all banner shows none. A line that was nothing but contact details is dropped anywhere, since
  masked it is only a dash. Over 20,000 files of a real corpus this changed the words of 2,861 of
  11,608 files with lyrics, and left 950 with none: their only "lyrics" were a studio's address
  and telephone number, or a notice.
- **Words written once for each singer are drawn once: KaraokeMachine's rule is taken whole**
  (2026-12-01). Some files give each singer a track of lyric events, so a line they share is in
  each of those tracks: merged, a four-voice chorus read "Ain't Ain't Ain't Ain't / nonononothing
  thing thing thing". Only a file where a quarter of what the later tracks sing repeats an earlier
  track exactly (the same letters from the same tick) is read this way; a duet answering itself, an
  echo between the lead's words or a verse on a track of its own reads as before. In such a file
  the track with the most letters is kept whole, and each other track, fullest first, adds only
  the lines it sings while every line kept so far is silent. Whole lines, because the copies split
  their words differently (`wh` `y` against `why`) and drift by up to a beat: matching syllables,
  or choosing the fullest line at each overlap (this rule's first version, the same day), left
  fragments such as `whwhy` or a line opening on another singer's `te`. The price is a backing line
  sung under the lead's, which is not drawn. The suitability does not mark such files down, as in
  KaraokeMachine: once read this way their words are right. The Backstreet Boys file that showed
  it reads 49 lines, as KaraokeMachine reads it, where it read 174; over the first 60,000 files of
  the corpus, "God God on on high, high" and the like now read once.

## The lyrics are a line of the parts list, and can have a lane of their own

*The row in the parts list goes: lyrics get a lane by [a lane of lyrics](#a-lane-shows-notes-chords-or-lyrics) (2026-12-12, as the lanes work built it). The lyrics across the top are unchanged.*

**A song with lyrics lists a Lyrics line first in the Parts panel, before its parts, with View,
Default and Off and a lane chip** (2026-12-04). The words are a part of the song the player
follows, as the parts are, so they are set where the parts are: shown or not, and where they go.
The line has no Play, Hear or Solo, as words neither sound nor are played. It is not a part: it has
no number, no key picks it and the parts keep theirs.

- **The three buttons are where this song's lyrics go** (2026-12-04): **View** puts them on the
  lane its chip says, **Default** leaves them to **L** and the View panel (the row above the
  notes while those show lyrics, nothing while they hide them), and **Off** draws none, whatever
  **L** says. A song opens on Default, so **L** and the View panel still rule every song until
  the player says otherwise for one; Reset puts the line back on Default. This replaces the
  earlier View and Off, which were the switch **L** is: a player wants the words on a lane of
  their own for this song without changing what every other song does, and wants them gone for a
  song whose words are not worth the room while keeping **L** on.
- **View again, with the lyrics on their lane already, steps that lane**, as a part's View
  steps its own (2026-12-04): the chip and the button do the same thing, so the words move with
  whichever is under the hand. The slim panel's one button steps through the three places instead,
  as its parts' one picture steps through the roles.
- **A lane chip is struck with a cross while what it names is not drawn on that lane**
  (2026-12-04): the lyrics on View whose lane a part played has, and a part of drums alone
  played where a melody is, whose hits fall nowhere and show only on the row of pads. The
  chip says where the notes or the words would go, and without the cross it reads as a promise
  the screen does not keep. The cross is red, over a chip darkened well past it, so the lane's
  number under it still reads.
- **The Lyrics line takes the cursor as a part's row does, and the screen frames the lane the
  lyrics have** (2026-12-04): the line is set like a part, so it is picked like one, and the frame
  answers "which lane is this" for the words as it does for a part. The part in focus is left as
  it was, since nobody plays the words: focus mode and Enter still act on the part. With the
  lyrics not alone on a lane, nothing is framed, as there is nothing of theirs to frame.
- **Alone on a lane, the lyrics are drawn there in KaraokeMachine's two rows instead of the row
  above the notes** (2026-12-04): the line being sung and the next, one above the other, the even
  lines on the first row and the odd on the second, so a line keeps its row from waiting to sung,
  each centered and shrunk on its own to the lane's width when longer, a little above the
  middle of the lane, its foot included. It is the karaoke screen beside the notes: a singer or a
  player following the words reads them large, and the row above the notes goes back to the
  notes. Alone means no part played falls on that lane; while one does, the lane is the
  part's and the lyrics stay in the row, so moving a part onto the lane, or the lyrics onto a
  part's, never hides either.
- **The line starts on the first lane**, so a song opens with its lyrics in the row as before;
  with no part played (the lane then empty), the first lane is theirs, and the screen is the
  karaoke screen until a part is played.
- **Its lane chip moves it as a part's does**: a click opens [the lane
  picker](#a-lane-chip-opens-a-picker-of-the-lanes-rather-than-stepping-one-on), a right-click
  puts it alone on a new lane at the right (or on the last, when no part is played there), and
  **View** again steps it one lane on. It rotates with the
  lanes; a lane holding it is not taken away as empty in a song with lyrics, and when its
  lane goes it joins the one before. A view keeps its lane, Reset puts it back on the first,
  and `--lyrics-lane N` places it at the start.
- **All parts draws no lyrics of its own**: the every lane and the grid show the instruments,
  and no box or lane of theirs is for the words. The lanes played beside them are lanes as
  any, so the lyrics can have one of those.
- **The lyrics on View keep their lane beside All parts, with no part played** (2026-12-04;
  before it, All parts alone took the whole screen and the words went back to the row). The line
  on View is set like a part played: it claims its lane, so All parts draws beside it as it
  does beside a part played, and the words are read large there. Without such a lane, nothing
  changes: All parts alone still has the screen to itself.

## A file's own chord marks are kept, and can be shown over the lyrics

**The chord symbols a file marks with `%` are kept with the song, as written** (2026-12-02). They
still go from the words, as KaraokeMachine drops them; what changes is that they are no longer
thrown away. **They can be drawn over the lyrics, a setting off by default**
(2026-12-02; experimental until 2026-12-03): see the last points.

- **Why**: a file's own chart is the best chord information a song can have. Chords detected from
  the notes agree with a chart only about three beats in four, and charts are aligned with the
  music (see [the research note](../research/chord-detection.md)); detection is the fallback, not
  the replacement. Keeping them is the step every later use needs: chord symbols
  over the lane or the words, a chord-complexity score.
- **From any stream of lyric or text events, not only the words'**: most charts are elsewhere. A
  Soft Karaoke file reads its words from its text track while a converter wrote the chords into
  lyric events beside it, or a track of its own holds only the chords: of 73 `%` charts in one
  folder of the corpus, the words' stream carried 3. One stream is kept, the one with the most
  marks, so a chart written twice is not doubled.
- **A chart is a habit, not a percent sign**: at least 8 marks at 8 moments, and mostly no longer
  than a chord symbol (12 characters), so `%100` in a line of words, or a sequencer's notes listed
  under the mark, are not a chart.
- **As written** (`Bm7`, `LA-`, `FA7+`, `no_chord`): reading a symbol into a chord, in either
  spelling, belongs to whatever shows it, and that reader skips what is no chord (a stray
  `%Copyright MIDISONG` in one chart). A transposed song's marks still name the written chords
  until then.
- Charts in text or marker events without the `%` mark (`E  min_7th`, the French sequencers'
  habit) are not kept yet: there the whole event is the symbol, and telling a chart from words
  needs the symbol read.
- **Shown in a smaller line over the words, each chord over the syllable sung when it starts**, as
  a lead sheet writes them, in blue apart from the words' white and amber, and dimmer over the line
  waiting. The chord still sounding when a line starts is written at its start, so every line says
  what to play from its first word. A chord never overlaps the one before: a quick change is pushed
  right. Where a file writes a whole line in one event, every chord of the line falls on its start
  and they are spaced along it in order: the file says no more.
- **Off by default, in the View panel beside the lyrics** (experimental until 2026-12-03): the symbols are shown as written, so a solfège
  chart reads `LA-` and `FA7+`, a stray note under the mark shows as one, and a transposed song's
  chords still name the written key. Reading the symbols, in either spelling, would settle all
  three; until then the chords are for whoever wants them as they are. `--chords on` starts with
  them shown. The row grows by the chord line only while they are shown and the song marks any.

- **The lyrics' chords come from the chart or from the chord part** (2026-12-12; the switch was
  on or off, the chart only): the View panel's Chords over the lyrics is a choice of off, the
  song's chart and [the chord part](#one-part-can-be-the-songs-chord-part), the last offered only
  where a part names chords. **Why**: most files have no chart, and a song whose guitar or piano
  plays the chords can still have them written over the words, as a lead sheet would. The chord
  part's names are detected, transposed with the song and in English, as on the lanes.
  `--chords off|chart|part` (`on` is the chart) starts with a choice; the choice is remembered.
- **Each chord goes over the letter being sung when it starts** (2026-12-12; it went over the
  syllable's first letter): within a syllable, a chord's place is as far into its letters as its
  start is into the syllable's time, so a change on the held vowel of a long word sits over that
  vowel, not its first consonant. A chord that starts in the gap after a syllable goes over the
  next one, where the voice comes in with it.

## Chords can be shown on the piano rolls, from the chart or detected per part

**A lane can show the song's chords as it plays: at each change, a faint line across the lane at
the moment the chord starts, falling with the notes, and the chord's name just above it, always at
the far left of the lane. A setting, off by default, that cycles through off, the song's
chart and chords detected per part** (2026-12-02; experimental until 2026-12-03).

- **Why**: a chord player (a pianist's left hand, a guitarist reading along) reads the harmony,
  not every note; a name where the chord starts says what the coming notes make. A line falling
  with the notes needs no reading of time: the chord sounds as its line reaches the keys.
- **Over the notes, and faint**: drawn after the notes, in a dim blue apart from every note
  color; a name without room (too close to the one below, or past the top)
  is left out, its line kept. Nothing is drawn for the chord already sounding: the notes on the
  keys say it.
- **The name two steps below the note names in the boxes** (changed 2026-12-03; it was the small
  text size, then the main one, then the main one at 0.8): the main text size at 0.7. The small
  size was hard to read at a glance; the main size, as tall as the boxes' letters, stood out over
  the notes. 0.7 still reads at arm's length on a tablet.
- **Over the notes** (changed 2026-12-02; they were drawn behind them): a long held note hid the
  name and the line where it crossed them, just where a chord player looks; the line is faint
  enough to leave the notes readable through it.
- **The name is always at the far left, on a half-clear plate, and the note under it loses its
  letter** (changed 2026-12-03; it slid right past the notes): a name used to go at the lane's
  left, or at the first place to its right that no note box crossed, so where a chord started over
  a low note its name jumped to the middle of the lane and back again. A name that moves is a
  name the player has to look for, which is the one thing it exists to save. It now stays at the
  left and is drawn on a faint, half-clear plate, which lifts it off whatever falls under it. Where
  a note's own letter would fall under a name, **the note loses the letter, not the name**: the
  letter says what one key is, the name says what the bar is, and the keyboard below says the first
  anyway.
- **But a name never covers the notes at the play line** (2026-12-21, reported the same day):
  a name sits just above its chord's line, which is where that chord's notes start, so as the
  chord reached the line its plate lay on the very notes to play, and wait mode, stopping there,
  left it on them until they were played. A name now falls with its line only down to just over
  the letters of the notes at the play line, and waits there while its line goes on: the chord
  being played or waited for stays named, and its notes stay readable. The last name to get there
  stays until the next one falls onto it. Moving it sideways was not an option (see above), and
  hiding it would lose the name just when wait mode asks for that chord.
- **Nothing is reserved for the names** (changed 2026-12-03; the keys were inset by a slot's
  width): for a day the lanes kept a three-character slot clear of the keys, and a longer name
  was shrunk into it. Both halves were wrong. The slot took room from the keys of every lane,
  played or not, on every song with chords; and a name shrunk to fit a width (`Cmaj7`, `D/F#`,
  which detection produces constantly) could not be read at a glance on a tablet, which is the
  only thing a name on a falling lane is for. **Every name is now drawn at one size**, and the
  plate, not the layout, keeps it readable.
- **The song's chart** is the `%` chord marks the lyrics show (see the decision above), as written
  and untransposed, on every lane: they are song-wide.
- **Detected per part** names the chords of each part from its own notes, in English (`Am7`, `F#`,
  `C/E`), transposed with the song. A lane shows those of the part on it that names chords longest:
  a lane is played as one hand. **A part that plays one note at a time is left unnamed** rather
  than guessed: a beat is named only where three distinct pitch classes sound at one moment, and
  between such beats the chord holds while the part's notes are its tones, or through a rest of up
  to a bar. **Measured** on the charted files of one corpus folder (see
  [the research note](../research/chord-detection.md#per-part)): the guessed tune is named 0.1% of
  the time; guitar parts are named two thirds of the time and agree with the chart on root and
  major or minor 77% of it, pads 80%, pianos 71%; where it names, the part naming longest agrees
  78%, against 82% for the whole arrangement on the same moments. Three distinct pitch classes in a
  beat, whenever they sound, named a sixth of the tune and scored worse on every family.
- **A part that has proven it plays chords is named wherever it sounds** (2026-12-03): where at
  least half the beats a part sounds in hold three pitch classes at one moment, every beat it
  sounds in is named, the thin ones included; the test is the part's, taken once over the whole
  song. **Why**: a comped guitar drops to two-note double stops for a bar or two at a time, and
  the beat-by-beat gate took its name off the lane there, so the chord a player is reading
  vanished mid-verse and came back. A part that plays a line never reaches half, so a melody and
  a bass line stay unnamed as before, and no part that names a chord today loses one. **Measured**
  on 1,196 files, scored against the whole arrangement's detection (see
  [the research note](../research/chord-detection.md#per-part)): the part naming chords longest
  covers 93.6% of the time it sounds, against 87.3%, and agrees with the arrangement on root and
  major or minor 78.2% of that, against 81.0%; basses go from 1.0% named to 1.1%, reeds 3.5% to
  3.7%. The beats this adds are thin ones, and about two in five of them agree with the
  arrangement: a name held through a bar of double stops is worth more to someone reading along
  than a gap, but it is the weakest thing on the lane. **Half** of the beats: a third named 2
  points more of the song and the beats it added agreed 6 points less, and two thirds named 1.6
  points less for no better names.
- **A power chord is named, as `A5`** (2026-12-06): where a beat's notes are a root and the
  fifth above it, sounding together with the root lowest, and nothing else (octaves included),
  the beat is named the power chord, and it counts as a chord's beat for the part's test above.
  **Why**: it is the chord of a distorted rock guitar (`A-E-A`), which never plays a third, so a
  part of nothing but power chords went unnamed, its lane of chords empty and its neck bare; and
  where one was named, the tie between major and minor gave it a third it never had. A power
  chord is a chord as chord charts print it, so its name looks like any other's. **Only that
  exact shape**: a fifth with any third note beside it scores as the triad it is, a root and
  fifth played one after the other are a line, and a fourth (the fifth with its root on top) is
  left alone, so a melody, a bass line or two voices crossing are not taken for one. **A beat is
  a power chord's when the root and fifth alone are what sounds together longest in it**, for at
  least half the time anything sounds: a rock guitar pushes its changes ahead of the beat, so the
  beat it strikes in holds the chord before too, and read as one mix it was named a third chord
  (`D5` then `G5` read as `Gsus2`), the right name coming a beat later, too close to show. The
  chord before ringing on, or a string of it a few milliseconds past the beat, no longer counts
  against it. A piano's
  open fifth is named the same way, being the same chord.
- **A rest keeps a part's chord only when the part plays on within a bar** (2026-12-06): a rest
  of up to four silent beats between the part's notes keeps the chord before it; a longer rest,
  or one where the part stops for good, ends the chord at the part's last note, so the rest shows
  no name. **Why**: the hold ran up to a bar into every rest, however long, and the lanes repeat
  a long chord's name at bar lines and keep it in the corner while it lasts, so a guitar that
  ended a phrase and rested had its last chord named over empty lane, which reads as a cue to
  play. **The short rest is kept** because a comped part that strikes on 1 and 3 leaves whole
  beats silent between its strums, and its name should not blink there. Rather than drawing the
  repeats only where notes sound, the span itself ends, so the lane, its repeats, the corner and
  the chord lane all agree. The corner still lingers two seconds past the chord's end, as before.
- **The whole vocabulary, sevenths and all, not major and minor alone**: major and minor alone
  agree about 3 points more on root and major-minor, but lose the sevenths a chord player wants
  and a quarter of charted chords are.
- **Off by default**: three beats in four is enough to read along, not to trust beat by beat, and
  the chart is shown as written (solfège, untransposed); it was experimental until 2026-12-03 (settled 2026-12-03: [no setting is experimental](interface.md#no-setting-is-experimental-each-is-in-its-panels-own-groups)). `--roll-chords off|chart|detected|struck`
  starts with a choice, for screenshots.
- **Detected chords can be drawn where they are struck, as a fourth choice beside the beat**
  (2026-12-02): the chord is still named beat by beat, but its line falls at the earliest start of
  a note bringing in one of its tones the chord before lacks, from half a beat before the beat to
  the end of it; at the beat when none is struck there (a chord from a held note, or a rest).
  **Why**: reading along, the eye follows the attacks; a line between two attacks reads as a cue
  to play something there, and a chord pushed an eighth early had its line after the hands moved.
  **Both are kept**: the beat is where the harmony is measured and reads as a bar grid, the strike
  where the hands move; each reads better to someone. Only the line moves: the names, and what the
  Package Builder measures against charts, are the beat's.

- **A chord held long is named again at a bar** (2026-12-02): at the first bar line at least half
  the lane's height after the chord's name, and again half a lane on, while it lasts; the name
  alone, with no line, since nothing changes there. **Why**: a name is drawn only where the chord
  changes, so a chord held over several bars had its name far below, or already past the
  keyboard, while its notes still fell. **At a bar** so the repeat reads as a lead sheet's, and
  stays put as the lane falls; **half a lane** so a lane shows the chord's name at least once
  without repeating a short one.

## One part can be the song's chord part

**One part of a song is its chord part, the source of the chords that are not a lane's own: the
lyrics' chords, a choice of chords on the lanes, and a lane type. By default it is the part that
names chords longest; the View panel's Chord part steps through the parts that name any, and
Shift+C makes the part in focus the chord part, or gives it back to the song** (2026-12-12).

- **Why**: detected per part, each lane names its own parts' chords, which differ from lane to
  lane; a player reading chords off the words, or a second player comping from a lane, wants one
  set of chords for the whole song, from the part that plays them (the rhythm guitar, the piano's
  left hand). The chart is that set where a file has one, and most do not.
- **Only parts that name chords are offered**: a part that plays one note at a time is left
  unnamed by detection ([the rule](#chords-can-be-shown-on-the-piano-rolls-from-the-chart-or-detected-per-part)),
  so choosing it would show nothing. Where no part names chords, the choices that use it are not
  offered.
- **Chord part on the lanes**: the chords on the lanes gain a choice, *Chord part*, that draws
  the chord part's chords on every lane, as the chart's are; **and a lane of chords gains a type,
  *Chord part***, after the parts' chords: the chord part's chords on a lane of their own, whatever
  parts the lane holds.
- **Marked in the Parts panel** by a small blue chord picture beside its name, so the part the
  chords come from is seen where parts are chosen, in the chords' own blue; only while something
  on the screen takes its chords or the player chose it, so a song not using it has no mark to
  explain.
- **Saved in the song's views**, as the parts' switches are, and forgotten with them by Reset:
  which part plays the chords is a fact about how the song is set up, not a preference carried
  from song to song. `--chord-part N` (from 1) chooses it at the start, for screenshots.

## Beat lines can be drawn on the piano rolls

**A faint line can fall across the lanes at every beat, the bar's first beat in a color of
its own. A setting, off by default, under the chords on the lanes; `--beat-lines
on|off` at the start** (2026-12-02; experimental until 2026-12-03).

- **Why**: reading along, a grid of beats shows where in the bar each note falls, and a bar's start
  at a glance, without counting the notes' lengths.
- **The beats a player counts**: the time signature's, but in a compound meter (6/8, 9/8, 12/8)
  the dotted beats, two, three and four to a bar, as those meters are counted, not six to twelve
  eighths (2026-12-02: a 12/8 song showed twelve lines a bar, too close to read). The metronome
  still clicks the written beats. A file's signature is believed as it is written.
- **Gray, and amber on the 1**: the gray is barely there, under every note color and under the
  chords' blue lines; the bar's line is warm and a little brighter, so bars read apart from beats.
- **The drum tracks have them too** (2026-12-02): a hit reads against the beat as a note does,
  and with the drums alone on the screen.
- **Off by default**: some find it helps and some that it clutters while playing (settled 2026-12-03: [no setting is experimental](interface.md#no-setting-is-experimental-each-is-in-its-panels-own-groups)).

## The moment to play can be a line above the keys

**A note can sound as it crosses a line a little above the keys, then fall on to them, rather than
as it reaches the keys. A setting in the View panel, off by default; `--hit-line on|off` at the
start** (2026-12-03).

- **Why**: a note that stops at the keyboard's edge makes the moment to play a slowing down, not
  a crossing. Rhythm games put the target a little above the bottom and let notes run through
  it, which marks the moment sharply and keeps a note in sight just after it, so a late press
  still reads against it. Piano trainers (Synthesia, Neothesia) stop notes at the keys, as the
  app did; the line is offered beside that to try, not in its place.
- **The gap is a time, 250 ms of fall**, not pixels: the same at every speed and window size, and
  the notes fall as fast as before above it, the lookahead unchanged. Short enough that the line
  stays near the keys it is read against.
- **A key lights as its note crosses the line**, when it sounds; the note falls on to the keys,
  drawn as it was, and leaves when its end reaches them. Drum hits fall on to their pads too.
- **The line is a thin light one over the notes, a little transparent**, so a name it crosses
  still reads.
- **Off by default**: the keys' edge is what players of piano trainers know. With
  [the note timing](playback.md#a-note-reaches-the-keys-when-it-is-heard), the crossing is when the
  note is heard either way.
- **The boxes of the all-parts grid never show the line** (2026-12-04): a box is small, so the
  250 ms gap would take a good part of the height it has for notes, and nobody plays from a box;
  the grid is there to watch every part at once. Notes in a box fall to its keys as they do with
  the line off. The player's own lanes show the line as always.

## A lane can show chords in place of its notes

*Its type becomes [what a lane shows](#a-lane-shows-notes-chords-or-lyrics), picked from [a list](interface.md#a-choice-of-more-than-two-values-opens-a-list) (2026-12-12, as the lanes work built it); a lane of chords with parts shows theirs, one with none the song's (2026-12-13). How the chords are drawn holds.*

**Each lane has a type, set in it in the Lanes panel: its parts' notes (the default), the
song's chart, or the chords detected from its parts. A lane of chords drops its parts' notes and
lets each chord fall as a chord diagram: a black and white strip of the lane's keys with the
chord's keys lit, its name over it, its lower edge at the moment the chord starts. As it reaches
the keyboard its keys light, in the same color, until the next chord** (2026-12-05).

- **Why**: a player who accompanies (a left hand of chords, a keyboard whose style follows the
  chord played) reads the harmony, not the arrangement's notes. The names on the lanes say what
  the chord is; the keys say where the hand goes. No learning app was found that lets chords fall
  onto keys: Chordify, Yamaha's Chord Tracker and Casio's Chordana Viewer show a chart that
  scrolls with a keyboard diagram beside it.
- **A lane setting, not a display setting**: one lane can play chords beside another playing the
  melody. It is saved with the song's views, as a lane's name is, and `--lane-type C:TYPE` sets it
  at the start. A lane of drums, and the one the lyrics have to themselves, stay what their parts
  make them; the every lane and the boxes of the all-parts grid always show notes.
- **The source is the lane's**: the song's chart, or **the chords of the notes of its parts
  together** (changed the same day; it was the chords of the one part on it that names chords
  longest, as [on the lanes](#chords-can-be-shown-on-the-piano-rolls-from-the-chart-or-detected-per-part)).
  Tried on a lane holding a bass and a tune, the per-part way named nothing: each plays one note
  at a time, so each is left unnamed, though together they spell the harmony. Two parts or more
  are now read as the whole arrangement is (every beat with a note named); one part alone is still
  read as a part, so a tune alone is not guessed into chords. A lane with no chords to show says
  so across its top rather than standing empty. The button steps notes, chart (only when the song
  has a chart), parts' chords, and round. Whatever the chords-on-the-lanes setting says, a lane of
  chords names its own chords, on their cards, and draws no chord lines.
- **Transposed with the song, and named in English** (`Am7`, `C/E`), the chart's too: the keys
  pressed are the keys that sound, so the name has to say those keys, not the written ones.
- **Voiced in the inversion nearest the chord before**, as a player moves with the least travel,
  its lowest chord tone in the octave from C3 (the left hand's, under middle C); the first chord
  in root position. **A slash chord's bass is one key more, under the chord**, as a pianist's
  left hand plays `C/E`, **where shown** (below). Root position every time was weighed and turned
  down: it makes the hand jump where the music does not.
- **A slash chord's bass key is shown at first; the View panel's Chord bass key, or
  `--chord-bass on|off`, hides it, and a lane of chords' Bass button in the Lanes panel (auto,
  on, off), or `--lane-bass C:auto|on|off`, overrides it for that lane** (2026-12-05). Shown is
  the chord as written: the bass is part of a slash chord. Hidden is for a beginner, who reads
  every lit key as the chord and is confused by a key that is not one of its tones, and for a
  hand that does not play the bass, or a keyboard style that plays it (hidden at first was
  tried the same day and turned back). One lane may want it and another not, so the lane can
  say. The name keeps the
  bass (`E/B`) either way: it is the chord's name, and says what the bass plays. The lane's keys
  fit the bass whether shown or not, so turning it off or on does not move them. Saved in the
  song's views with the lane types.
- **A diagram per chord, not bars of notes** (changed the same day; each chord first fell as a
  block of note boxes, one per key, as long as the chord lasted, in the notes' colors). Tried, it
  read as more notes to play rather than a chord: the eye had to gather the boxes into a shape.
  A chord diagram is the shape already, the way chord charts and apps draw a chord on a keyboard,
  so each card is a strip of the keyboard lined up key for key with the lane's own keys, white and
  black, **only the keys around the chord**: a key more on either side, widened to the gaps between
  the groups of black keys (E to F, B to C), where chord diagrams cut a keyboard so its twos and
  threes read at a glance (changed the same day; the strip first spanned the lane's whole keys,
  which hid the chord's shape in a row of keys it does not use). The chord's keys are lit in **one color** (a light blue apart from every note color), the
  keys below lit in the same color while it sounds. A card is a ninth of the falling area tall at
  most, shorter where the next chord comes soon, so it and its name end where the next begins, but
  never under 14 pixels. It **falls on into the keys** as a note does, its lower edge reaching
  them as the chord starts and the rest sliding behind them (changed the same day; a card first
  stopped on the keys and vanished, which jumped where a note glides). With note names on, each lit
  key carries its letter, as a falling note does, **larger where the card leaves room** (added
  2026-12-14: at a falling note's size the letters were small on a tall card with wide keys): up
  to twice a falling note's, a white key's letter under the black keys, and one size for the
  whole card, the largest every lit key has room for, so the chord reads as one. **How long a chord lasts** shows as a thin bar
  up from each lit key, from the card's top to just under the next chord, so the card is the foot
  of a held note per key and falls into the keys as a note's box does (added the same day: a card
  alone said when a chord starts, never how long to hold it; an outline as wide as the card was
  tried first and was not easy to read, and a card stretched to the chord's length, a tinted band
  and a bar at its side were weighed against these bars).
- **The View panel's Chord keys in note colors, or `--chord-note-colors on|off`, lights a lane of
  chords' keys in the notes' colors** (by pitch, part or octave, as the notes are, following the
  scheme chosen with Shift+F1, Shift+F2 and Shift+F4; by part, the lane's first part's; softened
  with Softer colors) instead of the one blue; **on at first** (2026-12-14; off at first until
  then), remembered as the other switches are. The notes' colors tie each key to the same key's
  notes on the other lanes and speak the one color language the player chose for the screen; the
  blue, which keeps a chord one shape, is a switch away. A settings file written before
  (settings version 1) that says off is read as on, once: off was only the old default there, so
  the new one reaches people who never touched it, and an off chosen after is kept.
- **Held, not restruck**: a chord is one card however long it lasts, the same chord twice in a row
  as one, and the keys stay lit until the next; the player keeps their own rhythm (or the
  keyboard's style keeps it).
- **The keys fit every chord of the song at once**, C to C, and stay still: auto-fit leaves a lane
  of chords alone.
- **Silent with its parts**: the chords light the keys unless every part on the lane is muted or
  left out of a solo, as a part's own notes do. Nothing is heard of them; the lane changes only
  what is drawn.

## A lane of chords can be drawn as a guitar's or a ukulele's

**A lane of chords has an instrument, set on its card in the Lanes panel beside its type: keys
(the default), guitar or ukulele. On a guitar or a ukulele the lane's keys give way to the
instrument's strings: each chord falls as a row of fret numbers across them, as a line of tab
reads (`x 3 2 0 1 0`), held until the next chord, onto a neck at the lane's foot that shows the
chord sounding as a chord box does, its frets dotted** (2026-12-06).

- **Why**: a player who accompanies on a guitar reads the same chords as one on a keyboard, and
  the lane already says which chords and when; only where the hand goes differs. It is the first
  use of [the fretboard and the chord boxes](#after-v1-a-fretboard-a-pitch-track-and-chord-boxes)
  planned for after v1: the strings are the lane's tracks and the neck is at its foot, as
  planned for a fretboard, and the neck is the chord box.
- **A lane setting, as the type is**: one lane can show a guitar's chords beside another's
  keys. Saved with the song's views, and `--lane-instrument C:keys|guitar|ukulele` sets it at the
  start. It means nothing to a lane of notes, so its button shows only on a lane of chords.
- **Each chord is held the easiest way, the same way every time it comes**, found by trying
  every way of holding its tones within four frets and keeping the one with the fewest fingers,
  no barre, lowest on the neck, the most strings and the fifth kept; on a guitar the lowest
  string sounding is the chord's bass, so `C/E` starts on its E, and only the low strings are left
  out. That gives the open shapes every chord chart prints (C, G, D, A, E and their minors and
  sevenths) and a barre past them (F as `133211`), with no table of shapes to keep or copy; the
  tests hold it to those shapes. Choosing each chord's shape to stay near the last, as the keys
  do with inversions, was weighed and left out: a chart reader expects the shape they know for a
  name, wherever the last chord was.
- **The neck shows four frets**, from the nut where the shape fits there, else from its lowest
  fret with that fret's number beside it, as a chord box does; a string left out is marked `x`
  over it and an open one `o`. A chord with no shape found falls as its name alone.
- **A slash chord's bass**, on a guitar, is the lowest string whatever the Bass button says: a
  guitar shape is held whole, so the button is left off a guitar's or a ukulele's lane.
- **How long a chord lasts** shows as on the keys, a thin bar up from each string it sounds; the
  strings sounding light on the neck in the chord's blue, or in the notes' colors with *Chord
  keys in note colors*, by the note each string sounds. **An open string's bar is hollow**, an
  edge in its color, as its ring on the neck is a ring and not a dot (2026-12-06): the falling
  bars then say which strings are pressed and which ring open before the chord reaches the neck,
  as the card's `0` does. It still sounds, so it keeps its bar; only a string left out has none.
- **The View panel's Note names on the neck, or `--neck-names on|off`, letters each dot and each
  open string's ring on the neck with its note**, off at first and remembered as the other
  switches are (2026-12-06). The letter shows which chord tone each finger holds, and that the
  same note on two strings an octave apart is one note; with the chord's blue it is the only way
  to tell the notes apart. **A switch of its own, not Note names**: a player who reads the
  falling notes' names may not want the neck lettered, nor the other way round, and a chord box
  is read without letters by most players. With it on, an open string's ring grows to most of a
  dot's size, a little smaller so the dots stay what the eye goes to, to hold its letter; a dot
  or ring too small for one, on a narrow lane or a short window, goes without.

## A lane can have a capo

**A capo is a setting of a lane: none, or a fret from 1 to 7. The lane then names and draws the shapes
the player holds, a capo's frets below the chords that sound, and nothing else changes: not the sound,
the transposition or any other lane** (2027-01-02).

- **Why**: a guitarist with a capo on fret 1 holds an E where an F sounds, and had to work that out
  for every chord. The idea came from [Muskey](../research/muskey.md#a-capo), which has one for each
  song.
- **Of a lane, not of the song**: lanes are for several people playing at once. A pianist beside the
  guitarist needs the names as they sound, and a second guitarist may have no capo.
- **Apart from transposing**: a transposition changes what sounds, for everyone. With both, the capo
  stays on its fret and the shapes follow the new key.
- **Where chords are read to be held**: lanes of chords on a guitar, on a ukulele or as names, the
  chord sheet, and the chords over a karaoke lane's words. Keys, a staff and notes show what sounds.
  The lyrics above the notes are for everyone on the Stage, so they ignore it.
- **Seven frets at most**: past that, too few frets are left to hold chords on.
- **With the key known, each fret names the key played in**, as *3, plays in G*, since that is what a
  guitarist chooses a capo by. The key is the chord sheet's: the file's, or an estimate.
- **Colors and letters stay those of what sounds**: on the neck, in the falling bars and in *Chord
  names in root colors*. A color is a pitch on every lane, and the lanes are read side by side.
- **The lane says that a capo is on, and what sounds**: a name that is not the chord heard would
  otherwise look like a mistake. The neck has the capo in the nut's place with its fret beside it, and
  the chord that sounds right of the frets, as its name is at their left. In a narrow lane both are
  shortened, then left out. A lane of names says both at its foot, a karaoke lane its fret, and the
  sheet both keys.
- **A file's own chart is read, not shown as written**, but only over a karaoke lane's words with a
  capo on, since a shape cannot be named without reading the symbol. What cannot be read is left out,
  and `N.C.` stays. It follows a transposition there, which
  [the chart as written](#a-files-own-chord-marks-are-kept-and-can-be-shown-over-the-lyrics) does not.
- **A setting like the others**: saved with the song's views, in the API and on the phone remote as
  `capo`, and `--lane-capo C:3` at the start.
- **No capo is suggested yet.** On common chord progressions and the 18 songs of the pictures,
  choosing the fret whose shapes are easiest to hold put a capo on fret 5 of a song already in C, for
  almost no gain. A suggestion has to prefer low frets and appear only for a clear gain, and its limits
  need real songs first.

## A lane of chords can be drawn on a musical staff

**`LaneInstrument::Staff` draws a lane of chords as falling mini-staff cards onto a stationary
staff at the lane's foot, with a per-lane Clef button (`Auto`, `Treble`, `Bass`; `--lane-clef
C:auto|treble|bass`) and a dedicated *Note names on the staff* switch (`--staff-names on|off`)**
(2026-12-06).

- **Why**: reading stacked chords on a staff (triads in thirds, inversions, ledger lines) teaches
  staff reading without the MIDI-to-score transcription problems of full sheet music (quantization,
  rests, ties, voice splitting; see [`staff-view.md`](../research/staff-view.md)). A chord lane
  already reduces the song to discrete voiced chords.
- **Clef and octave**: `chord_lane` voices chords in `C3..B3` for left-hand keys. On `Bass` clef,
  chords whose top note stays at or below middle C sit right on the bass staff, while higher-rooted
  chords shift down an octave so they stay inside the five bass lines (`G2..A3`) instead of
  floating on ledger lines above; on `Treble` clef they shift up an octave to `C4..B4` so they sit
  inside the treble staff. `Auto` picks `Bass` when the lane's melodic parts' median pitch is
  below middle C, and `Treble` at or above (or with no melodic parts).
- **Chord-aware spelling**: because each voiced chord carries its `Chord { root, kind, bass }`,
  every tone is spelled by scale degree so triads and sevenths stack cleanly in thirds (`D` as
  `D–F#–A`, `Eb` as `Eb–G–Bb`), with `#`/`b` accidentals drawn on each card (self-contained, no
  key signature needed) and seconds offset side-by-side.
- **Slash chord bass**: kept active on a staff lane (unlike guitar/ukulele), placing the bass
  note under the chord when shown.
- **Duration and colors**: each chord's length in beats from the tempo map sets its written note
  value on the staff (whole, dotted half, half, dotted quarter, quarter, or eighth: hollow vs
  filled noteheads, stem, dot, flag), while a subtle card-width hold band rises from each falling
  card's top to the next chord so continuous duration and rests stay clear. Noteheads are blue by
  default, with a dedicated *Staff notes in note colors* switch (`--staff-note-colors on|off`,
  separate from *Chord keys in note colors*) to color them by pitch/part/octave, and *Note names
  on the staff* letters them beside the noteheads as *Note names on the neck* does for fretted
  lanes.
- **A separate `pm-staff` library crate**: the pitch model, pure-math staff/cluster layout, and
  vector rendering on `pm-ui::Shapes` live in `crates/playback/pm-staff` with no dependency on
  `pm-song` or `pm-display`, so the same primitives can serve a live MIDI-input staff, a scrolling
  proportional staff view, or a grand staff later.

## A lane of chords can be drawn as the chords' names alone

**A lane of chords has a fifth instrument, *Names*: each chord falls as its name alone, centered
in the lane, over a thin bar as long as the chord lasts, and the chord sounding is named large at
the lane's foot, where the keys would be, with the next one beside it** (2026-12-12).

- **Why**: a player who knows their chords (a guitarist, a pianist comping, a singer with a
  keyboard's auto-accompaniment) needs only to know which comes and when, not how to play it.
  A keyboard, a neck or a staff spends the lane's room on the voicing; the names alone read from
  across the room.
- **Centered, and larger than on the piano rolls** (up to 1.3 times the main text size, smaller
  only where a name would not fit the lane's width): the name is the whole lane, so it takes the
  middle, as a chart's chords do.
- **How long a chord lasts is a bar up the lane's center**, from the name to just under the next,
  as the other chord lanes' hold bars are, and a faint line across the lane says where it starts.
  A name falling past the keys' line dims once it sounds.
- **At the foot, the chord sounding and the next**: the keys' room holds the current chord's name
  large, and a small arrow with the next on its right, so the player sees what is played and what
  comes, as a chart reader looks one chord ahead.
- **The names can be in their root's color**: the View panel's *Chord names in root colors*, or
  `--chord-name-colors on|off`, writes each name in its root's pitch color, softened to read on the
  dark lane (*F* in F's blue, *Am* in A's magenta), instead of the chords' blue; off at first,
  remembered. The pitch colors tie a chord to its root's key on the other lanes for a player who
  reads them; the one blue keeps a chord apart from the notes for one who does not.
- `--lane-instrument C:names` sets it at the start.

## A lane of notes can be drawn on a staff that scrolls sideways

**A lane of notes can be drawn as a staff: every note of its parts placed on the staff by pitch
and along it by time, moving right to left past a play line, each written as its note value,
short notes of one beat beamed, triplets under a 3, its silences written as rests, with no ties. Its
*Drawn* setting offers *Keys* and *Staff*; on a staff, its *Clef* is *Auto*, *Treble*, *Bass* or
*Grand*** (2026-12-13, asked for by the person; built 2026-12-13; note values 2026-12-13; beams
2026-12-13; rests 2026-12-13; triplets 2026-12-23; five rules changed after measuring them against
printed scores 2026-12-23, below).

- **Why**: it teaches reading pitch on the staff, the part of reading music that carries over to
  printed scores, on any part of any file, which the [chord
  staff](#a-lane-of-chords-can-be-drawn-on-a-musical-staff) cannot do. It is the proportional
  notation of [the staff view research](../research/staff-view.md#the-middle-ground-proportional-notation):
  rhythm is read as distance, as on the falling notes, so it needs none of the transcription
  (quantizing onsets, rests, ties, beams) that makes sheet music from MIDI files wrong. Note
  values are the one piece of transcription it takes on (below), since a time is still read where
  the note stands.
- **Sideways, beside lanes that fall**: notation is read left to right, so the staff cannot fall.
  Two directions on one screen are not a problem, since the lanes are for several people playing
  at once, each reading their own lane and instrument (the person, 2026-12-13). It is therefore a
  lane like any other, in a box of the layout, not a band of its own; a player who wants more room
  to read ahead gives it a wider box.
- **A play line of its own, set in from the left**: the moment to play is a line drawn as [the hit
  line](#the-moment-to-play-can-be-a-line-above-the-keys) is, always shown, since a staff has no
  keys whose edge could be it. A note at the lane's very edge could not be seen coming up to the
  line nor just after it, so the line stands at a share of the lane's width, a View setting of its
  own: *Staff play line* ¼ (the default), ⅓ or ½, `--staff-line 25|33|50`. Right of it is what is
  coming; left of it, what was just played, as the hit line keeps a note in sight after it.
- **One speed for every lane**: notes move as many pixels a second sideways as they fall on the
  other lanes, so the screen's speed setting means the same on a staff.
- **A note's length is written as its note value, on at first; a tail is the other choice**
  (2026-12-13, asked for by the person, replacing the tail alone, the default once it worked well):
  a View switch, *Note values on the staff* (`--staff-durations on|off`). A player learning to
  read wants the symbols printed music uses; a line says how long but not what the score would
  write.
  - **The value nearest the length, by ratio**, from a whole note to a thirty-second, dotted
    halves, quarters and eighths included, in quarter-note beats of the tempo where the note
    starts, or a third or two of the beat in a triplet (below). No double dots: they are rare, and
    a near value reads.
  - **A beat played in thirds is a triplet** (2026-12-23, asked for by the person, replacing no
    triplets at all): its notes and rests are written in thirds of the beat, under a 3. Written as
    the nearest plain value, every note of a triplet or of a pair of swung eighths was wrong.
    - **Each beat of each staff is asked by itself**: it is a triplet when the notes starting
      inside it stand near its thirds (6% of a beat on average) and clearly nearer them than its
      quarters. A beat is a quarter note whatever the meter, so 6/8's own threes are none.
    - **One note alone inside a beat needs the beats around it to agree**, two thirds of those
      within four that say anything: a stray note stands near a third by chance one time in
      four. Without this, songs played in without a click were strewn with 3s. Three even notes
      over two beats bear each other out.
    - **Swung eighths are written as played**, a quarter and an eighth of a triplet, not as even
      eighths with *swing* over them: the staff says what is played, note by note.
    - **The 3 is a number alone over a beam that joins the whole triplet, and has a bracket
      otherwise**, on the stems' side and outside the staff's lines, as engraving has it, in the
      rests' gray. Three notes over two beats have one bracket.
    - **Not written**: sextuplets, triplets of sixteenths, and other divisions (five, seven),
      which still take the nearest plain value.
    - **Checked** on 80 songs and 3 classical pieces: about 1% of the notes are in triplets,
      more than half of them in four songs with parts that stand exactly on thirds; four songs in
      ten have none. Of generated music, triplets are written right 100% of the time, 90% when
      played loosely; swung eighths 100% and 81%. No other music tried was written worse.
  - **The length is the time to the next note on the staff when the note sounds from ¾ of that to
    a little past it**: a performer plays legato, holding a note into the next, or lets go a little
    early, and either way the score writes the beat it takes. Held longer (a note under moving
    ones) or let go sooner (a rest after it), its own length.
    - **A little is a quarter of a beat, or of the time to the next note if longer** (2026-12-23,
      asked for by the person, replacing twice that time): a whole note under one on beat four was
      written as a dotted half. The cost is heavy legato: a note held farther than that into the
      next shows its own length. In 83 songs, 2% of the notes changed value.
  - **Notes of a chord with different values are voices**: one stack a value, all at the chord's
    moment, the one reaching highest stemmed up and the others down, as two voices on a staff are
    engraved. A key in two of them is one head, of the longer value.
  - **A staff's silences are written as rests** (2026-12-13, asked for by the person, replacing
    no rests at all): with note values on, a gap with no symbol in it read as something missing,
    where a score has a rest, and a learner reading values needs to see the silence counted too.
    The gap alone said it when it was rhythm read as distance, so the reasoning held only for the
    tail, which still has none.
    - **From where the last note's value ends to where the next starts**, on each staff by
      itself (the grand staff's bass rests while its treble plays): the value written, not the
      sound, so a note written as a quarter and let go early leaves no rest inside its quarter.
    - **Split at every bar line**, as a score never carries a rest over one, and **each piece at
      the steps of the meter, to the nearest sixteenth** (2026-12-23, asked for by the person,
      replacing the longest values that fit from where the silence starts): a half only on beat one
      or three of 4/4, a quarter only on a beat, so a rest never hides where a beat falls. Dotted
      ones are a compound meter's beats and a dotted eighth that starts a quarter. Each stands at
      the moment it starts, as a head stands at its note's. A whole bar is one rest. The bars before
      a part comes in and after it ends, to the song's last beat, have theirs.
    - **None shorter than three quarters of a sixteenth**: a note let go just before the next is
      played legato, not followed by a rest.
    - **A bar or beat line keeps clear of a rest as of a note**, so the rest that opens a bar
      stands after its line.
    - **A rest under or over a beam moves out of its way**, a line gap at a time, as engraving
      moves a rest in a beamed group: drawn on the middle line, a short rest between two beamed
      notes ran through the beam.
    - **Quieter than the notes**, a gray, as they say when not to play.
  - **No ties**: a note over a bar line is one head where it starts, since that is when it is
    played.
  - **Short notes in one beat are beamed** (2026-12-13, asked for by the person, replacing a flag
    on every note): a run of eighths and shorter on one staff, starting in the same counted beat (a
    dotted beat in a compound meter, a note up to 20 ms early counted in the beat it leads into), is
    joined by beams, one for each flag they share and a stub for a lone extra one, as printed music
    writes them. A row of flags, each pointing its own way, was hard to read where several short
    notes come in a row. The stems of a beamed run all point one way, as the note farthest from the
    middle line says; the beam leans with the run by a line gap at most. A note alone in its beat
    keeps its flag.
    - **Eighths alone are beamed by the half bar in 4/4 and by the bar in 3/4** (2026-12-23, asked
      for by the person, replacing the beat for all), as printed music does. Where anything
      shorter is among them, or a triplet, they stay by the beat, and a rest between two beats ends
      the beam. 2/4 stays by the beat, which its scores do more often. In 2/2 eighths alone go by
      the half note and anything shorter by the quarter.
    - **A longer note starting with a short one does not end the beam** (2026-12-23, asked for by
      the person, replacing a flag on each): it is a second voice, held under or over the run, so
      its stem points the other way.
    - The meter stands in for the beaming a score would choose: it is all the file says, and it is
      right for most of what is played.
  - **Measured against 156 staves of printed scores** (2026-12-23), before and after the five
    changes of that day: note values right 93% and 98%, spelling 96.7% and 97.4%, short notes joined
    as printed 88% and 91% in bars of one voice, 76% and 84% in bars of several, bars with every
    rest as printed 69% and 87%. With uneven, generated timing, each gained too.
  - **As good as the file's timing**: a file played in without a click has beats that do not
    match the music, and its values are odd; the tail is there for those.
  - The tail, off: a bar along its line or space as long as it lasts, as the falling notes and
    the chord staff's hold band show length, every head filled.
- **A note outside the key is spelled by its place in the key** (2026-12-23, asked for by the
  person, replacing sharps in a sharp key and flats in a flat one): as the raised first, fourth or
  fifth, or the lowered third or seventh, as C major already did. D minor's raised seventh was D♭,
  and is C♯. Never a double sharp or flat, which printed music has but a learner reads slowly: it is
  written as the natural it sounds as.
- **Accidentals against the key, on every note that differs from it**: the file's key signature
  where it has one, else a key estimated from the notes. Not carried through the bar, as printed
  music does: with bars that do not group the notes, each note reads by itself.
- **A song whose only key signature is C major is read as writing none** (2026-12-13): the staff
  takes the estimated key. Over 5,000 corpus files two written signatures in three are C major,
  and the estimate agrees with only a quarter of them, where it agrees with three in four of the
  other keys written: most are a sequencer's default, not a key anybody chose, and a song in A♭
  read in C is all accidentals. C major written beside another signature, or flagged minor (A
  minor), was chosen, and stands.
- **Grand staff where the range asks for it**: *Auto* picks treble or bass when nine notes in ten
  fit one of them with three ledger lines at most, and grand otherwise, split at middle C, as
  piano music is. Fixed for the song, so the staff does not change while it plays.
- **Clef and key signature stay at the left**, over the notes that have passed, as a score's
  system starts with them.
- **The time signature stands after the key signature** (2026-12-13, asked for by the person):
  the one at the play line's moment, as a score's first system shows it. Its digits are drawn as
  shapes, not text, so they scale with the staff as the clef does.
- **A bar or beat line never crosses a note; it stands in the gap before it** (2026-12-13, asked
  for by the person): drawn at the downbeat's moment, the line ran through the head of the bar's
  first note, which printed music never does. The notes keep their places, since where a note
  stands says when to play it; the line moves instead, into the gap between the notes either
  side, clear of both (in its middle where the gap is too narrow), and stays at its moment where
  nothing is in the way. A note up to 20 ms early is still the bar's, so the line goes before it.
  Moving the notes right of the line, as a score spaces them, was rejected: it would break the
  timing read off the play line.
- **Colors and names as on the chord staff**: blue heads, or the notes' colors with *Staff notes
  in note colors*; letters with *Note names on the staff*.
- **No new field in the saved views**: a view keeps `drawn` and `clef` for every lane; `staff` on
  a lane of notes, and `grand`, are new values of them.
- **No keyboard on the lane**: the staff takes the whole box. The keys held on a MIDI instrument
  stand as hollow heads at the play line instead, in the held-key color, spelled in the lane's key
  with accidentals against it, on the staff each goes on: a head's width left of the line, so the
  player's note stands beside the one to play rather than on it.
- **The loop's A and B are vertical lines on the staff**, at their moments, in the loop marks'
  color and lettered, as they are lines across the falling notes.
- **A click on a note on the staff picks its part**, as a click on a falling note does.
- **The chords' names run along the top of the staff** (2026-12-14, asked for by the person), as
  a lead sheet writes them over the staff: each at the moment it starts, the one sounding at the
  lane's left edge pinned there, a quick change pushed right so none overlaps the one before; in
  the colors of the chords over the lyrics, a chord over dimmer. **The lane's own chords first,
  else the song's**: the chords [the lanes show](#chords-can-be-shown-on-the-piano-rolls-from-the-chart-or-detected-per-part)
  for its parts when *Chords on the lanes* is on and they name some, otherwise those [over the
  lyrics](#a-files-own-chord-marks-are-kept-and-can-be-shown-over-the-lyrics) when they are on, so
  a staff of the melody alone, whose part names no chords, still says what the band plays. With
  both off, none, and the staff keeps its room. **A row of their own, under the lane's label**:
  the label band's left is the label's, of a width the staff cannot know, and a name over the
  staff's lines would cross its notes.
- **Not decided yet**: lyrics under the staff, each syllable under the notes it is sung on; an
  8va line for a passage beyond a set number of ledger lines; transposing clefs (a guitar's treble
  an octave down), so a guitar part sits on the staff as guitar music is written; accidentals
  carried through the bar, as printed music does; a lane of chords on a staff that scrolls
  sideways, in place of the falling chord cards; rests grouped by the beat, as engraving groups
  them, rather than longest first. Open questions in [the staff view
  research](../research/staff-view.md).

## The last chord can be named in the lanes' corner

**With chords on the lanes, the last chord to reach the keyboard can be named in each lane's
top-right corner, in the main text size on a dark plate, until the next one reaches it, or for
two seconds past its end when none follows. A
setting, off by default, under the chords on the lanes; `--last-chord on|off` at the
start** (2026-12-02; experimental until 2026-12-03).

- **Why**: a chord's name falls with its line and is gone once it passes the keyboard, so while
  playing the chord sounding is named only low on the lane, among the notes, or not at all once
  its name has passed. A fixed place answers "what am I playing" at a glance.
- **The chords the lanes show**: the same source as the setting above (the chart, or the part's
  detected chords, at the beat or where struck), so the corner never disagrees with the lines; with
  chords on the lanes off it shows nothing.
- **Kept past its end, for a while**: a detected chord ends with its notes, but the name stays
  until the next chord reaches the keyboard, as a lead sheet's chord holds until the next symbol;
  "last chord that passed" is what was asked. **Two seconds** past the end with no chord after it,
  it goes (asked the same day): a break with no notes names no chord. Two seconds bridges a chord
  played short and the gap before the next; a chart's chord lasts until the next, so its last
  chord stays until the song ends.
- **A lane of chords names its own** (2026-12-06): the keys' or the neck's, from the chords it
  plays rather than the chords on the lanes, since it draws no chord lines and its cards are what
  it reads; asked when a guitar lane showed no corner. It still needs chords on the lanes on, as
  the switch is offered only then.
- **Top-right**: the lane's number and its icons hold the top-left corner.
- **Off by default**: like the chords on the lanes it builds on (settled 2026-12-03: [no setting is experimental](interface.md#no-setting-is-experimental-each-is-in-its-panels-own-groups)).

## The chord played on a MIDI instrument can be named above the keys

**The keys held on the MIDI input are named as a chord, once, above the left end of the keys:
only those under a split, the left hand's. A setting, off by default, with a split
that can be set, middle C at first; `--played-chord on|off` and `--chord-split KEY` at the start**
(2026-12-03; experimental until later that day).

- **Why**: the keys held already show on the keyboard, key by key. What a player learning to comp
  wants to know is what they add up to, and whether it is the chord the song is on. Naming them
  answers that without taking the eyes off the hands.
- **Both hands, split at the setting** (2026-12-05; left hand only until then): keys below the split
  name the left-hand chord and keys at or above the split name the right-hand chord independently, so
  a player holding chords in either or both hands sees both names, while a single-note melody in the
  right hand spells no chord and stays unnamed. **A split the player sets**, rather than a fixed one:
  a keyboard is split where its player splits it, and the app is for any instrument, not the piano
  alone. Middle C to start, where a pianist's hands part; the keys of a piano are the range it can be
  set to.
- **Named exactly, or not at all**: the pitch classes held must be a chord's tones, no more and
  no fewer, and the lowest key held is the bass, so an inversion names itself (`C/E`). Three
  pitch classes at least, as a window of a part needs on the lanes. Keys that spell nothing the
  app knows are left unnamed, as a part that holds no chord is: a confident wrong name is worse
  than none to someone still learning the shape. Where one set of pitch classes is two chords'
  (`Csus2` and `Gsus4`, `Cm7` and `Eb6`), the one rooted on the bass wins: the player's own
  lowest note says which they mean.
- **Beside the input keyboard when shown, else above the left and right ends of the keys, in the
  accent** (2026-12-05): when *Your own keyboard* is shown across the foot of the screen, the left
  and right chords sit in fixed slots to the left and right of that keyboard; when it is off, they
  sit above the left end of the first lane's keys and the right end of the last lane's keys, just
  over the line the notes reach. In the accent, which is what is played everywhere else in the app,
  so it reads apart from the song's own chords on the lanes, which are blue; on a half-clear plate,
  so a note about to land under it still reads. Drawn once, not per lane: one pair of hands plays
  one instrument.
- **With MIDI only**: a build without the `midi` feature has no instrument to hold a chord on,
  and no rows for it in the View panel.
- **Off by default**: the split and the strict name are how it works (settled 2026-12-03: [no setting is experimental](interface.md#no-setting-is-experimental-each-is-in-its-panels-own-groups)); a name
  for keys that spell no known chord is not guessed.

## The "Too narrow" warning skips the All parts side

**Only the player's own lanes show the "Too narrow" banner; the All parts lane and the boxes
of the All parts grid skip it** (2026-12-05). The All parts side is watched as an overview, not
played from, and when it is squeezed the person can already see it without an amber banner covering
the top of every box.

## Part colors stay visible in the Parts panel in Pitch mode

**Each part's number square and timeline in the Parts panel keep their part color even when the
notes are colored by pitch class** (2026-12-05). The part's color identifies the part across the
panel, the lane icons, and the color picker, so dropping it to neutral gray in Pitch mode hid
that identity without helping read the notes.

## Two-line lyrics above the notes

**A setting in the View panel (off by default, remembered; `--lyrics-lines 1|2` at the start)
stacks the lyrics above the notes on two lines instead of sharing one line side by side**
(2026-12-05). Sharing one row saves vertical room for the falling notes, but long lines hide the
waiting line; two stacked lines give each line the full width, shrinking only when needed, as the
lyrics lane already does.

## A combined timeline of the parts on the lanes can be drawn under the seek bar

**The View panel's Timeline under seek bar (off at first, remembered; `--seek-timeline on|off`)
draws the combined activity chart of every part on a lane directly under the seek slider in the
bottom bar** (2026-12-06). While playing with the Parts panel closed, the per-part timelines are
out of sight, so seeing where the parts you are playing come in, peak and drop out across the
whole song required reopening Parts. Putting the combined chart under the seek slider keeps it
aligned with the playhead and loop markers, and clicking or dragging anywhere on the chart seeks
the song.

- **Only the parts on the lanes**: the chart merges the sounding stretches and note onsets of the
  parts whose role is *I play* or *Shown*, normalized to their own busiest stretch (the same
  square-root curve and held-note floor as the Parts panel's timelines), so unplayed accompaniment
  or drums never flatten what the player is learning. With no part on a lane the chart stays empty.
- **Inside the existing bottom bar**: when on, the seek slider shifts slightly upward so the chart
  fills the room below it without taking height away from the stage.

## The widgets are a crate of their own, kept apart as a library

**The widgets, the pictures on them, the text and the color arithmetic are `pm-ui`, a crate that
knows nothing of the app** (2026-12-05): no song, part or language, no catalog key, no environment
variable. `pm-display` builds the screens on it. The UI stays PianoMachine's own, drawn with SDL3
and no widget library: egui, Dear ImGui and Slint were looked at, and each would either change the
look or need restyling down to every widget, while a crate of our own keeps it exactly.

- **Theme passed as a value** (amended 2026-12-09): moved to `songmachine-lib`'s `sm-ui` (`v0.2.0`),
  where the theme is a `Theme` value passed to `Layer::new` so other applications can pass their
  own palettes. PianoMachine keeps its single fixed palette (`pm_display::ui::THEME = Theme::DARK`)
  and the colors of its own meanings (a part shown, alone or off, the MIDI light) beside it.
- **Pictures are split by what they show and what they mean**: `pm-ui` names its shapes for what
  they depict (a gear, headphones, a bookmark), the app names its buttons' pictures for what they
  stand for (Settings, Solo, Views) and maps each to a shape, drawing only the few that are its own
  (the parts, the lanes, the timelines, the row above the notes) on `pm-ui`'s grid.
- **Labels arrive worded**: a font problem is said by the app; a character the font lacks, as the
  lyrics' syllable divider, is a stand-in the app asks for.

It is not shared with KaraokeMachine and mirrors nothing there: KaraokeMachine's window takes
little input and has no widgets of its kind, so there is no counterpart to follow
([the code mirrors KaraokeMachine's](repository.md#the-code-mirrors-karaokemachines) where there is
one). The split is for the boundary itself: the compiler, not a convention, keeps the app out of the
widgets.

## Pocket's All keeps its notes tall, and its keys narrow in portrait

*Holds for the compact layout since [Pocket was retired](foundations.md#one-app-on-every-device-the-screen-chooses-the-orientations-and-pocket-is-retired) (2026-12-12): `compact::lookahead_for`, from All parts' stage or the Stage's shortest lane.*

**On Pocket's All, how far ahead the lane shows follows the stage's height: the stage's height in
points over 130 points a second, between 1.5 and 3 seconds. Portrait's narrow keys are kept: the
lane keeps auto-fit's sections and the player turns the phone for wider keys** (2026-12-06). The
full app keeps its 3 seconds on every stage.

Measured over 3,841 songs sampled evenly from a corpus of about 620,000 MIDI and KAR files (`task
all-range`; the numbers are in [the app's notes](../architecture/app.md#all-measured)):

- **A phone in landscape leaves about 200 points for the notes to fall**, under its safe area, the
  bar and the pads. Over 3 seconds a tenth of all notes are under 5.4 points tall and 12% under 6,
  hard to tell from the line between two notes; over 2 seconds the tenth is at 8.1 points and 5%
  are under 6. The busiest moment of a median song has 71 notes in view at 3 seconds, 52 at 2: the
  busy passages read, as the screenshots of a dense arrangement showed, but the short notes are
  slivers at 3 seconds.
- **So the lane shows less ahead when it is short**: 130 points a second puts a sixteenth at 120
  beats a minute (125 ms) at 16 points, and gives about 2.3 seconds to a phone in landscape and the
  full 3 seconds to one in portrait (about 650 points of stage). Less than 1.5 seconds would leave
  too little warning of what comes. Auto-fit hardly changes with it (35 white keys at the median
  either way), so the keys do not grow busier.
- **On the lanes, each lane's own height** (2026-12-06): two lanes stacked in portrait each have
  half the stage, so each shows what half the stage asks, about 2.3 seconds, rather than the
  stage's 3; side by side they have its full height.
- **Only Pocket**: the full app's stages are an iPad's or a desktop's, 560 points or more, where the
  rule gives 3 seconds anyway; a desktop window made small could use it too, but nothing there has
  asked for it.
- **Portrait's keys**: auto-fit's sections hold a median of 35 white keys (time-weighted; 41 at the
  90th percentile), so across 393 points a white key is 11.2 points at the median, under the
  screen's 12-point warning for 61% of the time. The estimate of about 12 points held. Narrower
  ranges would leave notes off the keys, and the lane is for looking at the whole song, not for
  playing it: it stays as it is, and [the warning is not shown on the every
  lane](#the-too-narrow-warning-skips-the-all-parts-side). Turned to landscape the same keys are
  about 21 points wide.

## Pocket's lanes stretch to fill their width

*Since [Pocket's lanes follow the full app's](interface.md#pockets-lanes-follow-the-full-apps-one-lanes-dialog-up-to-three-lanes-in-a-shape)
(2026-12-12), each lane fills its box of the shape picked, the shapes' boxes split evenly; the
rest holds. Since [stretched keys stop at 0.4 of their
height](#stretched-keys-stop-at-04-of-their-height-so-the-notes-are-not-fat) (2026-12-14), the
cap is 0.4, not 1.05, and binds on a phone too.*

**On Pocket's lanes, each lane fills its whole cell: its keys are the part's range, widened, not
capped against their height and centered. Two lanes side by side share the width evenly; a white
key is held only at three times the full app's cap, 1.05 of the keys' height, which a phone never
reaches** (2026-12-06). The full app is unchanged: its lanes stay as wide as their keys ask.

- **Why**: the full app holds a white key to 0.35 of the keys' height, so a few octaves on a wide
  window do not make fat notes, and centers what is left. On a phone that cap left a part of
  narrow range in the middle of the screen with dark on either side: an octave was about 170
  points of a portrait iPhone's 393, and two lanes in landscape took about 170 and 315 of the 734
  between the insets. On a phone every point of width is a wider key and a wider note to hit, so
  Pocket gives the lanes all of it.
- **Wider keys over the same range, no keys added**: a lane shows the keys its part plays (or
  auto-fit's section), as before; more keys around them would only shrink the ones played.
- **Two lanes share the width evenly, not by their keys**: sized by key count, every white key is
  as wide on both lanes, but a lane changes width each time auto-fit changes its keys, and the
  lanes slide sideways while the song plays. An even share keeps each lane where it is, as the full
  app's equal boxes do; the keys of a narrow part are then wider than the other lane's, which reads
  as the part's own scale rather than as a fault.
- **The keys keep their height**: the narrowest lane a phone draws, one octave across a portrait
  iPhone in one of two stacked rows (or in half of landscape), has white keys about 49 points wide
  and 58 tall. They read as broad keys, their letters and octave numbers clear, the black keys'
  names written across rather than stacked; nothing asked for taller keys, which would take height
  from the notes falling.
- **A cap is kept, high**: with none, a desktop window far wider than tall would draw keys like
  paving stones. At 1.05 of the keys' height it never binds on a phone and only holds such a
  window, centering the keys in their share.
- **All is unchanged**: its one lane is given at least three octaves alone, which already fill the
  phone's width in either orientation; it takes the same switch, so a window it does not fill is
  filled too.

## The lanes are lettered A to F, and a lane keeps its letter

**A lane is named by a letter, A to F, drawn always as a filled badge in the lane's own color; a
lane keeps its letter, color, name and settings for as long as it exists, and the others never
renumber when one goes** (2026-12-12; built in phase 1 of
the lanes work; replaces the cell numbers 1–16 of [the fixed 4 × 4
grid](#every-part-can-be-a-grid-a-box-per-kind-of-instrument) and the
nine numbered lanes of [busy parts on lanes of their own](#busy-parts-can-fall-on-lanes-of-their-own)).

- **Letters, not numbers**: parts are numbered, and a part row showing its own number and its
  lane's number read as two of the same thing. A letter says *lane* at a glance, is easy to say
  and to type (`--lane B:3,4`).
- **Always in a badge**: A to F are also note names, and a lane of chords marked C beside a
  falling C chord would read as one. The badge, filled in the lane's color, is never drawn as bare
  text, so it reads as a tag. Shapes in place of letters were weighed: free of both clashes, but
  hard to say aloud or type, and the command line would still have needed letters.
- **Six at most**: past six, lanes' keys are too narrow to read on most screens, and six keep the
  lane list, the colors and the shapes to choose from short.
- **A lane that empties goes away and frees its letter**; a new lane takes the lowest free one. If
  that is a lane that just went, it comes back with its name, settings and place in the layout,
  until Reset or the song closes. A lane kept as an empty box was weighed, and so was a letter
  never reused: the first leaves boxes nobody asked for, the second runs out of six letters.
- **The color belongs to the letter**, so lane C is the same color in every song and every view.
- **The six colors are the first six lanes' colors from before** (settled 2026-12-12), so lane A
  keeps lane 1's green; all six are light, and the letter on the badge is near black, at a
  contrast of 7 or more on each, so it reads in high contrast and for the color-blind, who read
  the letter where the colors look alike. Six colors chosen apart from the part colors were weighed:
  a lane's color and a part's sit side by side only in a chip and a corner square, where the
  letter tells them apart.
- **A lane comes back only as the same kind** (settled 2026-12-12): a letter taken again by a lane
  of notes brings back the lane of notes that went there, with its name and settings, shown and
  not soloed; a lane of chords made on that letter starts fresh rather than inheriting a name
  like "Right hand".
- **An old view's cells become letters in the order of their numbers** (settled 2026-12-12): the
  cells in use (a part played on them, chords, or the lyrics' own) are lettered A, B, C… in cell
  order, keeping their names and settings; past the sixth, their parts go on no lane.

## A lane shows notes, chords or lyrics

**What a lane shows is chosen when it is made, and changed in its settings: *Notes* (its parts'),
*Chords* (from the song's chart, from the notes of its parts, or from the chord part; drawn as
keys, guitar, ukulele, staff or names) or *Lyrics*. The Lyrics and Chords rows leave the parts
list** (2026-12-12; built in phase 1 of the lanes work; replaces the
lyrics' and the chord chart's rows of [the lyrics as a line of the parts
list](#the-lyrics-are-a-line-of-the-parts-list-and-can-have-a-lane-of-their-own) and of [the
fixed 4 × 4 grid](#every-part-can-be-a-grid-a-box-per-kind-of-instrument)).
The lyrics across the top of the screen stay a View setting.

- **Why**: the lyrics and the chord chart were rows of the parts list that were not parts, each
  with its own exceptions (two roles, a lane chip, no Solo). As kinds of lane they are made where
  lanes are made, and the parts list holds only parts.
- **A lane of lyrics makes no sound**, so it has Hide and none of I play or Solo; it lasts until
  removed, since no part leaving it can empty it.
- **A lane of chords holds parts, and shows their chords; with none it shows the song's**
  (2026-12-13, asked for by the person; replaces "a lane of chords holds no parts", settled
  2026-12-12). Turning a lane of notes to chords keeps its parts, which sound as on a lane of notes,
  with I play and Solo, and the lane draws the chords of their notes in place of the notes. A lane
  of chords with no part on it shows the song's chords, from its **From** (the chart, every melodic
  part together, or the chord part), offered only then; it is the lane the *Chords* row under *Not
  on a lane* makes. *A lane of chords whose last part leaves goes, as a lane of notes does
  (2026-12-13, with [the dedicated lanes](#the-songs-chords-and-the-lyrics-are-dedicated-lanes);
  it stayed, as the song's chords, before).* **Why**: the
  2026-12-12 rule took a lane's parts off when it turned to chords, with no way to turn it back,
  which confused; and a player picking Chords on the lane of the parts they play means those
  parts' chords. The song's chords are a different thing, kept apart on a lane of their own.
- **A lane changes between notes and chords keeping its parts, never to lyrics while it has any**
  (2026-12-13): lyrics would take them off. *A lane with no part, the song's chords or the lyrics,
  changes to nothing ([the dedicated lanes](#the-songs-chords-and-the-lyrics-are-dedicated-lanes),
  the same day); before, the song's chords turned to lyrics and back.*
- **Detected chords, on a lane of chords with no part, come from the song's melodic parts
  together** (settled 2026-12-12).
- **One lane of lyrics at most; lanes of chords, any number** (settled 2026-12-12): there is one set
  of words, while the same chords drawn as keys and as a guitar beside each other is useful.
- **Any lane can be removed from its settings** (settled 2026-12-12); a lane of notes removed lets
  its parts go on no lane, where they are heard. **A lane with parts on it, or of chords or
  lyrics, asks for a second click first** (2026-12-13, asked the same day): its row reads
  *Sure? Remove lane* and a notice says to click again, as Reset does, since one click lost the
  parts' places or the chords' settings. An empty lane of notes, which holds nothing, goes at once.
- **A lane turned to chords in a song with no chart takes Detected** (settled 2026-12-12 while
  building phase 1), as a new lane of chords does: *Chart* would draw nothing there, and is dimmed
  in its list.
- **The lyrics show while L is on, or while a lane of lyrics is shown and All parts is off**
  (settled 2026-12-12 while building phase 1). A lane of lyrics is asked for to see the words, so
  it shows them whatever **L** says, on the lane, and the line above the notes gives its room
  back; hidden, or under All parts, which draws no lane of the player's, the words are on the line
  above the notes while **L** is on, and nowhere while it is off.

## The song's chords and the lyrics are dedicated lanes

**A lane made to show the song's chords or the lyrics is a dedicated lane: it holds no parts,
what it shows never changes, and its card says what it is** (2026-12-13, asked for by the person,
from a lane of the song's chords whose card offered a + to add a part).

- **Which lanes**: a lane of chords with no part on it (the song's chords, from *New lane*'s
  *Chords* or the row under *Not on a lane*) and the lane of lyrics. A lane of notes turned to
  chords, which draws its parts' chords, is not one: it takes parts as a lane of notes does.
- **It takes no part**: no + on its card, left out of every part's lane chip list (the Lanes
  panel's and the Parts panel's) rather than listed dimmed, and passed over by the number keys,
  **Alt** and **Alt+Shift**. **Why**: a part put on the song's chords turned the lane into its
  parts' chords, silently swapping what it drew; a lane that cannot take one has nothing to offer
  in those lists.
- **What it shows is fixed**: its settings have no *Shows* row, and lyrics are made from *New lane*
  alone, no lane turning to them. **Why**: turning the song's chords to lyrics, or the lyrics to
  chords, is removing one lane and making another; a kind that cannot change keeps a dedicated
  lane what it was made as.
- **Its card says so**: after the letter badge, the square with the picture of what it shows (blue
  with stacked notes, pink with a speech bubble), as its row under *Not on a lane* has, and while
  unnamed *Song chords* or *Lyrics* in ink in place of the dim *Lane*. The letter badge stays, as
  every lane is named by its letter.
- **A lane of its parts' chords goes with its last part**, as a lane of notes does, and comes back
  as it was on its letter, as one does. Kept with none, it would have become the song's chords, a
  lane of another kind, locked against the part just taken off. A dedicated lane removed comes
  back only as itself.
- **No new kind in the saved views**: dedicated is a lane of chords with no part, or of lyrics,
  so a view saved before keeps every lane it had; a lane of chords saved with no part opens as
  the song's chords, which is what it drew. A new kind or a flag was weighed: it would have needed
  a new view field, and a lane of chords with no part that is not the song's has nothing to draw.

## The lanes stand in a layout of boxes split in two

**Where the lanes stand is a layout of its own, set apart from which parts are on them: the stage
is a box, split left/right or top/bottom, each half a lane or split again. Each lane fills its box,
which keeps its size while the song plays** (2026-12-12; built in phase 2 of the lanes work; replaces [the fixed 4 × 4
grid](#every-part-can-be-a-grid-a-box-per-kind-of-instrument), Equal boxes,
the row heights, and lanes as wide as their keys).

- **Why**: the grid tied a lane's number to its place, so putting a part on a lane also laid the
  screen out, and it could only make rows. The person wanted a lane the full height on the left
  with, at its right, one lane across the top and two side by side under it: a split tree draws
  that and every shape the grid did. Rows and columns with spans, as merged cells in a
  spreadsheet, were weighed: as able, but harder to reach that shape by touch.
- **Nobody has to arrange anything**: a new lane halves the largest box along its longer side. A
  hidden lane's box closes up and comes back where it was when shown.
- **A new lane takes its letter's place in the reading order** (2026-12-13): before the first lane
  with a later letter, or last. Of boxes the same size, the one beside that place is halved, so no
  lane moves; when a larger box is elsewhere, it is halved and the lanes between it and that place
  each move one box on. **Why**: *Shapes* offers every shape with the lanes in letter order, and a
  new lane halved into the first box broke that: lanes A over B with C added stood A, C | B, a
  shape the list did not have, so none of its shapes was checked. Lanes the person put out of
  order keep their order.
- **Arranged two ways**: *Shapes*, the shapes for the lanes there are (2 for two lanes, 6 for
  three, 22 for four), picked from a list; and *Arrange* on the Stage, where a lane dragged by its
  label onto another's edge docks there and onto its middle swaps the two. A drag works the same by
  mouse and by finger. The dividers drag, snapping at ¼, ⅓, ½, ⅔ and ¾. **Over a divider, and
  while it is dragged, the mouse pointer is the system's two-way arrow** (2026-12-13): left-right
  for an upright one, up-down for a flat one, as a window's edge shows it can be dragged; the gap
  is thin and nothing else says it moves.
- **A click on a shape in the list stands the lanes in it and leaves the list open; a right-click,
  or a long press, stands them in it and is done** (2026-12-13), on the Stage's list and the Lanes
  sheet's alike: with 22 shapes for four lanes, trying them one after another is how one is chosen,
  and reopening the list for each was the cost. Trying is the common case, so it is the plain
  click; the right-click closes the list and ends arranging as *Done* does, once the shape is the
  one. This swaps the first cut of the same day, where the right-click tried a shape and the click
  closed the list.
- **Boxes of fixed size, keys stretched to fill them**: a lane as wide as its keys made the lanes
  slide sideways as auto-fit changed the keys, and made a layout impossible to plan. A box keeps
  its size; its keys fill it, capped against their height and centered, as [Pocket's
  lanes](#pockets-lanes-stretch-to-fill-their-width) already do. Sizing a new box by its keys was
  weighed and turned down for the same sliding.
- **All parts keeps its own grid**, made for the player, a box per kind of instrument: it is the
  quick look at the whole song, not something to arrange.
- **A clean break**: a view saved before puts back its parts, on lanes lettered in the order of
  its cells, in the default shape; the shape it stood in is not kept, and the command line's cell
  numbers are refused.
- **A lane of drums in a box keeps today's rule** (settled 2026-12-12 while building phase 2):
  drums fall in tracks only on a lane of their own, as [Drums are a row of
  pads](#drums-are-a-row-of-pads-and-fall-in-tracks-only-on-a-lane-of-their-own) says; in a box
  the tracks and pads stretch to fill its width as keys do, since a box is a lane like any other,
  only fixed in size.
- **No small map: Arrange works on the Stage** (settled 2026-12-12 while building phase 2). While
  arranging, *Shapes* and *Done* stand in a bar across the top of the Stage, and a panel drawn
  over the Stage (a narrow window, a tablet in portrait) closes, so Arrange needs nothing of the
  panel. A small map of the boxes on the Lanes panel, for a tablet in portrait, was weighed: it
  would be a second place to arrange from, smaller than the Stage it pictures, when closing the
  panel uncovers the Stage itself.
- **Shapes for five or six lanes are a short list** (settled 2026-12-12 while building phase 2):
  one row, one column, two rows (the top row the larger half) and two columns; with six, also
  three rows of two and three columns of two. Every shape is offered up to four lanes (2, 6 and
  22); for five and six there are 90 and 394, too many to pick from, and the rest are reached by
  dragging.
- **Views and `--layout` keep the tree as its text form**, such as `A:40|(B/(C|D))` (settled
  2026-12-12 while building phase 2): `|` side by side, `/` one over the other, a share as a
  percent after a box's first side where it is not an even run's. The same text is read and
  written in both places, and a person can type it.
- **A lane gone keeps its place** (settled 2026-12-12 while building phase 2): the leaf of a lane
  that went stays in the tree, closed up as a hidden lane's is, until its letter is taken by
  another kind of lane, or Reset, or the song closes, so a lane made again comes back where it
  stood, as [its name and settings
  do](#the-lanes-are-lettered-a-to-f-and-a-lane-keeps-its-letter).

## Stretched keys stop at 0.4 of their height, so the notes are not fat

**A lane's keys stretch to fill its box only until a white key is 0.4 of the keys' height wide;
past that the keyboard is centered, dark on either side. The notes fall as wide as their keys, as
everywhere. A white key is never held narrower than its note's letter needs at its largest**
(2026-12-14). This replaces the cap of 1.05 that [the
boxes](#the-lanes-stand-in-a-layout-of-boxes-split-in-two) and [Pocket's
lanes](#pockets-lanes-stretch-to-fill-their-width) had.

- **Why**: keys stretched up to 1.05 of their height dropped notes as wide as they are: on an iPad
  in landscape a chord of three or more read as one wall of color, the notes touching and the gaps
  between them gone.
- **Narrower keys, not narrower notes**: a cap on the notes alone, centered on keys still
  stretched, was built first and turned down the same day. The notes at the keys must be as wide
  as the keys they fall onto, or where a note lands no longer reads; dark beside the keys is the
  smaller cost.
- **0.4, a little over the full app's 0.35 cap on keys**: the person judged a lane with keys about
  0.39 of their height wide good as it was. At 0.4 such a lane is untouched.
- **The letter comes first**: a note's letter is what is read while playing, so however short the
  keys, a white key stays wide enough for its note's letter at its largest (`WHITE_FOR_LETTER`). A
  lane with no room for that is as narrow as its room makes it.
- **Phones too**: an octave across a portrait iPhone, keys about 0.8 of their height wide before,
  is now about half the width, centered. Pocket's lanes filled the phone so each note was wider;
  that is now traded for notes that stand apart, the same rule on every screen.

## A falling note's letter grows with its lane's keys

**A falling note's letter is drawn at the largest whole text scale, from 2 up to 4, that fits
across a white key's note in its lane; a short note, or a black key's, takes a smaller one where
it has no room. The keys' own letters stay at 2** (2026-12-14).

- **Why**: the letter stopped at scale 2, 16 pixels, whatever the note's width. Once [stretched
  keys stopped at 0.4 of their height](#stretched-keys-stop-at-04-of-their-height-so-the-notes-are-not-fat),
  the person read the letters as smaller than before: the letter was the same, but on a large
  screen a note about 40 pixels wide held a letter well under half its width, hard to read at
  the keyboard from a step back.
- **By the lane's keys, not each note's box**: every white key's note in a lane with the room
  takes the one size, so the letters do not jump between notes; a lane too narrow for more keeps
  2, as before. Only a note too short for it, or a black key's narrower note, steps down.
- **Up to 4, as the chord cards**: 4 is the largest the chord cards' letters already take, so a
  lane's notes and its cards read alike.
- **The color is unchanged**: a letter is a dark shade of its note's own color on a light note,
  light gray on a dark one, as since note names came (2026-11-30); never plain black.
- **A sharp's # is half its letter, rounded up**: by a letter at 3, the # was the debug font's
  least, 8 pixels, too small to see on a black key's note; it is now 16, as by a letter at 4. By
  the letter at 2, still the size on narrower keys, the # stays at 8.

## A lane of notes can simplify them: repeats merged, one octave

**A lane of notes has a *Simplify* setting, *As written* by default or *Repeats and octaves
merged*, which draws a strummed or doubled accompaniment with far fewer notes: a key struck again
and again in the same chord is one long note, cut across where it is struck, and of a chord's
keys of one letter only the lowest is drawn** (2026-12-14, asked for by the person: songs that
add notes and octave doubles to sound richer were hard to read).

- **Why these two**: they are what makes such a part busy without changing what it plays. A
  strum repeats the same keys every beat, and a rich voicing doubles its letters an octave or two
  up; merged and folded, the part reads as the chords it is. Other ways were weighed: the top note
  alone (a tune's line, but it drops the harmony an accompaniment is for) and the chords alone,
  which a lane already does by showing *Chords*.
- **Merged while the chord is the same**: a key struck again less than 250 ms after it ended (or
  while it sounds), in a chord with the same keys as the strike before, lengthens that note; a
  note alone is a chord of one, so a picked note again and again merges too. A new chord starts
  new notes, even on keys it shares with the one before: merged through a chord change, a staff
  showed the new chord without its common tones.
- **The lowest of each letter**: the bass of the voicing, and the chord in close position above
  it. Per part, never across parts, so two instruments doubling each other each keep their notes.
- **The strikes still show**: a dark cut across the long note where the key is struck again, so
  the strumming's rhythm reads; on a staff the note is written once, as long as it lasts.
- **The lane's own setting**, as its clef is: a lane of the tune would merge its repeated notes,
  so it is for the lanes of accompaniment. Saved with the lane (`simplify` in a view, left out at
  its default), `--lane-simplify L:on|off` at the start, and `simplify` among a lane's settings in
  the API, which the admin page shows with the others.
- **What is drawn only**: the sound is the file's, and the parts band, the every lane and the
  keyboard's fit are unchanged. [Wait mode](playback.md#the-song-can-wait-for-the-players-notes-on-one-lane)
  is the exception (2026-12-14): on a simplified wait lane it waits for the notes as drawn.
- **Not decided yet**: the keyboard fitting a simplified lane's notes rather than all of them;
  merging the same key across parts on one lane.

## A lane of drums splits its hits by sound or by drum, its sounds in shades of their drum

**A lane of drums has a track per drum (six, as the narrow row of pads has) unless its *Drums*
setting says *Every sound*, a track per drum sound (thirteen); in either, the sounds of one drum are shades of
its color, lighter to darker left to right; and the row of drum pads across the foot of the
screen gives way to a lane of drums on the Stage** (2026-12-13, asked the same day).

- **Why by drum**: thirteen tracks split the hi-hat three ways and the toms three ways, which a
  player who reads the groove rather than the kit does not need; six are wider and easier to
  follow. It is the lane's own setting, as the clef is, since one lane of drums may be read for
  the groove and another, in another view, for the kit. Saved with the lane (`drums` in a view,
  left out at its default), and `--lane-drums L:sounds|drums` at the start.
- **By drum is the default** (2026-12-13, asked the same day): one of each drum is what most
  players read, and the thirteen sounds are there for the one who asks. A view saved before
  that, with the old default left out, now shows its drums by drum too, and so does the grid's
  drums box, which has no setting of its own.
- **Offered only on a lane of notes with a drum part on it**: on any other lane it would change
  nothing.
- **Shades, not new colors**: each drum keeps the color it has everywhere (pads, tracks, the
  narrow row), so a sound still reads as its drum; the three hi-hats looked the same side by side,
  so each sound is a shade of it. A drum of one sound (the kick, the other drums) keeps its color.
- **The foot row gives way**: with *Drum pads always* on, the row showed the drums a second time
  under a lane of drums, which has pads of its own, as [the grid's drums
  box](#every-part-can-be-a-grid-a-box-per-kind-of-instrument)
  already makes it do.

## The lyrics can be a chord sheet

**A lane of lyrics can be drawn as a chord sheet**: the whole song's words on one page, the chords
over them, the line being sung highlighted where it stands (2027-01-01). It is a choice of the
lane's *Drawn as*, **Sheet** beside **Karaoke**, the two rows a lane of lyrics had.

- **Why**: in amateur band rehearsals everyone plays from such a sheet. The person asked for one
  that follows the song.
- **One page, rolling up**: one column, in letters all as wide, a blank line between lines, moving
  at a steady pace with the song. The first cut, the same day, stood still, fitting the whole song in up to four columns of smaller letters, and
  turned a column at a time. On trying it the person asked for a single column, larger letters,
  more room between lines, a smooth scroll and a monospace font, as the sheets their band uses
  have.
- **The line being sung stays in the middle**, give or take half a line, the first and the last
  too, with blank over the one and under the other. The person asked for it on the second trial,
  where it stood three tenths down; and for margins at the sides, now 7% of the width each.
- **The letters follow the lane, and a setting**: five or six lines are in sight, so a larger
  window has larger letters. Where the song's lines would not fit across, they are smaller
  instead; the longest few are shrunk alone, so one long line does not shrink the rest. *Chord
  sheet letters* in the View panel, asked for on a trial, makes them *small* (0.7 times), *medium*
  (the default, up to 2.8 times the app's text) or *large* (1.4 times). It is the app's, as it suits
  the reader and the screen rather than a song. **No fourth size**: in about 1,400 songs, in a
  window 1,728 wide, *large* is held back by the lines' width in half of them, and 1.8 times would
  be in eight of ten.
- **The system's own monospace font**, as the app's other text is the system's; the other font
  where there is none.
- **Chords without words are written**: up to four after the line's last word, as paper sheets
  write a turnaround, and more as rows of their own. The chords over the karaoke rows leave them
  out, as there is no place for them there.
- **A lane's settings, no new format**: a lane already kept what it is drawn as, where its chords
  come from and whether it simplifies. A sheet uses the three, so views, the API and the phone
  remote carry it as they are.
- **The chart first, then detection over every part together**, which the
  [research](../research/chord-detection.md) found best, rather than the chord part alone.
- **It says when it may be wrong**: the head of the sheet names the source and rates detected
  chords in words, and a chord more likely wrong than most is drawn dimmer. A band that trusts a
  wrong chord learns it wrong. The first cut put a **?** after the name, which was read as part of
  it.
- **Whole chords at first**, detected or not, as the person asked on trying it. The first cut
  started detected ones as triads, which against charts were right 85% of the time, sevenths 80%
  and a slash chord's bass 60%. *No sevenths or basses* is one choice away.
- **It only follows the song**: a click on a line does not go there, and neither wheel nor finger
  scrolls it. The first cut did both; the person asked for neither, as no other view does it.
- **Spelled by the key**, the file's or an estimate: `Ab` in F, `G#` in E. As on
  [a staff](#a-lane-of-notes-can-be-drawn-on-a-staff-that-scrolls-sideways), a file that writes C major alone is taken to
  write none. An estimate is one key for the whole song, so a song that changes key and does not
  write so keeps one key's spelling.
- **Left out**: names of sections, such as *Chorus*, which files seldom carry; songs with no words,
  which would need a grid of bars; and correcting a chord by hand.
