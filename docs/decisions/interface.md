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
2026-11-30). Only parts 1–9 have keys; the others are reached with the mouse.

## Text is drawn in a system font

**Text is drawn with SDL3_ttf in the system's usual sans-serif (Segoe UI or Arial on Windows,
Helvetica on macOS, DejaVu Sans on Linux); `PM_FONT` picks another** (milestone 3, 2026-11-30).
Titles with accents and other scripts must show as written, and lyrics will need it. A system font,
as KaraokeMachine uses, rather than one bundled, leaves no font file to vendor. With none found, text
falls back to SDL's built-in debug font, with a notice.
