# PianoMachine — first version

## Overview

PianoMachine (PM) is a Rust + SDL3 app that plays MIDI/KAR songs as a falling-notes practice
screen, in the spirit of Synthesia, for any instrument, not only piano. The player turns off the
part(s) they will play and the rest becomes the accompaniment. Songs come in curated packages, made
with a PM Package Builder, following KaraokeMachine's (KM) model; parts that can be turned on/off are
required package metadata.

## Goals

- Play a MIDI/KAR song with the built-in synth (`rustysynth`, Colombo soundfont recommended) and a
  falling-notes display.
- Let the player turn each **part** (an instrument as curated in the package) on/off live.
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
selectors, each `(track?, channel, time range?, note range?)`. Muting a part mutes every note-on
that matches any of its selectors; notes not covered by any part always play.

Note ranges let one channel be split into parts (e.g. left and right hand); time ranges follow an
instrument that moves between channels.

### Display

- Piano roll for every part: falling notes over a keyboard. The renderer takes a per-part view
  trait, so instrument views (fretboard, drum lanes) can plug in later.
- **Muted parts are drawn; audible parts are hidden.** The parts you turned off are the ones you
  play, so only their notes fall; the accompaniment is heard but not drawn. With no part muted,
  every part is drawn, dimmed (watch mode).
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

TBD.

## Rollout

TBD.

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
- Muted parts are drawn, audible parts hidden (the muted parts are the ones played; asked
  2026-11-30).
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
- With no part muted, every part is drawn dimmed (otherwise the screen is empty; asked 2026-11-30).
- Loose MIDI/KAR files play with one automatic part per channel (handy for trying songs; asked
  2026-11-30).
- Package MIDI files ship unchanged; fixes are play-time metadata (traceable to the source; asked
  2026-11-30).
