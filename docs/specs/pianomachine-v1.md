# PianoMachine — first version

## Overview

PianoMachine (PM) is a Rust + SDL3 app that plays MIDI/KAR songs as a falling-notes practice
screen, in the spirit of Synthesia, for any instrument, not only piano. The player picks the
part(s) they will play, which are drawn, and mutes whichever parts they want silent; the rest is the
accompaniment. Songs come in curated packages, made
with a PM Package Builder, following KaraokeMachine's (KM) model; parts that can be turned on/off are
required package metadata.

## Goals

- Play a MIDI/KAR song with the built-in synth (`rustysynth`, Colombo soundfont recommended) and a
  falling-notes display.
- Let the player pick, live, which **parts** (instruments as curated in the package) they play
  and which are muted.
- Transport in the main window: play/pause, rewind/seek, and more interaction than KM's TV screen.
- Practice aids: tempo slow-down, A–B loop, transpose, count-in/metronome.
- A built-in song browser in the app window (mouse and keyboard).
- Show embedded lyrics like KM, at the top or middle of the screen.
- Curated `.pmpkg` packages with a suitability score that also rates how well the parts are
  separated.
- A PM Package Builder to curate songs: listen, inspect channels, define and test parts.
- Desktop (Windows, macOS, Linux); MIDI in/out behind a Cargo feature flag.

## Non-goals

- A shared KM/PM crate repository (copy code for now).
- Importing favourites/user scores from the KM Package Builder (later version).
- MIDI-input practice (wait mode) in v1; scoring of the player's performance at all.
- Instrument-specific views (fretboard, drum lanes) in v1.
- Phone remote in v1; Android, iOS, TV and headset ports in v1.

## Design

Workspace layout copied from KM: `crates/` (song, playback, machine, platform) plus apps
`pianomachine` and `pm-package-builder`. Code from KM (`km-song`, `km-audio`, `km-kmpkg`,
`km-catalog`, `km-display`) and from TickTapDrum (MIDI in/out via `midir`) is copied and renamed
`pm-*`. KM's remote crate is left out until the phone remote is added.

### Parts

A **part** is a named, curated slice of the song that the player toggles as one unit. Because one
instrument may use several channels, or move between channels during the song, a part is a list of
selectors, each `(track?, channel, time range?, note range?)`. Each part has two switches:

- **play**: the player plays it, so its notes are drawn;
- **mute**: it is silent; muting a part mutes every note-on that matches any of its selectors.

They are independent: a part being played can stay audible as a guide or be muted so the player
carries it alone, and a part not being played can be muted to thin the accompaniment. Notes not
covered by any part always sound and are drawn only in watch mode.

Note ranges let one channel be split into parts (e.g. left and right hand); time ranges follow an
instrument that moves between channels.

### Display

- Piano roll for every part: falling notes over a keyboard. The renderer takes a per-part view
  trait, so instrument views (fretboard, drum lanes) can plug in later.
- **Only the parts being played are drawn**; the accompaniment is not. With no part picked to
  play, every part is drawn, dimmed (watch mode). Muting does not change what is drawn.
- Colour schemes, selectable: pitch class (default; C, C#, … B each a fixed colour), pitch class with
  brightness by octave, per part, per hand / note range.
- Lyrics drawn like KM, at the top or middle.
- With MIDI input on, keys pressed on the player's instrument light up on the on-screen keyboard (no
  grading).

### Playback

The sequencer (copied from `km-audio`) applies tempo scaling, transpose, A–B loop and a count-in /
metronome click derived from the tempo map. Output goes to `rustysynth`, or, with the MIDI feature,
to an external MIDI out port.

### Package Builder

Proposes one part per channel/program, merging channels that carry the same instrument; the curator
renames, merges and splits parts (adding time/note ranges) and tests them with solo/mute while
listening. Parts are required before a song can be packaged.

A loose `.mid`/`.kar` opened outside a package still plays, with automatic parts: one per channel,
named by its GM program.

## API

None in v1 (no remote). A control surface like KM's `km-api` comes with the phone remote.

## Data

`.pmpkg`: same container approach as `.kmpkg`, own extension and schema. Per song: title, artist,
language, suitability with breakdown, and the list of parts, each with a name, an instrument (GM
program or family) and its selectors. The MIDI file ships unchanged; corrections (program, volume,
transposition) are metadata applied at play time, as KM's `km-fixes`.

### Suitability

KM's file-quality rubric plus a part-separation component made of:

- one instrument per channel (penalise program changes to another family mid-song);
- selectors needed (fewer, simpler selectors per part score higher);
- playable range (the part fits its instrument's real range and polyphony);
- a curator's manual 0–10 separation rating.

## Errors

Every failure is shown in the window with its reason, quoted from the library that raised it, and
logged. Nothing fails silently or falls back to a sound the player did not choose without saying so.

| Failure | Handling |
|---|---|
| No SoundFont configured, or the bank does not load | Play with a small free GM bank bundled with the app; a notice gives the reason and says Colombo is recommended and how to set it. |
| Audio device fails to open or disappears | Pause the song, show the error, retry opening on the next play. |
| MIDI file does not parse (`midly` error) | The song is listed but marked unplayable with the reason; the rest of the catalog works. |
| MIDI file parses but has no notes | Same as above: unplayable, "no notes". |
| Package is corrupt or truncated | Refuse the package as a whole, name the file and the reason; other packages load. |
| Package schema version newer than the app | Refuse it with "needs a newer PianoMachine (schema N)". |
| Package schema version older and still supported | Read it; older versions no longer supported are refused like newer ones. |
| A part's selector matches no notes | The Builder refuses to package it; in a package already built, the part is shown but disabled. |
| A note matches selectors of two parts | The Builder refuses to package overlapping parts, naming the notes; a package that has them anyway is refused. Automatic parts for loose files never overlap. |
| Selector names a channel/track the file lacks | Builder refuses; at play time, the selector is ignored and logged. |
| MIDI out port missing or disconnected (feature on) | Fall back to the built-in synth with a visible notice; switch back when the port returns. |
| MIDI in port disconnected | Stop lighting keys, show a notice; reconnect when it returns. |
| Loose file has more than 16 channels' worth of parts (multi-port) | Automatic parts are per channel, as the synthesizer hears them, so ports sharing a channel share a part; a package's selectors can still split them by track. |

## Rollout

- **Versioning**: the tag `vX.Y.Z` is the version, as in the personal rules; `0.x` until v1's scope
  is complete.
- **Feature flags**: `midi` Cargo feature (default off) pulls in `midir`; builds without it have no
  MIDI menu.
- **Package schema** starts at 1 and is recorded in every package; the app reads every schema it
  supports and refuses newer ones.
- **Milestones**, in order:
  1. Player core: load a loose MIDI file, synth playback, falling notes, transport.
  2. Parts: selectors, mute/show, automatic parts for loose files.
  3. Packages: `.pmpkg` read, catalog, song browser.
  4. Package Builder: suggest, edit, test parts; suitability score.
  5. Practice aids, lyrics, colour schemes.
  6. `midi` feature: out and input display.
- **Distribution**: Windows, macOS and Linux builds from CI, as KM's carriers (copied when needed).

## Open questions

-

## Decisions

- v1 is playback + parts: falling notes, part on/off, transport, lyrics; no MIDI-input practice
  (curation and packages first; scoring probably never; asked 2026-11-30).
- Piano roll for every part in v1; the renderer takes a per-part view so instrument views (fretboard,
  drum lanes) can plug in later (asked 2026-11-30).
- Own `.pmpkg` format, container code copied from `.kmpkg` (no coupling to KM; asked 2026-11-30).
- Desktop only in v1: Windows, macOS, Linux (prove the core first; asked 2026-11-30).
- Songs are picked and parts toggled in a built-in browser in the app window; the phone remote comes
  later from KM's remote crate (asked 2026-11-30).
- Practice aids in v1: tempo slow-down, A–B loop, transpose, count-in/metronome (asked 2026-11-30).
- The parts being played are drawn, the others hidden (asked 2026-11-30). Playing a part and
  muting it are separate switches (a played part can stay audible as a guide; changed in
  milestone 2, 2026-11-30).
- Parts are lists of `(track?, channel, time range?, note range?)` selectors (covers multi-channel,
  moving and split-hand instruments; asked 2026-11-30).
- Builder suggests parts per channel/program, curator edits and tests them (faster curation; asked
  2026-11-30).
- MIDI feature in v1: external MIDI out, and input shown on the keyboard without grading (asked
  2026-11-30).
- Colour schemes: pitch class (default), pitch class + octave shade, per part, per hand (asked
  2026-11-30).
- Separation score: one instrument per channel, selectors needed, playable range, curator rating
  (asked 2026-11-30).
- With no part played, every part is drawn dimmed (otherwise the screen is empty; asked
  2026-11-30).
- Loose MIDI/KAR files play with one automatic part per channel (handy for trying songs; asked
  2026-11-30).
- Package MIDI files ship unchanged; fixes are play-time metadata (traceable to the source; asked
  2026-11-30).
- A small free GM SoundFont is bundled as a fallback when none is set or the bank fails to load
  (plays out of the box; Colombo still recommended; asked 2026-11-30).
- Parts may not overlap: the Builder refuses parts that share a note (the player never has to
  decide; asked 2026-11-30).
- Milestones: player core, parts, packages, Builder, practice aids/lyrics/colours, MIDI (something
  playable first, packaging once parts are proven; asked 2026-11-30).
- Automatic parts are per channel, not per (track, channel): many files put each drum on its own
  track, which gave six "Drums" parts (found in milestone 2, 2026-11-30).
- A number key or a click on a part's name or Play box toggles play; Shift with the number or a
  click on its Mute box toggles mute; `0` plays none and Shift+`0` unmutes all (milestone 2,
  2026-11-30).
