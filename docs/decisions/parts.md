# Parts

> Product decisions, each with the reasoning that produced it: what the product must do, and why
> it is that way. Part of [`docs/decisions/`](README.md); how the thing is built is in
> [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md).

## A part is a list of selectors

**A part is a named, curated slice of a song that the player takes over as one unit, and it is a
list of selectors, each `(track?, channel, time range?, key range?)`** (2026-11-30). A note belongs to
the part if any selector matches it.

A part cannot simply be a channel, because real files do not keep one instrument per channel:

- one instrument may be spread over **several channels**: a selector per channel;
- an instrument may **move between channels** during the song: time ranges follow it;
- one channel may carry **two hands** of a piano: key ranges split it, such as left and right hand;
- a format-1 file may put two instruments on one channel in **different tracks**: the track splits
  them.

A note-off belongs to the part of the note-on it ends, so a range that ends mid-note cannot leave a
note hanging.

## Playing a part and muting it are separate switches

*The switches stay; the panels show them as [a lane, or none, and the lane's I play](#a-part-goes-on-a-lane-or-on-none-and-the-lane-says-who-plays-it) (2026-12-12, as the lanes work built it).*

**Each part has two switches: play (the player plays it, so its notes are drawn) and mute (it is
silent).** They are independent (changed in milestone 2, 2026-11-30). A part being played can stay
audible as a guide, or be muted so the player carries it alone; a part not being played can be muted
to thin the accompaniment.

The first design had one switch, where muting a part meant playing it. Trying it showed that learning
a part wants the original still sounding at first, so the two were separated.

Notes covered by no part sound unless a part is soloed. They are never drawn, but for their drum
hits with the tracks always shown, which fall as guides.

## A part can be soloed

**Each part has a third switch, solo: while any part is soloed, only the soloed parts sound; the
others and the notes in no part are silent** (2026-12-01). It is the quick way to hear one part on
its own, to learn how it goes, without muting every other part one by one and unmuting them after.
Several parts can be soloed at once, to hear two hands or a section together. Solo and mute are
separate switches as in a mixer: a soloed part that is muted stays silent, and unsoloing gives back
the mutes as they were. Solo changes only what sounds, never what is drawn.

## Parts never overlap

**No note may belong to two parts.** The Builder refuses to package parts that share a note, naming
the notes, and a package that has them anyway is refused when its song is opened (2026-11-30). The
player never has to work out which of two parts a note is in.

## A loose file opens with the Builder's suggested parts

**A MIDI or KAR file opened outside a package opens as the Package Builder would first package it:
its automatic fixes and its suggested parts, with the By channel switch a packaged song has**
(2026-12-04). The suggested parts split a channel where its instrument changes and are
[listed by General MIDI family, the drums last](#parts-are-listed-by-general-midi-family-the-drums-last),
so a loose file reads as cleanly as a package's song nobody has edited yet; the scores the
song list shows before opening a picked file are worked out with these same parts, so they describe
what opens. By channel is one switch away for a line the suggestion merged. If the suggested parts
cannot be prepared, it opens by channel.

## Parts by channel

**Parts by channel are automatic: one per channel**, named by the General MIDI program the channel
has when its first note plays; the drum channel is "Drums" (2026-11-30). Repeated names get " 2",
" 3". Until 2026-12-04 a loose file opened with them, which made any file playable at once.

**Per channel, not per track and channel** (found in milestone 2, 2026-11-30): many files put each
drum on its own track, which gave six parts called "Drums". Channels are also what the synthesizer
hears, so ports that share a channel share a part; a package's selectors can still split them by
track.

## Parts are listed by kind of instrument, the drums last

**Automatic and suggested parts are grouped by kind of instrument, in General MIDI's broad order
(keys, mallets, guitar, bass, strings, voice, brass, winds, synth, effects), then the drums; within
a kind they stay in the order they first play** (2026-12-04; until then only the drums moved, to
the bottom, since 2026-12-02). Every song's list then reads the same way, so a player finds the
piano at the top and the bass in the same region each time, instead of wherever the file first
struck them. GM's order is the standard order for MIDI instruments and already starts with the
keyboards and ends with the drums apart; orchestral score order was passed over because it puts
keyboards in the middle and strings last. No group headings are shown: the parts are only put
together.

**The kinds are the eleven the pictures and the colors use, not GM's sixteen families**
(2026-12-04, later the same day; until then the order was GM's sixteen, the runs of eight programs
in its own order). GM puts the chromatic percussion between the pianos and the organs, so a song
with two pianos, a vibraphone and an organ listed the keyboard picture, the mallet picture and the
keyboard picture again, with the organ cut off from the pianos it belongs with. Folding to the
eleven kinds puts every part that shares a picture and a color together, which is what a grouped
list is read for. The two foldings have to agree, so `pm-display` holds a test over both.

**A package's curated parts are grouped the same way when the app opens them; within a family
they keep the order the curator saved** (2026-12-04; until then a package kept the order it was
saved in, so its list read differently from the same song by channel, and packages saved before
the family order came in listed the bass or the effects first). The package itself is not
changed, and the Package Builder still shows and edits the saved order. Saved views find their
parts by name and channels, so they follow the parts to their new places.

## A packaged song can be played by channel instead of its curated parts

**A song from a package can be switched, from the control strip (the Parts panel's By channel
switch since 2026-12-02), between its curated parts (the
package's) and [parts by channel](#parts-by-channel),
and switching carries on from where the song was** (2026-12-01; it started again from the
beginning until the same day). A curator's parts are the
simple answer for most players, but a grouping that suits one learner can fold away the line another
wants, such as a short figure merged into a part with the sung line; by channel, every line in the
file can be picked. It also shows what the curation changed.

- **Only how the notes are grouped changes**: the song's fixes and default transpose apply in both,
  since they correct the sound, not the parts.
- **The switch reopens the song**, as opening any song does: the play, mute, solo and hide switches
  start fresh, and the screen and the keyboard fit are worked out for the new parts. Carrying them
  over would mean mapping a curated part onto channels it may only partly cover.
- **But it keeps the song's place** (2026-12-01): the position, playing or paused, the A–B loop and
  the transpose, as KaraokeMachine's SoundFont switch keeps the song and its position. Starting
  again sent the player back to the beginning just when they wanted to compare the two groupings at
  the bar they were on. The switch now sounds like a short cut: the notes sounding are released and
  the song comes in again where it was.
- **A loose file has the switch too** (2026-12-04): it opens with the suggested parts, as
  [a loose file opens](#a-loose-file-opens-with-the-builders-suggested-parts). Until then it had
  none, its parts already being by channel.
- **A song the Package Builder sends has the switch too** (2026-12-01): it carries curated parts as
  a package's song does, and the curator gets to see what the curation changed. **C** switches as
  well as the panel's button.
- **The choice is not remembered**: a song opens with its curated parts every time.

## Every song opens as it was left, and views keep setups by name

**A song opens with the setup it was left in: its lanes, where they stand, each part's lane and
switches, the colors and the drum tracks, remembered without a name on the device. Views stay, for
setups kept by name, put back with a click and shared** (2026-12-12, with [one app laid out for
its screen](foundations.md#one-app-laid-out-for-the-screen-it-is-on-pocket-becomes-the-full-apps-compact-mode);
amends [views](#a-songs-parts-can-be-saved-as-views-kept-by-the-player), where a song opened with
its curated parts until a view was picked).

- **Why**: Pocket remembered each song's lanes without asking, and the full app made the player
  save a view to keep anything. One app keeps one way: what was left is what comes back, on a phone
  and on a computer, and a name is for a setup worth keeping apart from the last one.
- **Reset still starts over** from the song's curated parts, and the last setup follows.
- **Kept by the song's hash, as views are**, on each device, never in the package; Pocket's
  per-song files are read once into it.
- **Beside the views folder the device uses by default** (`PianoMachine/Last` in the documents),
  whichever views folder the person chose, so it is never moved, exported or imported with the
  views; `PM_VIEWS` set and empty keeps none (2026-12-12, as built).
- **Every change is kept, Reset's included**: a song once set up keeps its file, so Pocket's file
  for it is read only while it has none, once, and left in place (2026-12-12).
- **Lanes or switches given on the command line start the song as new**, then set what they say,
  so a command line shows the same every time (2026-12-12).
- **The speed it was left at comes back with it, and a song never slowed down plays at its own
  tempo** (2026-12-14; the speed had carried from one song to the next, so a song opened slowed
  down for another). The person asked for the speed per song: a hard song is practiced slowly
  sitting after sitting, and the next song is not. It is kept in the song's last setup beside its
  parts, not in its views: a view is the parts by name, and a speed stepped while practicing
  would mark it changed. The transpose and the loop still start afresh. `--speed` plays the song
  named at that speed, whatever it was left at.

## A song's parts can be saved as views, kept by the player

*Amended 2026-12-12 by [every song opening as it was left](#every-song-opens-as-it-was-left-and-views-keep-setups-by-name): a song opens with its last setup rather than its curated parts; views keep setups by name.*

*From 2026-12-12 a view keeps the lanes by letter, with their names, settings and switches, and the lane each part is on (views schema v3); a v1 or v2 view's cells become [lanes lettered in their order](display.md#the-lanes-are-lettered-a-to-f-and-a-lane-keeps-its-letter), its roles [lanes that sound as they did](#a-part-goes-on-a-lane-or-on-none-and-the-lane-says-who-plays-it), and nothing of its old shape is kept (as the lanes work built it).*

**A view is a named setting of a song's parts that one click puts back: the grouping (curated or by
channel), each part's play, mute and solo switches, any custom part colors, how many lanes there are, the shape they
stand in and the lane each part falls on, and the drum tracks muted or soloed. The player saves as many as they like for a song, and they are the player's, kept
in their views folder by the song's hash, never in the package** (2026-12-02). Setting up the same parts
by hand every time a song is opened, such as "right hand, bass muted, drums on their own lane", is
the chore a view removes. A view stored in the package could be changed only by whoever builds it,
and the player is the one who knows how they practice a song.

- **A view belongs to the song, the hash of its file** (as
  [the Builder's edits](curation.md#a-songs-parts-are-edited-on-its-page-in-the-builder) do), so it
  follows the song into every package holding the same file, works for a loose file, and is found
  whatever the file's folder or name. Another file of the same song has other parts and its own
  views.
- **A song's views are found by its hash when it opens**; the player never picks a file. A song
  still opens as it always has, with its curated parts, until the player picks one of its views:
  nothing is applied on its own, so [a song's switches are still not
  remembered](interface.md#the-players-switches-are-remembered-a-songs-are-not), only saved when
  asked.
- **Parts are matched by what they are, not by their place in the list**: a part by channel by its
  channel, a curated part by its name and its channels. If the song's parts have changed since the
  view was saved, the parts it no longer finds are left as they are and the view says it applied
  only in part, rather than failing.
- **A view keeps the shape the lanes stand in, not only how many there are** (2026-12-04).
  The lanes a row are the player's setting rather than the song's, so a view used to put its
  lanes back into whatever shape the song before it had left behind: a view of three lanes put
  back while two stood on a row drew them two and one, a shape the picker itself could not pick,
  and the player had made neither. A view written before this stands its lanes on one row, and a
  shape too wide or too tall for the picker is fitted as [adding a lane
  is](display.md#the-lanes-and-the-lanes-a-row-are-set-together-by-picking-a-shape-on-a-grid-picker).
  It keeps how tall each row is drawn too (`row_heights`, in percent; 2026-12-06), left out while
  the rows share the height evenly, and whether the lanes are equal boxes (`equal_boxes`, left
  out while off), so a view of a melody over its bass can give the melody the
  room; a view written before this, or one whose heights do not fit its rows, shares it evenly.
  Since the fixed 4 × 4 reference grid (2026-12-07, views schema v2), each part's `lane`,
  `lyrics_lane`, and per-lane arrays store 4 × 4 cell indices (`0..15`) directly, so the shape is
  implied by which cells are occupied (`lanes`, `row_lanes`, and `grid` are no longer written).
  Legacy v1 views are migrated on load by mapping each sequential 3 × 3 cell `(row, col)` to
  `row * 4 + col`.
- **The views are a list over the song, opened with V or the Views button that starts the control
  strip** (2026-12-02; the button is under the Parts panel's rows since [the layout](interface.md#one-layout-for-the-mouse-and-for-touch)), as the MIDI port list is: a view is put back with a click or its number
  (1–9) in the list. Shift, Ctrl and Alt with a number are already the parts' mute, solo and lane,
  so a view's number works inside the list, and the button comes first in the strip so a narrow
  window keeps it. The list is the views, then saving a new view; then importing and exporting,
  set apart by a rule (2026-12-02; the person found one run of lines confusing). The views folder
  was a third group until it moved to the [Settings list](interface.md#the-settings-list-holds-what-is-changed-less-often)
  (2026-12-02; the Settings panel since the layout): it is chosen once, not while practicing.
- **A view saved is named "View N" and renamed by typing** (F2 in the list), rather than asking
  for a name before saving: saving stays one step, and most views never need another name.
- **The view put back is named under the parts, with an asterisk once the parts have changed
  since, there and in the list; nothing warns when another view is picked or the changes are not
  saved** (2026-12-02). The player sees which setup they are in and whether they have strayed from
  it, without being stopped: trying a part muted for a moment is ordinary practice, not something to
  confirm. A changed view has a line in the list that saves the changes into it. The asterisk
  compares with what putting the view back gives now, so a view whose parts were found by name or
  channel is not marked changed only for that.
- **Deleting a view asks for a second press** (Delete, or a right-click on it, twice within a
  moment), as Reset does: a view is the player's own work and there is no undo.
- **Speed, transpose and the loop are not part of a view**: they are set for a passage and a sitting,
  [as before](interface.md#the-players-switches-are-remembered-a-songs-are-not). The speed comes
  back with the song's [last setup](#every-song-opens-as-it-was-left-and-views-keep-setups-by-name)
  instead (2026-12-14).

**The views live in a views folder of the person's, which a cloud drive can keep in step between
their computers; a folder can also be saved to and loaded from by hand** (2026-12-02; for part of
the same day the views lived in the app's own config folder and moved only by Export and Import
through the views folder, which had the person export and import every time for what a synced
folder does by itself). One file per song, named by its hash, so two computers rarely write the
same file, and only when the same song's views change on both.

- **The views folder is `PianoMachine/Views` in the person's documents until they choose
  another**, which the Settings panel shows and changes, kept in `settings.json`. Documents is a folder a
  cloud drive often syncs already (OneDrive does on Windows), so the default can be all the setup
  there is. Nothing of ours syncs: no account, no service, nothing leaving the computer that the
  person's own drive does not send.
- **A song's views are read when it opens and again when the list opens**, so a view saved on
  another computer shows up once the drive has brought it; nothing is watched in the background
  and nothing asks a question while a song opens.
- **Choosing another views folder asks whether to bring the old one's views along**, when it has
  any for songs the new one lacks or has otherwise: bring them, keeping the new folder's views and
  adding the old ones; bring them, replacing the new folder's where they differ; or leave them.
  Choosing a folder another computer already uses should not lose either side's views.
- **A tablet or a phone offers no choice of views folder** (2026-12-02). Its app keeps its files in
  a folder of its own, which is not really configurable, so the Settings line only showed a path
  that could not usefully change.
- **Import views from and export all views to ask for a folder each time** (2026-12-02), for a one-off
  copy, such as a USB stick, or a device whose storage cannot be synced, without changing the
  views folder. On iOS a provider's files are only reached through the Files app and downloaded
  when opened, so a phone port is likely to rely on these, as
  [KaraokeMachine's remotes move favorites](https://github.com/rrgmc/karaokemachine) as a file.
- **Loading a folder: a song with no views here takes the loaded ones; a song whose views here are
  the same is skipped. Where they differ the player is asked to append or overwrite**: append
  keeps the views here and adds the loaded ones (a name already used gets " 2"), overwrite replaces
  the views here of that song with the loaded ones. The player decides every difference, so there
  is no automatic merge, no clock to trust and no record of deletions to keep. **The question is
  asked once**, with how many songs differ: a folder from another device usually differs for many
  songs at once, and the answer is the same for all.
- **A folder is picked with the system's folder dialog** (2026-12-02), the one dialog the app
  shows: drawing a folder browser in the window would be much more work for a step taken rarely,
  and on a phone the system's picker is the only way to reach a cloud drive's folders.
- **A song's views also go to another device as a QR code, from the Views list** (2026-12-09).
  Receiving them asks nothing: a view of the same name is replaced, the others added, and none
  taken away; see [by QR code](interface.md#a-favorites-folder-or-a-songs-views-go-to-another-device-by-qr-code).
- `PM_VIEWS` names another views folder for the run, over the one chosen; set and empty, the run
  reads and writes none (see
  [trial runs](repository.md#trial-runs-keep-off-the-persons-own-ports-and-data)).

## Clicking a part's number picks it out on the screen

**A click on a part's number in the Parts panel picks the part out twice, on every lane it falls
on, the every lane included** (2026-12-03), and puts the cursor on the part as a click on its row
does. With several lanes and parts of similar colors, it answers "where is this part on the
screen?" at a glance.

- **Every other part fades back; the part itself is not drawn differently at all** (2026-12-03).
  The first try washed the part's own notes in white, and the player did not notice it: one more
  lit thing among many on a busy screen is easy to miss. Taking the rest away is what the eye
  catches, because the whole screen changes at once and what stays still is the answer. Marking
  the part as well, with a white ring around its notes, was tried the same day and dropped as too
  much: with the screen already dark around it, a mark on it only added movement to read past.
- **It holds still: no pulse** (2026-12-03; it pulsed twice at first). Two fades in and out drew
  attention to the fading rather than to the part, and the part's notes could not be read while
  the screen moved under them. One change, held, gives the eye the answer instead of a flicker.
- **Two seconds, fading in over about a tenth of a second and back over four tenths**
  (2026-12-03): long enough to find the part, short enough to be gone before it is in the way.
  Neither end snaps. Going down is quicker than coming back up because it answers the click, and
  a slow start would read as the screen dimming by itself rather than as the click doing
  something; the song coming back is nothing the player is waiting on, so it takes its time.
- **The others fade most of the way into the stage, not all of it**: the song stays readable while
  the part is found, and the part is still read against where the rest of the music is.

## Right-clicking a part's number changes its color, saved in views

**A right-click (or long press on a touch screen) on a part's number in the Parts panel opens a
color picker under it, letting the player override the part's automatic kind color** (2026-12-05).
A song with several parts of the same instrument family, or two lines the player wants sharply
separated on a lane, benefits from picking distinct colors by hand rather than living only with
the family's shades.

- **Full HSV color picker with quick presets and Default**: a 2D saturation–value gradient field
  and rainbow hue bar let the player click or drag to pick any color live on the stage, with a row
  of nine vivid quick-pick swatches, a live `#RRGGBB` preview, and a **Default** button to return
  to the automatic kind shade. Picking the part's own automatic shade clears the override rather
  than storing a redundant one, and clicking anywhere off the picker closes it.
- **Saved in views, cleared by Reset**: custom part colors belong to the song's setup like lanes
  and mutes, so a view captures them (as `#rrggbb` in each part's entry, omitted when default),
  restores them when applied, and marks the view changed (`*`) when a color differs. Reset returns
  every part to its automatic color.

## A part goes on a lane or on none, and the lane says who plays it

**A part's only setting while playing is its lane: one of the lanes, A to F, or none. Whether its
notes are the player's to carry is the lane's, with *I play*; Solo and Mute stay on each part, on
the Parts screen only, as tools for finding a sound rather than for practice** (2026-12-12;
built in phase 1 of the lanes work). The engine's two switches,
[play and mute](#playing-a-part-and-muting-it-are-separate-switches), are unchanged; what changes
is what the panels show of them.

- **Why**: each part row carried three things at once, its role (four buttons), its lane and,
  through the 4 × 4 cell, where that lane stood on the screen, so one click did two or three jobs.
  The roles also overlapped the Lanes panel's own Mute and Solo, and *Play* was a part falling and
  muted under another name. The person found the two panels confusing to use together, though
  every feature they wanted was there.
- **The roles map onto the new pair**: today's *Play* is a part on a lane with I play on; *View*, on
  a lane with I play off; *Hear*, on no lane; *Off*, on no lane and muted on the Parts screen.
- **I play is the lane's, not each part's**: the lane is what the player practices ("Right hand"),
  so silencing the lane is saying *I play this*. A guide that should keep sounding beside the
  player's part goes on a lane of its own. A switch on each part inside a lane was weighed and
  turned down: one more button a row, for a case another lane already covers.
- **A part on no lane is heard**, so a song is whole until the player takes a part, as in Pocket.
- **Solo and Mute on a part** stay for finding which part makes a sound, or hearing one alone;
  they are not where practice is set up, so they live on the Parts screen and not on the lanes.
- **The keys follow** (settled 2026-12-12 while building phase 1): a part's number takes it off its
  lane, and puts it back on the lane it was last on, or on a new lane when that one has gone;
  Shift and Ctrl with the number are its own Mute and Solo; Alt with it moves it to the next lane
  of notes, then a new one, and round; Alt+Shift with it puts it alone on a new lane. **`0` takes
  every part off its lane**, as the song opens, leaving the lanes of chords and lyrics; Shift+`0`
  unmutes every part, Ctrl+`0` unsolos every part (a soloed lane stays soloed), and Alt+`0` does
  nothing. This replaces `0` playing only the part under the cursor ([the keys for
  parts](interface.md#the-keys-for-parts)) and Alt+`0` putting every part on the first lane:
  with parts on no lane heard, nothing on a lane is the song whole, the same start a song opens
  on, and a part is one number key away from its lane again. **Lanes get
  no keys of their own**: Alt+Shift with a letter would share Alt+Shift with the part keys and
  Alt+N, which names a lane, and a lane's switches are one click on its card.
- **An old view's roles become lanes so the song sounds as it did** (settled 2026-12-12): a cell
  whose played parts were all *Play* becomes a lane the player plays; a *Play* part sharing a lane
  with parts heard keeps its own Mute instead; *Off* is no lane and muted. See [the lanes
  lettered](display.md#the-lanes-are-lettered-a-to-f-and-a-lane-keeps-its-letter) for how its
  cells become letters.

## An unnamed lane is called by its one part, or by its parts' families

**A lane with one part, not named by the player, is called by that part's name** (2026-12-14), as
the Parts panel shows it: **Electric Bass (pick)**, **Acoustic Piano**, or the name a curator gave
it. The family says less than the part does when there is only one part to say it of; a lane of a
part with no name still takes its family.

**A lane of two parts or more is called by the instrument families of its parts, one or two of
them** (2026-12-13): **Keys**, **Bass**, **Strings** and so on, the kinds the parts' pictures and
the all-parts grid's boxes already use; two are joined by a plus, in the order of the parts, as
**Keys+Bass**. With three families or more, or no part, it has no name, as before. A name the
player gives always wins; clearing it brings the families back.

- **Two at most**: a melody with its bass, or a piano with its strings, is a common pair and reads
  well as one name; a third family makes the name too long for the top of a lane and says little
  more than the parts' pictures beside it.

- **Why**: most lanes hold one instrument, and a bare letter said nothing of what falls on it until
  the player stopped to type a name. With one part, its own name tells a picked bass from a
  fretless one, and matches the line the player put on the lane.
- **It is worked out, not stored**: the lane's own name stays the player's alone, so a view saves
  only what was typed, and the part's name or the families follow as parts come and go.
- **It shows wherever the name does**: at the top of the lane, in its box while arranging, on its
  card in the Lanes panel, and in the lists of lanes.
