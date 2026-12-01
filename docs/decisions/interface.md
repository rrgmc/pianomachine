# The interface

> Product decisions, each with the reasoning that produced it: what the product must do, and why
> it is that way. Part of [`docs/decisions/`](README.md); how the thing is built is in
> [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md).

## Songs are picked in the app's own window

**The song list and the parts list are in the app window, used with the keyboard and the mouse**
(2026-11-30). KaraokeMachine's screen is a television watched from a sofa, driven by a phone; a
practice screen sits in front of the player, who has a keyboard and a mouse at hand. A phone remote
may come later, from KaraokeMachine's remote crate.

The main window also takes more interaction than KaraokeMachine's: play and pause, seeking, and the
parts' switches.

## The song list is one list, searched as you type

**The app opens on one list of every song, sorted by title; typing filters it by title or artist,
ignoring case and accents** (2026-11-30). The arrows, Page Up/Down and the mouse wheel move;
Enter or a click opens a song; Esc from a song goes back to the list, and Esc in the list clears the
search, then quits. It is the fastest way to a song by keyboard. A file dropped on the window still
plays on its own.

## The keys for parts

**A number key, or a click on a part's name or Play box, toggles play; Shift with the number, or a
click on its Mute box, toggles mute; `0` plays none and Shift+`0` unmutes all** (milestone 2,
2026-11-30).

**Every part, past 9 too, is reached with a cursor in the parts list: Page Up and Page Down move it
a part at a time, Enter toggles play and Shift+Enter mute** (2026-11-30). The number keys stay the
quick way to the first nine. A cursor reaches any number of parts with keys every keyboard has, on
every layout, and Enter and Shift+Enter mirror a number and Shift with it; function keys would have
stopped at 21 parts and are taken by the system on many laptops. The cursor appears, on the first
part, at the first Page Up or Down, and shows the list if Tab had hidden it. Up and Down were taken
by the transpose.

**A parts list longer than the room under the title scrolls**, so it never runs past the keyboard
(2026-11-30): it follows the cursor, the mouse wheel scrolls it, and its heading says which parts are
in view ("Part (3-12 of 20)").

## Text is drawn in a system font

**Text is drawn with SDL3_ttf in the system's usual sans-serif (Segoe UI or Arial on Windows,
Helvetica on macOS, DejaVu Sans on Linux); `PM_FONT` picks another** (milestone 3, 2026-11-30).
Titles with accents and other scripts must show as written, and lyrics will need it. A system font,
as KaraokeMachine uses, rather than one bundled, leaves no font file to vendor. With none found, text
falls back to SDL's built-in debug font, with a notice.

**The help lines and the parts list are in the same font, smaller (0.7 of the size)** (2026-11-30).
They are read less than the title and the lyrics, and must leave room for the notes. When the help
does not fit across the window, it shrinks rather than wraps, so the falling area does not move as
the window is resized; the parts list is at most 45% of the window wide, cutting long names.

## The keys for the practice aids

**`-` and `=` slow the song down and speed it up, in 5% steps from 25% to 150%** (milestone 5,
2026-11-30). They sit together at the top right of the main block, need no Shift on any common
layout, and read as minus and plus; the keypad's `-` and `+` do the same. What is set leads the
status line, so the player always sees the song is not at its own tempo. `--speed PERCENT` sets it
from the command line.

**`A` sets a loop's start at the current position and `B` its end, which closes the loop and goes
back to A; `Backspace` clears it** (2026-11-30). A and B are the names everyone uses for the two
points, so they are the keys. A new A drops B, so a loop is always re-closed by its own B; B before
A, or without one, is refused with a notice. **Home goes to A while A is set**, so a loop is
restarted, and counted in, with one key. A and B are drawn across the falling notes as they come.

**Up and Down transpose by a semitone, up to an octave either way** (2026-11-30). Up raises the
pitch; the arrows were free on the song's screen, Left and Right being the seek. The transpose is
the player's, on top of the one a package's curator set, so a loose file starts at 0 and so does
every song opened; `--transpose N` sets it at the start.

**`M` turns the metronome on and off; `Shift+M` the count-in** (2026-11-30). The two are both clicks,
so they share a key; the metronome, turned on and off more, takes it without Shift. Each change
is confirmed briefly on the screen, and the status line says when the metronome is on or the
count-in off, and counts the count-in down. `--metronome` and `--no-count-in` set them at the
start.

**`L` hides and shows the lyrics; `Shift+L` moves them between the top and the middle**
(2026-11-30). `--lyrics top|middle|off` sets them at the start.

**`C` cycles the colour schemes**, naming the new one briefly on the screen (2026-11-30): pitch
class, pitch class and octave, part, hand. `--colours pitch|octave|part|hand` sets it at the start.
The scheme carries from song to song.
