# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.3.0] - 2026-12-01

### Added

- With no SoundFont set, PianoMachine downloads the recommended Colombo GM GS2 bank (262 MB) into
  its data folder while the bundled bank plays, and changes to it once it is ready; later starts
  load it at once. `--no-download` turns this off.
- The **PM Package Builder** (`task builder DIR=…`), laid out as KaraokeMachine's: it curates a folder of MIDI and KAR files through its own `pm-package-builder.pmbuild`, scans and scores every song, and has KaraokeMachine's Songs page (filters, A–Z, ratings, favorites, bulk tabs), Scan, Favorites, Packages (sourced from favorites and built with each song's suggested parts), Folders, Duplicates, Lyrics and Settings pages, with test play.
- The Package Builder speaks English and Brazilian Portuguese: the browser's language, or the one chosen on its Settings page.
- The Package Builder shows each song's **lyrics suitability**, 0–10: how well its words serve singing along, rated as KaraokeMachine rates them (are there words, enough of them, timed per syllable, landing on the notes). It is a column, a sort and a filter on the song lists, with its parts and warnings on the song page, and it never counts toward the suitability.
- Packages store each song's lyrics suitability beside its suitability, and `pm-pack score` prints it.
- The drum pads under the drum lanes show a picture of their drum.
- Each part can be soloed: Ctrl with its number, Ctrl+Enter on the list's cursor, or its Solo box;
  Ctrl+0 unsolos all, and `--solo N,N` solos parts at the start.
- A light beside each part's name lights while the part has a note sounding; N turns the lights
  off and on, `--no-lights` starts with them off.
- With the colors by part, each part's name is drawn in its color.
- `task dist:bin` stages every program into one folder, `dist/bin/<platform>`, and their console
  forms into `dist/bin-console/<platform>`; `ZIP=1` adds a versioned archive of each.
- On Windows the app, the Package Builder and the Spec Editor open no console beside their window;
  `pianomachine-console`, `pm-package-builder-console` and `pm-spec-editor-console` print to the
  terminal instead.
- The app and `pm-pack` have their own (temporary) icons, and the app's window shows its icon.
- The Package Builder can play a song on a running PianoMachine: on Settings, "Where songs play"
  sends a song from its row's ▶ to the app, which opens it with its suggested parts, fixes and
  transpose and plays it. The header says where the ▶ plays.
- PianoMachine listens on `127.0.0.1:7370` for songs sent from the Builder, from this computer only;
  `--api-port N` moves it and `--no-api` turns it off.

### Changed

- The first, spec-based Package Builder is now the **PM Spec Editor** (`pm-spec-editor`, `task spec-editor`), kept for its per-song part editing while a new Package Builder takes its name.
- The app and its help now use US spelling throughout: the **Colors** button and notice, `--colors` (`--colours` is still accepted), "Recenter pitch bend" in the Package Builder.

### Fixed

- Lyrics of a loose Polish, Czech, Slovak, Romanian, Croatian, Turkish, Lithuanian or Latvian
  MIDI or KAR file, outside a package, are read in their own 8-bit encoding instead of showing
  `ł` as `³` or `ş` as `þ`. Hungarian and Estonian files still need a package that names their
  language.
- Thai lyrics and titles are drawn on macOS and Linux too, in Thonburi or Ayuthaya on macOS and
  Noto Sans Thai or TLWG Loma on Linux where installed, instead of as boxes.
- Connecting or removing headphones no longer stops the song with "cannot change thread mode":
  the sound moves to the new default device and plays on. An underrun no longer stops the song.

## [0.2.1] - 2026-12-01

### Fixed

- The Linux build, whose failure kept 0.2.0 from being published; 0.2.1 is the first release
  with files to download, and has everything listed under 0.2.0.

## [0.2.0] - 2026-12-01

### Added

- Song packages (`.pmpkg`): curated songs with their parts, read from the data folder's
  `packages` folder, `--packages DIR` and `PM_PACKAGES`.
- A song list opens at start: type to search titles and artists, Enter or a click to play.
- `pm-pack` builds packages from MIDI files and a JSON list of their parts.
- Text is drawn in a system font, so accented titles show as written; `PM_FONT` picks another.
- Keys and falling notes show their note name (C, D, E...); sharps are named where the key or
  note is wide enough.
- Practice speed: `-` and `=` slow a song down and speed it up in 5% steps (25%–150%), with the
  notes falling at the same pace; `--speed PERCENT` sets it at the start.
- A–B loop: `A` and `B` mark a section, which plays over and over; `Backspace` clears it.
- Transpose: `Up` and `Down` shift the song by a semitone, up to an octave either way, sound and
  screen together; `--transpose N` sets it at the start.
- Count-in and metronome: a bar of clicks before playing from the start or from A (`Shift+M`
  turns it off), and a click on every beat with `M`, following the song's tempo and time signature.
- Lyrics: a KAR or MIDI file's words are shown over the falling notes, two lines at a time with
  the sung part highlighted; `L` hides them, `Shift+L` moves them to the middle.
- Colour schemes: `C` cycles notes coloured by pitch class, by pitch class and octave, by part,
  or by hand; `--colours` picks one at the start.
- Songs in a package play with their fixes applied: a channel muted, its bank select ignored, its
  program forced or a bend left off centre recentred, as in KaraokeMachine.
- A package song plays transposed by its default transposition.
- `pm-pack spec` suggests parts: one per instrument, merging the channels that play it and splitting
  a channel whose instrument changes mid-song by time.
- Songs get a suitability score from 0 to 10: how full the arrangement is, whether each channel
  keeps one instrument, how simply the parts are picked out, whether each part fits its instrument,
  and the curator's rating.
- `pm-pack score SPEC.json` prints each song's suitability with its breakdown and warnings, and
  `pm-pack build` stores it in the package, keeping the curator's rating.
- The PM Package Builder (`pm-builder`, `task builder`): make a spec from a folder of MIDI and KAR
  files, edit each song's details, fixes and parts (rename, change program, split by key, time or
  track, merge, add, delete, edit selectors, re-suggest), see its channels, problems and suitability
  score update as you edit, test-play it with solo and mute per part, save the spec and build the
  package. It opens in a window of its own on Windows and macOS, and in the browser on Linux or with
  `--browser`.
- The PM Package Builder moves songs up and down the list (buttons, or Alt+Up and Alt+Down on a
  song's row) and renumbers them 1 to N in the order listed.
- In its window, the PM Package Builder picks the spec, the songs folder or files and the package
  file in the system's open and save dialogs (Browse…); in a browser the paths are still typed.
- The PM Package Builder has an icon, on its window and on its Windows executable.
- Drum parts are drawn: their notes fall in a strip of lanes left of the keyboard (hi-hat, snare,
  kick, toms, cymbals, other), onto labelled pads that light as they are hit, when a drum part is
  played or, dimmed, in watch mode.
- Parts past 9 can be played and muted from the keyboard: Page Up and Page Down move a cursor in the
  parts list, Enter plays the part under it and Shift+Enter mutes it. A parts list too long for the
  window scrolls, with the cursor or the mouse wheel.
- Unplayable songs are marked in the song list before they are opened: every song is checked in
  the background after the app starts, and one that does not load is dimmed and marked
  "Unplayable", with the reason when it is selected.
- Lyrics are cleaned up as KaraokeMachine cleans them: a sequencer's credits, web and email
  addresses and telephone numbers, publishers' notices, key and chord notation and harmonica tabs
  no longer appear among the words, `_` space marks show as the spaces they stand for, and a file
  that spaces every syllable (or none) shows its syllables a narrow space apart.
- Lyrics written in Cyrillic, Greek, Hebrew, Arabic, Thai, Japanese, Chinese or Korean 8-bit
  encodings are recognised instead of showing as garbled Latin letters, and a package can name a
  song's lyrics encoding (`lyrics_encoding`, a field in the Package Builder's song editor) for
  files that are still read wrongly.
- Lyrics and titles in Japanese, Korean, Chinese and Thai are drawn in a system font for that
  script (MS Gothic, Malgun Gothic, Microsoft YaHei, Leelawadee UI on Windows; Hiragino or Apple SD
  Gothic Neo on macOS; Noto Sans CJK on Linux) instead of as boxes.
- A package song's `language` (such as `pl`, `cs`, `tr` or `lt`) now hints how its lyrics are
  decoded, so Polish, Czech, Turkish, Baltic and other Central European words in older 8-bit files
  show their own letters without a `lyrics_encoding`.
- Lyrics written all in capitals are shown in sentence case, as KaraokeMachine shows them.
- MIDI out and in, in builds with the `midi` feature (`cargo build --features midi`, or
  `task run-midi`): **O** plays the song through a MIDI output (an external synthesizer or module)
  instead of the built-in synthesizer, with the same timing, mutes, speed, loop and transpose;
  **I** picks a MIDI input whose keys, as you press them, are marked on the on-screen keyboard;
  **T** plays what you play on the input with the song (thru). `--midi-out NAME`, `--midi-in NAME`
  (a name or part of one) and `--midi-thru` set them at the start. A lost output falls back to the
  built-in synthesizer and a lost input stops marking keys, each with a notice, until the port
  returns. `task midi-ports` lists the ports.
- `--loop A,B` sets an A–B loop at the start, in seconds (`--loop 30,45.5`); a screenshot shows it too.
- Click volume: `[` and `]` make the metronome's and count-in's click quieter and louder, 10% to 200%;
  `--click-volume PERCENT` sets it at the start.
- A control strip under the help puts the practice aids on buttons for the mouse (speed,
  transpose, loop A/B, metronome, count-in, lyrics, colours), beside a seek bar to click or
  drag to a place in the song; Tab hides it with the parts list.
- With MIDI, Shift+O and Shift+I, or a click on "Out:" or "In:" in the status line, open a
  list of the MIDI outputs or inputs to pick from with the arrows and Enter, or a click.
- PianoMachine and the Package Builder play out of the box: with no SoundFont set, or one that does
  not load, they use the bundled GeneralUser GS 2.0.3 bank and say why, recommending Colombo and how
  to set it (`--soundfont` or `PM_SOUNDFONT`).

### Changed

- Esc in a song goes back to the song list; Esc in the list quits.
- The help lines and the parts list are drawn in the system font, smaller than the title; the
  parts list has Play and Mute boxes, and the help shrinks to fit a narrow window.

### Fixed

- A lost or missing audio device no longer needs a restart: the song waits where it stopped, and the next
  Space opens the device again and carries on with the same song, parts, practice aids and MIDI output.
- Seeking sends a MIDI output only the last program, controllers and bend of each channel, a few dozen
  messages instead of thousands in a song full of bends, so it is quick on a DIN port too.
- With thru on, notes held on a MIDI input that is unplugged (or switched for another) now stop,
  instead of sounding until the next seek or pause.

[0.3.0]: https://github.com/rrgmc/pianomachine/releases/tag/v0.3.0
[0.2.1]: https://github.com/rrgmc/pianomachine/releases/tag/v0.2.1
[0.2.0]: https://github.com/rrgmc/pianomachine/releases/tag/v0.2.0
