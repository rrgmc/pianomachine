# Plan: lanes first

**What**: the parts, the lanes and where the lanes stand on the screen pulled apart into three
layers, each set in one place. A part only goes on a lane or on none; a lane is lettered A to F,
shows notes, chords or lyrics, and is where the player says *I play this*; and the lanes stand in a
layout of their own, boxes split in two, arranged freely. The Lanes panel becomes where a song is
played, and Parts its configuration. Why, and what is settled, is in the decisions:

- [A part goes on a lane or on none, and the lane says who plays it](../decisions/parts.md#a-part-goes-on-a-lane-or-on-none-and-the-lane-says-who-plays-it)
- [The lanes are lettered A to F, and a lane keeps its letter](../decisions/display.md#the-lanes-are-lettered-a-to-f-and-a-lane-keeps-its-letter)
- [A lane shows notes, chords or lyrics](../decisions/display.md#a-lane-shows-notes-chords-or-lyrics)
- [The lanes stand in a layout of boxes split in two](../decisions/display.md#the-lanes-stand-in-a-layout-of-boxes-split-in-two)
- [The Lanes panel is where a song is played; Parts is its configuration](../decisions/interface.md#the-lanes-panel-is-where-a-song-is-played-parts-is-its-configuration)
- [A choice of more than two values opens a list](../decisions/interface.md#a-choice-of-more-than-two-values-opens-a-list)
- [Pocket's lanes follow the full app's: one Lanes dialog, up to three lanes in a shape](../decisions/interface.md#pockets-lanes-follow-the-full-apps-one-lanes-dialog-up-to-three-lanes-in-a-shape)

It replaces the fixed 4 × 4 grid, the four roles on every part row, the Lyrics and Chords rows of
the parts list, Equal boxes, the row heights and lanes as wide as their keys. It is a clean break:
old views put back their parts but not the shape their lanes stood in, and the command line's cell
numbers go.

## The model

- **A part** has a lane (A–F) or none. On no lane it is heard and nothing of it falls. Its Solo and
  Mute stay, on the Parts screen only, as tools for finding a sound, not for practice.
- **A lane** has a letter, its color (the letter's, always), a name, what it shows (*Notes*,
  *Chords* with its source and how it is drawn, or *Lyrics*), and three switches: **I play** (its
  parts fall and are silent, for the player to carry), **Solo** and **Hide**. A lane of chords or
  lyrics makes no sound, so it has only Hide.
- **A lane exists while it holds something**: a lane of notes while a part is on it; a lane of
  chords or lyrics until it is removed. One that empties goes away, its box closes up, and its
  letter is free. A new lane takes the lowest free letter; if that is the lane just gone, it comes
  back with its name, settings and place in the layout, until Reset or the song closes (today's
  "a removed lane's name comes back" rule, widened).
- **The layout** is a tree: each node a lane, or a split of two nodes left/right or top/bottom at a
  ratio. A hidden lane's box closes up and comes back where it was when shown. A new lane halves the
  largest box along its longer side.
- **What the roles become**: today's Play is a part on a lane with I play on; View, on a lane with
  I play off; Hear, on no lane; Off, on no lane and muted. The engine's play and mute switches stay;
  the panels stop showing them as four roles.

## Phases

Each phase is a pull request of its own, after which the app is whole and releasable.

1. **The model and the panels.** Lanes lettered A–F with stable identity; a part's lane chip opens
   a list of the lanes by letter and name, *No lane* and *New lane*; I play, Solo and Hide on the
   lane; lanes of notes, chords and lyrics, with the Lyrics and Chords rows gone from the parts
   list. The Lanes panel first in the title row and on Tab, a lane a card (its letter badge, name,
   a badge for what it shows that opens the lane's settings, its three switches, its parts inside,
   *Add a part*), *New lane*, and the parts on no lane under *Not on a lane*. Parts as the
   configuration screen: Solo, Mute, color, timeline, lane chip, by channel, the chord part and
   the lyrics' tune. Every stepping button becomes a list (below). A song opens on All parts with
   the Lanes panel open. Until phase 2 the lanes stand as today's stage draws them: in one row,
   lettered in order, each as wide as its keys.
2. ~~**The layout.**~~ Built (2026-12-12): the tree is `pm_display::Layout`, kept in `Lanes`; see
   [the display](../architecture/display.md) and [the app](../architecture/app.md). The split tree, fixed boxes with keys stretched to fill them (capped, centered,
   as Pocket's are), dividers dragged and snapped at ¼, ⅓, ½, ⅔ and ¾; *Arrange* on the Lanes
   panel's header turns the Stage into a place to drag a lane by its label onto another's edge
   (docks it there) or middle (swaps the two), with *Shapes* listing the shapes for the lanes there
   are, and *Done*. Equal boxes, the row heights' popup and the 4 × 4 picker go. Views save the tree.
3. **Pocket.** The Parts and Lane settings dialogs become one Lanes dialog with the parts in their
   lanes and *Not on a lane* under them; I play on the lane; up to three lanes, A to C; a *Shape*
   choice among the shapes for two or three lanes, each turned with the phone (every split flips
   direction), with no dragging. `pocket-lanes/<song id>.json` takes the lanes and shape, and a file
   of the old form starts the song as new.

## In each phase

- **Lists for choices** (phase 1): a lane's *what it shows*, *from*, *drawn as*, *bass* and *clef*;
  the colors; the lyrics' position; every other button that steps through three or more values,
  in every panel. A list opens under its button, the current value checked; a tap picks and closes.
  On/off switches stay switches. `pm-display` gets the list as a widget of its own, used by every
  panel and by Pocket's sheet.
- **Views** (phases 1 and 2): views schema v3 stores lanes by letter with their settings and,
  from phase 2, the tree. A v1 or v2 view puts back its parts on lanes lettered in the order of
  its cells and stands them in the default shape; nothing of its old shape is kept.
- **Command line** (phases 1 and 2): `--lane B:3,4`, `--lane-name "A:Right hand"`,
  `--lane-type C:chart`, `--lane-instrument C:guitar` and the rest take a letter; `--lyrics-lane`
  becomes `--lane-type D:lyrics`; phase 2 adds `--layout`, such as `A|(B/(C|D))` (`|` side by
  side, `/` one over the other, a ratio as `A:40|B`). Numbers for lanes are refused with a message
  that names the letter form.
- **Keys** (phase 1): Alt with a part's number still moves it to the next lane; whether lanes get
  keys of their own (such as Alt+Shift with A–F for I play) is checked against [the keys for
  parts](../decisions/interface.md#the-keys-for-parts) and settled there before it is built.
- **The API** (phase 1): any lane it names takes the letter; checked against `pm-api`'s routes.
- **All parts** keeps its automatic grid; the corner square on a part's picture takes the lane's
  letter badge colors.
- **Docs, in the same change as the code**: the guide's Parts and More lanes sections rewritten
  around the Lanes panel; the architecture notes for the display and the app; the old decisions
  this replaces marked so (each new decision lists them); `docs/architecture/from-karaokemachine.md`
  if anything copied changes; every locale's catalog in step with `en.ftl`.
- **Tests**: the lane identity rules (lowest free letter, the comeback, renumbering never
  happening), the tree (split, dock, swap, remove, hide and show, ratios and snaps, the default
  split), the role mapping above, the old views' conversion, the command line's parsing, and
  Pocket's shapes turned.
- **Screenshots**: the README's pictures are redrawn in a pull request of their own once phase 2
  is out, with `task screenshots`, never in these.

## Open, to settle while building

- ~~The letter badge's look where it is small, and in high-contrast or color-blind use~~: settled
  in phase 1 (a near-black letter on the six light colors; the corner square drops the letter where
  it would not read). See [the decision](../decisions/display.md#the-lanes-are-lettered-a-to-f-and-a-lane-keeps-its-letter).
- ~~Whether a lane of drums keeps today's rule (tracks only on a lane of its own) unchanged in a
  box~~: settled in phase 2, it does, its tracks and pads stretched to the box. See [the
  decision](../decisions/display.md#the-lanes-stand-in-a-layout-of-boxes-split-in-two).
- ~~Whether *Arrange* also works from the Lanes panel without the Stage in view, as a small map,
  for a tablet in portrait~~: settled in phase 2, it does not; a panel over the Stage closes when
  Arrange starts. See the same decision.
- ~~The six lane colors~~: today's first six, settled in phase 1 in the same decision.
