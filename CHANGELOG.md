# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.5.0] - 2026-12-01

### Added

- A right-click on a part's Mute box mutes it and hides it: while not played, its notes are not
  drawn at all, not even dimmed, and the box is crossed. A plain click still only mutes.
- A right-click on a part's 2nd box moves every other part to the second piano roll, leaving that
  part alone on the first, and a second one puts them all back on one roll.
- **R**, or the **Reset** button at the top of the parts list, puts every part back as the song
  opened: none played, muted or soloed, one roll, and every drum lane sounding.
- **Z**, or the **Auto-fit** button, fits the keyboard to the section of the song being played (at
  least fifteen seconds) instead of the whole song, so the keys are wider where the notes stay
  close together (`--auto-fit on` at the start).
- **Shift+K**, or the **Repeats** button, names only the first note of a run of the same note in a
  part (`--repeated-names off` at the start).
- Each C on the keyboard shows its octave number (C4 is middle C) in small digits above its letter.
- Falling drum hits show how hard they are played: a strong hit is lighter with a white line along
  its top, a soft one darker with the line along its bottom.
- With MIDI out, switching off a keyboard that keeps sending Active Sensing is now noticed within a
  second, even while its port stays listed: the song falls back to the built-in synthesizer, and
  goes back to the keyboard once it is switched on again.
- `--midi-thin` thins the song sent to a MIDI output over a slow link such as Bluetooth MIDI:
  repeated controller values and runs of pitch bends are left out, so busy songs no longer drag.
  Off by default.
- With MIDI out, **O** and **I** pass over the system's own software synthesizers and loopback
  ports (the port lists still have them), and **W** turns thinning for a slow link on and off
  while playing.
- `--midi-in-channels LIST` chooses which input channels light keys and play thru, and a Yamaha
  arranger is read on channels 1 to 4 (its hands) by itself, so its style parts and Multi Pads no
  longer light keys.

### Changed

- The keyboard spans only the keys of the parts you play, so the keys are wider; in watch mode it
  spans every part not hidden.
- With two piano rolls, a roll holding none of the parts you play no longer goes empty: it shows
  its own parts' notes dimmed, as when no part is played.
- The drum pads' names read sideways when the drum lanes are narrow, instead of shrinking out of
  legibility.
- The Package Builder's song list and lyric search show the suitability, lyrics suitability and
  your score right after the title.

### Removed

- The octave and hand color schemes: notes are colored by pitch class or by part, chosen with
  **F1** and **F2** (or the Pitch and Part buttons, or `--colors pitch|part`).

### Fixed

- Parts take sixteen colors instead of ten, so songs with up to sixteen parts no longer show two
  parts in the same color.
- Strong drum hits keep their lane's color instead of fading toward gray, and hits too short for
  the level line no longer draw it over their color.
- With MIDI out, a Yamaha or Roland keyboard plays a song's drums as drums: the output is put in
  General MIDI mode when it opens, and a seek no longer sends the drum channel a bank select, which
  such keyboards took for a piano.
- With MIDI out, a note played again on a key still sounding ends the earlier note first, so a
  keyboard that keeps a voice for every unended note no longer runs out of them and falls silent.
- With MIDI out, a seek or the loop's jump puts back only the channels the song uses, so the first
  notes after it are no longer held up by a few milliseconds over a Bluetooth MIDI adapter.
- With MIDI thru on and the same keyboard as both the input and the output, the keys you play no
  longer sound twice: thru holds back, and the status line says "Thru (same device)".

## [0.4.0] - 2026-12-01

### Added

- The Package Builder warns about backing tracks: songs whose words no single part plays, the tune
  left to the singer (`no_melody`). The Lyrics filter finds them with *no part plays them*. The
  warning changes neither score, and a rescan adds it to songs already scanned.
- Click a drum pad to mute that drum in every part, and right-click it to solo it.
- **D** (or `--drums`) keeps the drum lanes shown while playing a part without drums, the song's
  drums falling dimmed in them.
- The Package Builder finds the channel that plays the sung line, as KaraokeMachine does, and the
  song page shows it (*Sung line*) and marks the part that plays it, or says why none was claimed.
  It changes neither score. A rescan adds it to songs already scanned.
- The Package Builder imports the song names, languages, notes and the favorites you tick from
  KaraokeMachine's Package Builder, from its `.kmbuild` (Settings). Imported favorites are named
  `KM: …`, follow KaraokeMachine's, renames included, and cannot be changed here.
- A right-click on a part's Play box plays and mutes it at once, and a second one undoes both.
- A right-click on a part's Solo box solos and plays it at once, and a second one undoes both.
- A part's **2nd** switch (Alt with its number, or `--second`) moves its notes to a second piano
  roll right of the first, so a busy part does not bury the others. Each roll shows only the keys
  its own parts play.
- The drum lanes narrow when the keys need the room.
- Every note's name is shown whole, stacked (C over #) where it is too wide for its note or key;
  **K**, the Names button or `--note-names off` hides the names on the falling notes.

### Changed

- Releases now carry every program (the app, the PM Package Builder, the PM Spec Editor and
  `pm-pack`) in KaraokeMachine's kinds of carriers: a Windows setup program that installs for the
  current user with no administrator, a Windows portable zip, a notarized macOS `.pkg` with an
  `.app` per program, and for Linux on x86_64 and arm64 a `.deb`, a tarball with `install.sh` for the
  menus, and a portable archive. Each program has its icon in the Start menu, the Linux menus and
  Applications. A release is published as a draft first.
- Double-clicking a `.pmpkg` song package opens it with PianoMachine, and a folder's `.pmbuild`
  opens in the Package Builder, on Windows, macOS and Linux; the Windows setup program asks, ticked
  by default. MIDI and KAR files are not associated. `pianomachine --register` and
  `pm-package-builder --register` (and `--unregister`) set this up for a portable copy.
- A `.pmpkg` given to PianoMachine on its command line, dropped on its window or double-clicked is
  added to the packages folder and its songs listed, instead of failing as a song.
- On macOS a `.pmbuild` double-clicked while the Package Builder is open opens its folder.
- `task dist:windows`, `task dist:linux` and `task dist:macos` build the release carriers locally.
- A falling note lights up once it reaches the keys and sounds: its color stays as it is, inside a thick edge in a lighter shade of that color.
- The PM Package Builder always opens at `http://127.0.0.1:7371/` instead of a different port each run, so its address can be bookmarked; `--port` still picks another, and `--port 0` any free one.
- The color schemes each have a button in the control strip (Pitch, Octave, Part, Hand, the one in
  use lit) and a key, **F1** to **F4**, instead of one Colors button and **C** cycling them.
- The drum lanes keep each drum's own color in the colors by part, instead of the part's color.
- On a wide window the keyboard no longer stretches its keys and notes across the whole width: white keys have a maximum width, and the keyboard is centered with space on either side.
- Lyrics are shown in a line of their own above the falling notes instead of over them: the line
  being sung on one side and the next on the other, alternating left and right, and a line too
  long for half the screen alone. The line is kept only for a song with lyrics, while they are
  shown. **Shift+L** and `--lyrics top|middle` are gone; `--lyrics on|off` remains.
- The Package Builder draws the lyrics suitability a shade darker than the song suitability beside it.
- While note names are shown, the drum lanes narrow sooner, so the keys are wide enough for them.

### Fixed

- A song that ends, or is paused, with the sustain pedal down no longer leaves its notes sounding; playing on after a pause puts the pedal back down.
- The Package Builder's ▶ stays lit for the song last sent to the PianoMachine app, as KaraokeMachine's does, and pressing it sends that song again.
- A few stray notes far below or above the rest of a song no longer stretch the keyboard and leave octaves of it empty.
- A muted part, or one left out of a solo, no longer lights its notes, keys or drum pads as they reach the keys.
- Sound comes back on the computer's own speakers when Bluetooth headphones disconnect, instead of stopping with "Failed to get audio client: cannot change thread mode".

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

[0.5.0]: https://github.com/rrgmc/pianomachine/releases/tag/v0.5.0
[0.4.0]: https://github.com/rrgmc/pianomachine/releases/tag/v0.4.0
[0.3.0]: https://github.com/rrgmc/pianomachine/releases/tag/v0.3.0
[0.2.1]: https://github.com/rrgmc/pianomachine/releases/tag/v0.2.1
[0.2.0]: https://github.com/rrgmc/pianomachine/releases/tag/v0.2.0
