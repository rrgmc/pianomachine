# The layout redesign

One layout for the mouse and for touch
([the decision](../decisions/interface.md#one-layout-for-the-mouse-and-for-touch)). It replaces the
two-row control strip, the parts list's boxes and the plain song list. It also does the iPad
plan's touch work ([section 3](ipad.md#3-touch-for-the-whole-screen)), which no longer needs
doing on the old screen.

[`layout-mockup.html`](layout-mockup.html) is the clickable mockup the design was agreed on. Open
it in a browser: it switches between a 1280×800 desktop and a 1180×820 iPad, and between songs of
9, 16 and 24 parts. Its falling notes are invented. Where it and this plan disagree, the plan
wins.

Everything here goes in the shared crates (`pm-display` and `pianomachine`), so Android adds only
a shell. Every key keeps working throughout.

## 1. A layout scale and a few widgets

The paddings and sizes in `pm-display` are pixels today. Give them a scale (points to pixels, from
the window's display scale) and a touch minimum of 44 points on a tablet. Then add the few widgets
the design uses, drawn by the app as today: a button (icon, label, or both), an on/off switch, a
choice of several (the roles, the colors), a stepper, a chip, and a panel with a header that opens
at the side. One set of colors for all of them, from the mockup.

The keys sheet, the Views list and the port lists keep working over the new widgets.

## 2. The song screen's frame

- The title row: **‹ Songs**, the song's title and artist (not the file name), the MIDI port's
  state, and the four panel buttons. On a tablet the panel buttons are icons only.
- The bottom bar: back to the start, play and pause, the time, the seek bar with the loop on it,
  the loop button and the speed (a tap opens Practice).
- The two-row control strip goes, and with it the key hints on the screen and "H: keys". The keys
  sheet stays, opened with H or ?.
- Notices in the person's words with action buttons; no option or variable names.

## 3. The Practice, View and Settings panels

- **Practice**: speed and transpose steppers, metronome, count-in, and the loop.
- **View**: lyrics, chords over the lyrics, note names and repeated names, auto-fit, the colors,
  the rolls (how many, and their names), drum lanes, the part lights, beat lines, roll chords and
  the last chord (under Experimental), and song views.
- **Settings**: the sound bank (with the Colombo download), MIDI in and out, thru, thin and MIDI
  in's channels, the language and the instrument names, the views folder. The Settings list over
  the song goes; the settings it held move here.
- What is remembered in `settings.json` does not change.

## 4. The Parts panel

- A row per part: its number, kind picture and name, the four roles, Solo, and the roll chip when
  its notes fall.
- The three densities, the roomiest that fits, the panel widening in the denser two; past dense
  it scrolls.
- Docked beside the notes on a desktop and closable; on a tablet it slides over the notes, opens
  pinned, and the **Pinned** button unpins it.
- Below the rows: *Show every part* (the Play all mode) and *Reset*. By channel goes here too, as a
  switch above the rows on a packaged song.
- The cursor, the number keys and their modifiers keep working, and a click on a falling note
  still selects its part.
- What goes: the boxes' three-button meanings, the timeline column, and the views of the list that
  Tab steps through. Tab and Ctrl+Tab open and close the panel instead.

## 5. The song list

- A grid of rows: the title, the artist, the length and the number of parts.
- A search field, typed into at once on a desktop and after a tap on a tablet.
- Filters: All, Recent, Favorites, and one per package.
- The empty list on a tablet says to copy packages into PianoMachine's folder in the Files app.
- A fling keeps the list scrolling after the finger lifts, here and in every list (the iPad plan's
  last scrolling item).

## 6. The words and the documents

- Every new word in every locale's catalog, in step with English.
- `docs/architecture/display.md` and the README updated as each piece lands; the README's
  screenshots retaken.
- The interface decisions that this replaces (the control strip, the parts boxes' clicks, Tab's
  views of the parts list, the Settings list) marked replaced, with what replaced them.

## To decide on the way

- **One part is always played** today. With roles, what does picking *Heard* or *Off* on the only
  part that falls do: refuse it with a notice, as now, or allow it and draw the part in focus?
- **Recent and Favorites** need to be kept somewhere: recent from the songs opened, favorites from
  a star on a row (and in the title row). Where they are stored, and whether they follow song
  views' folder between devices.
- **The drum strip**: a click on a lane mutes it today. Does it stay, or move into a drums row of
  the Parts panel?
- **Song views** in View or in Parts: they save the parts' setup, so Parts may be the better home.
- **The lyrics band**: kept as a row over the notes, or drawn over the top of the rolls to give the
  notes the height.
