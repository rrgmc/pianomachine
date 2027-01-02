# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.35.0] - 2027-01-02

### Added

- A lane can have a capo, on a fret from 1 to 7: a guitar or ukulele lane, a lane of chord names, the
  chord sheet and a karaoke lane then show the shapes you hold, while the sound and the other lanes
  stay as they are. Set it in the lane's settings, or start with `--lane-capo C:3`.
- A note or chord lights up as it is struck, and goes back to its own color within a second, on every
  lane. Darken struck notes and wait mode turn this off.

### Changed

- A loop's start and end land on the beat when you press **A** and **B**, **Loop** in the bottom bar, or
  the loop's buttons in Practice, so the passage repeats evenly. **Alt+A** and **Alt+B** mark the exact
  moment instead.
- A staff lane of guitars alone, or of basses alone, writes the notes an octave above where they sound,
  as their printed music does, with a small 8 under the clef. Pick a clef instead of Auto to have them
  where they sound.

## [1.34.0] - 2027-01-01

### Added

- The lyrics' lane can be drawn as a chord sheet (**Drawn as** **Sheet**): the song's words on one
  page with the chords over them, rolling up as the song plays, the line being sung highlighted.
  Chords come from the song's chart or are detected, and the sheet says how far to trust them. Its
  letters come in three sizes (the View panel, or `--sheet-size`).
- The song list shows a **Chords** score for each song, 0 to 10: how good its chord sheet would be.
- The Package Builder says how far a song's detected chords can be trusted, and filters songs by it.

## [1.33.0] - 2027-01-01

### Added

- **Add sample songs** on iPhone, iPad and Android: while the app has no songs, one tap adds 18 short,
  well-known tunes to try it with. **Remove** in Settings, under About, takes them away again.

### Changed

- The iPhone and iPad app is ready for the App Store: a copy from there is updated by the store, and its
  Settings link to the privacy policy.
- On iPhone and iPad, the icon fills its whole square, and the downloaded sound bank no longer takes
  space in the device's backup.

### Fixed

- **The iPhone and iPad app no longer contains code for the camera.** It never used the camera, and
  the App Store refuses an app that has such code without a reason.

## [1.32.0] - 2026-12-31

### Added

- Settings has an About section, and a phone's menu an About item. Its Licenses page shows the license
  of the app and of the sounds, libraries and fonts in it.

### Changed

- PianoMachine asks before it downloads the recommended sound bank (about 240 MB). After **Not now**, the
  Settings panel still offers the download.

### Fixed

- The Android app runs on devices with 16 KB memory pages without a compatibility mode.
- Android backs the app up again when the recommended sound bank is installed: the bank was too large for
  Android's backup. After a restore, the app asks whether to download it.

### Security

- Android's backup no longer holds the codes of your home network. After a restore, the app makes a new
  code and asks for those of the devices that you control.

## [1.31.0] - 2026-12-25

### Added

- A staff lane of notes writes triplets: a beat played in thirds, swung eighths too, stands under a small 3 instead of being written as the nearest plain note values.

### Changed

- A staff lane of notes is written closer to printed music: eighths are beamed by the half bar, a note held under or over short ones no longer breaks their beam, and rests are split on the beats.

### Fixed

- On a lane of drums with **I play** on, the falling hits keep their full color; they were almost black, too dark to read the part you play.
- A chord's name on a lane no longer covers the notes to play: it stops just above them at the play line, so wait mode no longer leaves a name over the note it waits for.
- A staff lane of notes no longer cuts a note held over the next one short: a whole note under one on beat four is a whole note, not a dotted half.
- A staff spells black keys outside the key by their place in it: D minor has C♯, not D♭.

## [1.30.0] - 2026-12-18

### Added

- Choose a password of your own for the song library, on its page's Library tab, in place of the six-digit code it prints. If you forget it, choose another on the library's own computer, or run `pm-library --reset-password` there. The Package Builder takes the password where it took the code.

## [1.29.0] - 2026-12-18

### Added

- Choose a password of your own for the page and remotes, on the page's Settings tab. The app's address card never shows it, and its new **New code** line puts a fresh six-digit code back if you forget it.

### Changed

- The page in a browser is now a settings window, like KaraokeMachine's: a sidebar with Song, Songs, View and Settings, settings as rows with their control on the right, switches that change at one press, and messages at the foot of the page. The Song tab holds the Stage's map and the Lanes, Parts, Practice and Views panels; the bottom bar stays while a song is open, on every tab.
- The song library's page is drawn in the same window, its Library and Songs tabs in the sidebar.

### Fixed

- The song library stops cleanly when its service is stopped on Linux: devices stop listing it, transfers in progress finish, and in a container it no longer waits to be killed.

## [1.28.0] - 2026-12-18

### Added

- Wait mode can wait for both hands: turn on **Both hands** under **Wait for me** and the song
  waits on two lanes, one for each hand, each hand's notes its own.

## [1.27.1] - 2026-12-18

### Changed

- Wait for me goes on with one key when the notes awaited are all one note in several octaves (a C under a C): striking any of them is enough.
- Wait for me's **Bass optional** switch is now **Doubled notes**, with a third choice: **All**, **No bass** (what the switch did) or **One**, where one key of each note is enough whatever octaves the chord has it in (`--wait-doubles all|no-bass|one`). A setting that had Bass optional on is kept as No bass.

## [1.27.0] - 2026-12-17

### Added

- The Practice panel also switches the aids to reading the notes: note names, note names on the staff and on a guitar's neck, staff notes in note colors, and note values on the staff, the same settings as the View panel's.

## [1.26.2] - 2026-12-17

### Changed

- On an iPhone, an iPad or an Android device, the offer of a newer version downloads the app's file
  instead of opening the release page. The iPhone and iPad file still has to be signed before you
  install it.

## [1.26.1] - 2026-12-17

### Changed

- The Windows setup no longer starts the song library at sign-in unless you tick **Start the song library when I sign in**.

### Fixed

- The song library's page shows its Songs tab again: pressing Songs left the Library tab's cards on the page.

## [1.26.0] - 2026-12-15

### Added

- The PM Package Builder sends packages to a song library: choose the library once in Settings (found on the home network or typed, with its code), and **Send to …** beside **Build** on a package's page builds it and sends it there.
- On Windows and macOS the song library, PM Library, lives in the icon bar with its page in a window of its own; closing the window leaves it running, and Quit on the icon's menu stops it. The Windows setup and the macOS package install it.
- The song library can start when you sign in: a task in the Windows setup, a question at its first start on macOS, the *Start when I sign in* switch on its page, and `pm-library --autostart on|off`.
- The song library on Linux: `pianomachine-library`, a Debian package of its own for amd64 and arm64 that needs no screen. Its service is installed switched off; `sudo systemctl enable --now pm-library` starts it now and at every boot.
- The Linux tarball and the portable copies for Windows and Linux carry the song library, `pm-library`, beside the other programs.
- A song library can be chosen on the app's own screen too: Settings, General, Song library's Change lists the libraries on the home network, picked with one press, and Stop using it leaves one. A library with a read password is still chosen on the page, where its password is typed.
- A song library: `pm-library`, run on one computer, keeps packages for every PianoMachine in the house. Choose it on a device's page (Song library, on the song list), and its packages show beside the device's own, copied whole and brought up to date every five minutes.
- A song library can have a read password, asked for once when a device chooses it.

## [1.25.2] - 2026-12-15

### Added

- Wait mode's **Chord time** in the Practice panel gives you 1, 2 or 3 seconds between the keys of a chord (`--wait-chord`).
- Wait mode's **Bass optional** lets the song go on without a chord's lowest note when the same note is in it higher up (`--wait-bass optional`).
- While the song waits, a key you hold whose note is not in the chord glows red, and once part of a chord is struck the keys still missing glow lighter.
- The Practice panel has the hit line and Darken struck notes switches too.
- The lane wait mode waits on can be chosen from a lane's menu (**Wait on this lane**) and from the Practice panel (**Wait on**), besides its hourglass.

### Changed

- Wait mode takes a bent note on the key its bend takes it to as well as on its own (a B bent up
  to C passes with B or C), and rings that key faintly while the note is wanted.
- In wait mode the notes already played go dark, so they are not taken for the ones the song waits for.

### Fixed

- In wait mode, a chord with its bass doubled above, played an octave low, marked the bass as struck instead of the note played with the rest of the chord.

## [1.25.1] - 2026-12-15

### Changed

- In wait mode, a chord partly struck is forgotten after a second without another of its keys, so it must be struck again.

### Fixed

- Wait mode no longer lets one key pass a chord's same note in two octaves: each key struck counts for one note, so a C under a C needs two C's.

## [1.25.0] - 2026-12-15

### Changed

- In wait mode, each key the song waits for is marked with a ring (a solid dot once struck) and glows up
  behind its note, so the keys still wanted are easy to find among many falling notes.
- Wait mode takes a note played an octave above or below the song's, for a keyboard whose octaves
  differ; **Octaves**, under **Wait for me** in the Practice panel, sets it to the note's own
  octave, one either side, or any octave (`--wait-octaves exact|near|any`).

## [1.24.1] - 2026-12-15

### Fixed

- 1.24.0 was never published, because its Android build failed; 1.24.1 is that release.

## [1.24.0] - 2026-12-15

### Added

- **Remote** finds the PianoMachines on your home network and lists them by name: pick one and
  type its code the first time, and it connects at once after that, even at a new address. The
  QR code and the address typed still work.

## [1.23.1] - 2026-12-15

### Changed

- Controlling another PianoMachine, each lane's box shows what the lane is set to (I play, Solo, Shows, Drawn as, Simplify…) and a light while its parts sound.
- Controlling another PianoMachine, a right-click on a panel's tab opens or closes it on the other app's screen too, and a part picked or a lane unfolded there follows the remote.
- Controlling another PianoMachine, All parts switches the other app alone: the remote keeps its Stage.
- The song list scrolls smoothly: a finger's drag, a trackpad and the scroll bar move the songs
  by the pixel, as KaraokeMachine's list does, rather than a line at a time.

### Fixed

- Controlling another PianoMachine, the pointer shows the resize arrow over the gap between two lanes' boxes.

## [1.23.0] - 2026-12-15

### Added

- PianoMachine can be the remote of another PianoMachine on the home network: **Remote** on the song list, or the app's QR code on the other app's address card, shows that app's song screen with the app's own controls, without the notes.
- The address card shows a second QR code, which opens PianoMachine on a phone or a tablet as a remote.

### Fixed

- A view saved from a song with no part on a lane, as every song opens, is no longer marked changed the moment it is saved.

## [1.22.0] - 2026-12-15

### Added

- Wait mode: with a MIDI keyboard connected, the song stops at each note of one lane until you play it, then goes on. Turn it on with **Wait for me** in the Practice panel or **Shift+W**; an hourglass marks the lane it waits on, and a click on another lane's moves it there. The keys it waits for pulse on the keyboard, and playing in time never stops the song.

### Changed

- A falling note's letter grows with its lane's keys, up to twice its old size, so it reads from a step back on a large screen, and a sharp's # beside a larger letter is larger too; narrow lanes keep the size they had.

## [1.21.0] - 2026-12-14

### Added

- The song list shows the version at the right end of the line at the bottom, so a phone, a tablet or a television can tell which build it runs.
- Join bent notes, under Show bends in the View panel (or `--bend-join on|off`), draws a bend to the next key as one box over both keys, cut corner to corner in the two keys' colors. Off at first.
- Each lane on the Stage has a ⋯ button at its top right that opens the lane's menu with a click or a tap, so a touch screen no longer needs a long press to reach it.
- Show bends, in the View panel (or `--bends on|off`), draws the notes a song bends a note to: the note stays on the key you strike, and the key the pitch bends to gets a note of its own in its color, from when the bend gets halfway there, with an arrow into it; that key lights softer while it sounds. On at first.

### Changed

- A lane's keys no longer stretch wider than 0.4 of their height, so the notes falling onto them are not fat and a chord's notes stand apart; past that the keys are centered, dark on either side, and a note always keeps room for its letter.
- Each song keeps its own speed: a song opens at the speed it was left at, and a song never slowed down opens at its own tempo, rather than at the speed of the song played before it.
- A lane with one part, until you name it, is called by that part's name, such as Electric Bass (pick), rather than by its instrument family.
- A song opens with no panel open, so the Stage and its parts band have the whole screen; Tab or a click on a band row opens the Lanes panel.

### Fixed

- On an iPad or a phone, a tap no longer lands on another button or goes unanswered when the screen reports a stray touch beside the finger, as an iPad charging on a cable does: tapping the speed's minus could open Parts, and buttons sometimes took several taps.
- On a phone, the menu's button at the bar's left end answers a tap anywhere in the bar below and beside it, not only on the drawn button.
- On an iPad or a phone, a tap near the top or bottom edge of the screen counts again: the lower part of Play and Pause, and the top of the title row's buttons, had stopped answering, so a song sometimes took several taps to pause. A swipe from the edge still goes to the system.
- A tap the system takes away for one of its own gestures no longer presses the button it started on.

## [1.20.0] - 2026-12-14

### Added

- The admin page's Views panel has **Clear all lanes**: pressed twice, it takes every part off its
  lane, as **0** does in the app, for a clean start to a new view.
- A right-click on All parts or Lanes (a long press on a touch screen) hides the open panel and All
  parts to show the whole Stage, and the next one brings them back, as Ctrl+Tab does.
- On the admin page's Lanes panel, pressing a lane's letter finds its notes on the app's screen:
  for two seconds every part on other lanes fades, on the Stage and in the parts band, as a part's
  number does for one part.
- A lane of notes can simplify them (its Simplify setting, `--lane-simplify A:on`): a key struck
  again and again in the same chord falls as one long note, cut across at each strike, and of a
  chord's keys of one letter only the lowest is drawn, so a strummed or octave-doubled
  accompaniment reads as its chords. The sound is unchanged.
- A staff lane names the chords along its top, each where it starts, in the colors of the chords
  over the lyrics: its own parts' chords with Chords on the lanes on, or else the chords over the
  lyrics, so a staff of the melody alone still names what the band plays.

### Changed

- On the admin page's Lanes panel, folding a lane also folds its settings and tools, and the
  double chevron folds every lane, settings included, while any is unfolded.
- On the admin page's Stage map, the gap between two lanes is grabbed from up to a fingertip's
  width either side of it, and a short grip marks each gap, so resizing lanes no longer needs a
  precise press.
- A click on a part's number fades the other parts' lines in the parts band too, as it fades
  their notes on the Stage, for the same two seconds.
- A staff lane's time signature is drawn smaller where room is short, down to half its size, so
  the play line stays where you put it instead of moving right to make room for the numbers.

### Removed

- The admin page's Stage map no longer drags lanes onto each other to dock or swap them: Shapes,
  and the app's Arrange, stand them.

### Fixed

- On the admin page, a panel's own scroll reaches its last line on a tablet or a phone: the panel
  now stops above the bottom bar and the browser's own bars, so the page no longer has to be
  scrolled too to see the last parts.
- On Android, a favorites folder's or a song's views' QR code read with the camera opens in
  PianoMachine; the camera said no app was registered for the link.
- A list's heading too long for the screen, such as the question where a received favorites
  folder goes on a phone, wraps onto more lines instead of being cut off at the right edge.
- The song list reads on a phone: in portrait the table shows each song on two lines, the whole
  title over the artist, the length and the parts, and in landscape the search moves into the
  title row, so three songs show where one did.

## [1.19.0] - 2026-12-14

### Added

- F11 opens the app's page in the system's browser on a computer (Ctrl+F11 on a Mac), whenever
  Playing from outside is on.
- A right-click on a lane on the Stage, or a long press on a touch screen, opens a menu there with
  the lane's I play, Solo and Hide and all of its settings, without opening the Lanes panel.
- The Stage can show a parts band across its top: a thin row per part, drums left out, with its notes over the last second and a half and the next six seconds. Click a row to pick the part, click its lane box to put it on a lane, right-click it (a long press on a touch screen) to solo it alone, or hold it to hear it for a moment. It always shows while the Stage has no lane; the new Parts band button in the title row (F1) turns it off otherwise.

### Changed

- A lane of chords lights its keys in the notes' colors at first, by whichever way the notes are
  colored (pitch, part or octave); turn off Chord keys in note colors in the View panel for the one
  blue. A settings file from an earlier version that has it off reads it as on, once.
- With note names on, the letters on a lane of chords' keys are larger where the chord's keys leave
  room for them.
- The row of drum pads under the keys or the grid shows the six drums (hi-hat, snare, kick, toms,
  cymbals, other) however wide the screen, rather than all thirteen drum sounds.
- On the Lanes panel, an unfolded lane's parts start where the lane's letter ends, so it is clear
  which rows are the lane and which are its parts.
- All parts is now an on/off button in the title row (F2), after Parts band (F1), in place of the All parts | Stage switch, and every song opens on the Stage with All parts off. The admin page has the same two buttons, and the API a new `PUT /stage/band`.

## [1.18.1] - 2026-12-14

### Fixed

- The admin page's drop-down lists stay open while a song plays; they closed as soon as they opened, because the page drew every panel anew about once a second. The lights beside the parts and lanes on the Lanes and Parts panels now light while they sound, which they never did on the page.

## [1.18.0] - 2026-12-14

### Added

- A staff lane writes its silences as rests, split at the bar lines, when it shows note values.

## [1.17.0] - 2026-12-14

### Added

- The admin page's Lanes and Parts panels are laid out as the app's: each lane on one line, its settings behind what it shows, with + to put a part on it, a fold-out list of its parts, and the parts on no lane under the lanes; each part's lane is its letter chip.
- The admin page's Lanes and Parts panels light a dot beside each part and lane while it sounds, as the app's do, so the part you hear is easy to find.
- On the admin page's Parts panel, pressing a part's number finds its notes on the screen, as in the app; right-click it or hold it for its color.
- A staff shows the song's time signature (4/4, 6/8…) after the key signature.
- The note or chord being played is edged in white on every lane, as on the falling notes: ringed on a staff, and edged on a lane of chords drawn as keys, a guitar's or a ukulele's neck, a staff or names.

### Changed

- All parts as a grid gives each part a box of its own, named after it, instead of a box per kind
  of instrument, so parts of one kind are no longer squeezed onto one keyboard. **F** shows one
  kind of instrument alone as a grid of its parts.
- On a staff with note values, eighths and shorter in one beat are joined by beams, as printed
  music writes them, rather than each carrying its own flag.
- A lane of drums shows one track per drum (hi-hat, snare, kick, toms, cymbals, other) by default; **Every sound** in its Drums setting splits it into the thirteen sounds.

### Fixed

- The admin page's song list stays on the favorites folder it shows when you come back from a song.
- A lane of chords drawn as a staff no longer slows the app to a crawl, on phones and TVs most of all.
- On a staff, bar and beat lines no longer run through the bar's first note: they stand in the
  gap just before it.

## [1.16.1] - 2026-12-13

### Added

- Show the admin page QR button on the song list, the song screen title row (including via the Android TV remote), and the compact menu on every platform whenever **Home network** is enabled.

### Fixed

- Paused playback and released audio focus immediately when leaving the app on Android, instead of continuing to play in the background.
- On iOS and Android, swipes from the top or bottom edge now go to the system (app switcher, Control Center, hidden bars) instead of scrolling the song list or panels.

## [1.16.0] - 2026-12-13

### Added

- The admin page's title row shows the MIDI ports as the app's does (the dot and **Out: built-in** or the device), live; a click on it opens the page's Settings at that device's list.
- A staff lane of notes writes each note as its note value (whole, half, quarter, eighth,
  sixteenth, thirty-second, dotted where it is) instead of a line as long as it lasts. **Note
  values on the staff** in the View panel, or `--staff-durations off`, brings the lines back.
- A song's Parts tab in the Package Builder shows the fixes it suggests, such as recentering a stuck pitch bend, with a link to the parts page that adds them; it used to say only "None."
- A page in any browser on the home network sets PianoMachine up: the song list with its search, filters, favorites folders and stars, a tap to open a song on the app, Practice, View and Settings as the app's panels, the song's views, and the bottom bar. It asks for the app's code once, speaks the app's language, follows every change made on the app at once, and never shows the notes. Programs can do all of it through the same documented routes.
- **Playing from outside** in Settings is now Off, This device or Home network. On the home network a card shows the address, its QR code and a six-digit code that every other device gives once; a television starts there. `--api-network` listens on the home network for one run.
- Over the API a device can send packages and MIDI or KAR files, take favorites and the open song's views out and put them in, play, pause, restart and seek, read and set the Practice and View panels, and follow every change live.
- On a television the remote plays the song: OK plays or pauses, Left and Right go back or forward, and Up shows a highlight that reaches the bottom bar, Practice and the song's saved views. Up from the song list's first line reaches its search and filters, and **From a phone** shows the page's address, QR code and code. A television is drawn as a tablet, larger: 1,280 × 720 points whatever its size.
- The Android app installs on Google TV (a Google TV Streamer or a Chromecast with Google TV): it carries the 32-bit library televisions load and is listed on the home screen. The remote's Back never ends it.

### Changed

- On the admin page, **Remove lane** and **Reset** ask twice as the app's screen does: the first press reads **Sure?**, and a second within a few seconds acts.
- On the admin page, a part's **Solo** and **Mute** and a lane's **I play**, **Solo** and show/hide carry the app's own pictures (headphones, a circle struck through, a triangle, an eye); the lane's are pictures alone, as in the app.
- On the admin page, the song's panel opens against the right edge, the Stage map grows with the room left of it, **All parts | Stage** moved to the title row in the app's yellow (the open tab outlined in yellow, as on the app), and the Lanes cards and Parts rows are compact.
- The admin page shows one screen at a time, as the app does: the song list, or the open song's screen with **‹ Songs**, which takes the app back to its list too (the song paused and kept open); **Back to the song ▶** returns to it.
- On the admin page's Parts tab, a part's color is chosen by pressing its colored number, rather than with a separate color box.
- The admin page's Parts tab no longer has Curated parts / Parts by channel: as in the app, **Parts by channel** is in the View tab. `PUT /parts/grouping` and the Stage's `grouping` are gone from the API; set it with `POST /panels/view/controls/by-channel`.
- On the admin page, the Stage is a small map of the app's Stage in its screen's proportions, the same whichever view the app shows: **All parts** and **Stage** only switch the app's screen, and a song with no lanes yet shows a small empty map pointing at **New lane**.
- The admin page and the API no longer offer the views folder's Change, a sound bank's Choose…, or a change to Playing from outside: a file or folder on PianoMachine's machine, and who can reach it, are set only on its own screen. The API refuses them with `local_only`.
- A Bluetooth MIDI keyboard paired from **Pair…** in the Settings panel is chosen as the MIDI output and input at once, with no trip to the port lists.
- **Note timing** in Settings also makes up for a television's or a projector's picture delay: set below zero, it draws the falling notes, the keys they light and the lanes earlier, for a song played on your piano while the screen shows it late. It is set from the admin page as well.
- An empty song list on a computer no longer shows the packages folder's path: it says to click Install or drop a package, MIDI or KAR file on the window.
- Under its icon the app is now called **Piano Machine**, in two words, so a narrow launcher label breaks between them instead of mid-word: the Start menu, the Dock and Launchpad (`Piano Machine.app`), a Linux menu, and the iPhone, iPad and Android home screens. An upgrade removes the old one-word shortcuts and Mac bundle.
- The line marking where the song is, on the parts' timelines and the timeline under the seek bar, is now a faint green instead of a gray that read as the part's name, and is not drawn before the song starts: at the start it stood just before each part's name, like a text cursor.

### Fixed

- On the admin page, naming a view, a lane or a favorites folder works in every browser, including those that show no dialogs: the name is typed in a field in its place (Enter or OK keeps it, Esc or Cancel drops it), and deleting a view or a folder asks twice, as Remove lane does.
- On the admin page, the language and MIDI out and in are picked from a list on the page; they no longer open the app's own list on its screen. The address card, the color guide, Bluetooth pairing and Check now are no longer offered on the page.
- A run given its own data folder (`PM_DATA`, for trying a change) keeps its song views and the songs' last setups in that folder, not in your Documents.
- On a television a song opens on its notes with no panel open, so the remote's highlight no longer seems to sit in the Lanes panel, which it does not reach, and the first BACK no longer goes on closing a panel nobody opened.

## [1.15.0] - 2026-12-13

### Added

- The Package Builder suggests recentering a pitch bend that a part leaves off center, which plays every later note on that channel out of tune; add it on the song's page with a click.
- An unnamed lane is called by its parts' instrument families, such as Keys or Keys+Bass, while there are one or two of them; a name you give it still wins.
- The Lanes panel's part rows show each part's timeline under its name, as the Parts panel does; **G** shows or hides them on both.
- **Edit**, a pencil in the Lanes panel's header, hides each lane's **+**, **New lane** and **Not on a lane** while it is off, leaving the lanes and their parts.
- A right-click on a shape in the list of shapes, or a long press, stands the lanes in it and keeps the list open, to try one after another.
- The Lanes panel lists **Chords** and **Lyrics** under **Not on a lane** while no lane shows them, each on a colored square with a picture, as **New lane**'s list now leads them.
- A part's lane chip list ends in **Set as chord part**, under a line, on the Parts and Lanes panels; picking it while ticked goes back to Auto.
- The mouse pointer turns into a two-way arrow over the room between two lanes, which drags.
- Clicking a lane's letter badge lists the other lanes; picking one swaps the two lanes' letters, and so their places and colors, each keeping its settings and parts.
- Right-clicking (or long-pressing) a part's Mute in the Parts panel mutes or unmutes its whole instrument family, as Solo already did.
- The Parts panel has a Color by button whose list picks how the notes are colored: by pitch, part or octave.
- A lane of notes can be drawn on a staff (**Drawn as** **Staff** in its settings, or
  `--lane-instrument A:staff`): its notes move right to left past a play line, each on the staff
  by its pitch with a tail as long as it lasts, at the speed notes fall on the other lanes. The
  clef and key signature stay at the left; accidentals are written against the file's key, a key
  change marked by a double bar; bar lines cross the staff. A song that writes no key gets one
  estimated from the lane's notes, so it is not all accidentals in C; so does one that writes only
  C major, most often a sequencer's default rather than the song's key.
- On a staff lane the keys held on a MIDI instrument show as hollow heads beside the play line,
  the loop's A and B as vertical lines, and a click on a note picks its part.
- A staff lane's **Clef** can be **Auto**, **Treble**, **Bass** or **Grand** (`--lane-clef
  A:grand`), the grand staff split at middle C; Auto picks one for the whole song from its notes.
- **Staff play line** in the View panel (`--staff-line 25|33|50`) stands a staff lane's play line
  a quarter, a third or half of the way across it.
- A part's picture in a lane's label, and in each box of All parts, is crossed out in red while the part is muted, framed in light blue while it is soloed, and dimmed while another part's solo leaves it out.
- A lane of drums has a **Drums** setting in its settings list: **Every sound** (thirteen tracks, as before) or **By drum** (six: every hi-hat on one track, every tom on one, and so on); `--lane-drums D:drums` sets it at the start.

### Changed

- The song's chords and the lyrics have dedicated lanes: a lane made with Chords or Lyrics holds no
  parts and keeps what it shows. Its card has no **+** and bears the picture of what it shows, called
  **Song chords** or **Lyrics** until you name it; no part's lane chip lists it, and its settings
  have no Shows row.
- A lane of chords drawing its parts' chords goes with its last part, as a lane of notes does, and
  comes back the same way.
- The Windows setup program now ticks "Start PianoMachine now" on its last page.
- A click on a shape in the Arrange list now tries it and keeps the list open; a right-click or long press picks it and finishes arranging.
- In the Lanes panel, each part's name and timeline sit on a dark rounded backdrop, as on the Parts panel.
- New lane now leads with an outlined + in its letter's color, so it no longer looks like a lane that is already there.
- A part's lane chip lists **No lane** first, above the lanes and **New lane**.
- The slim Parts panel's rows end in a **⋯** button opening Solo and Mute in a list, instead of unfolding a line under the part; the chevrons and the header's open-every button are gone.
- **By channel** moves from the Parts panel to the View panel, as **Parts by channel** under **Lanes and grid**.
- The Lanes panel is narrower, about as wide as the Parts panel.
- Turning a lane with parts to **Chords** keeps its parts and shows their chords; a lane of chords with no part shows the song's chords. **Lyrics** is dimmed for a lane with parts.
- A lane's **Add a part** is now a **+** in its header, shown while editing, in place of a line under its parts.
- Every panel now always sits beside the notes: the **Pin** button is gone from the Lanes and Parts panels, so they no longer lie over the notes, and the slim Lanes panel is narrower.
- The part timelines switch moved from the Parts panel header to the View panel (Lanes and grid); G still toggles it.
- A button that is on, such as the open panel's (Lanes, Parts, Practice, View, Settings), the song
  list's table or the favorite star, is now drawn in amber with an amber border, and a
  chosen option or row is lighter, so what is selected is easy to see.
- A sharp's name on a narrow black key or note keeps its letter as large as the white keys' names, with a small **#** beside or over it, instead of shrinking the whole name or stacking it.
- The Package Builder's song page is in tabs, as KaraokeMachine's is: Details, Parts, Files, Filing and Lyrics, instead of one long page.
- The **All parts | Stage** switch in the title row is ringed in yellow, so it reads as one switch between the two views rather than two more buttons.
- A drum part put on a lane that already has a melody, whose notes fall in the drum row instead, has its name struck through in the Lanes and Parts panels, beside its crossed-out lane chip.
- On a lane of drums, the sounds of one drum are shades of its color, lighter to darker left to right: the three hi-hats are all yellows, the three toms all greens.
- With **Drum pads always** on, the row of drum pads across the foot of the screen gives way to a lane of drums, which has pads of its own, instead of showing the drums twice.
- **Remove lane** asks for a second click when the lane has parts on it or shows chords or lyrics: its row reads **Sure? Remove lane** until you click it again.

### Fixed

- An unnamed lane, and the all-parts family shown alone, now say their instrument family in words instead of a catalog key.
- On the Stage, the lane of the part picked is framed in blue again, as a box of the all-parts grid is.
- A new lane takes its letter's place on the Stage, read left to right and top to bottom, so lanes
  A over B with a third added stand A over B and C, one of the shapes **Shapes** offers, rather
  than C between A and B.
- A newer version found while a song is open waits for the song list again, instead of showing over the song where a click on it did nothing and every other click was lost.
- A long MIDI device name at the top right no longer cuts the song's title and artist short in a narrow window: the device names are cut, then left out, first.

## [1.14.0] - 2026-12-13

### Added

- **New lane** on the Lanes panel makes a lane of chords or of lyrics as well as one for a part,
  and a lane's settings can remove it.
- A lane of chords can show the chords detected from the song's parts together.
- The lanes stand on the Stage in boxes: a new lane halves the largest box, a hidden lane's box
  closes up and comes back, and the room between two boxes drags, snapping at a quarter, a third,
  a half, two thirds and three quarters.
- **Arrange** on the Lanes panel's header: drag a lane onto another's edge to dock it there, or
  onto its middle to swap the two; **Shapes** lists the shapes the lanes can stand in, pictured;
  **Done** or Esc ends it.
- `--layout` sets where the lanes stand, as `A|(B/(C|D))` (`|` side by side, `/` one over the
  other, `A:40|B` for a share), and views keep where the lanes stand.
- On a phone, or in a window about as small as one, PianoMachine lays itself out as PianoMachine Pocket did: no title row, the folding menu at the bar's left end, each panel a sheet over the notes, and up to three lanes standing in a shape picked from a list, turned when the window is taller than wide. Drag the window across that size and the layout changes while the song plays on.
- PianoMachine on iPhones and Android phones, from the same `.ipa` and `.apk` as on tablets. On a phone it turns with the phone, portrait or landscape; on a tablet it stays in landscape.
- **F** on All parts, or a tap on its notes on a small screen, shows one family of parts alone (Keys, Guitars, Bass, Drums and so on) while the whole song is still heard; again shows the next family, then every part.
- Every song opens as you left it: its lanes, where they stand, each part's lane and switches, the
  colors, the chord part and the drum tracks are kept for each song as you change them, without
  saving a view. Reset still starts the song as new.
- A song set up in PianoMachine Pocket on the same computer opens with Pocket's lanes the first
  time the full app opens it.
- On a phone or in a small window, the View sheet's Lyrics at puts the lyrics at the top or at the bottom, over the bar or, in landscape, beside it, as PianoMachine Pocket does; the choice is remembered.
- PianoMachine takes in PianoMachine Pocket's settings from the same computer once, the first time it starts after the update: each one it had not kept itself, and where the lyrics go on a small screen.

### Changed

- Arrange's **Shapes**, and **Shape** in the Lanes sheet on a small screen, name each shape beside its picture (**Side by side**, **Stacked**, **Rows: 2 · 1**…), in every language, where the app showed the layout's text.
- Lanes are lettered A to F, each with its own color and a badge, and keep their letter while
  they are there. A part goes on a lane or on none, where it is heard; **I play**, **Solo** and
  **Hide** are switches on the lane.
- The **Lanes** panel comes first in the title row and opens with a song: a card per lane with
  its parts, **Add a part**, **New lane**, and the parts **Not on a lane**. Tab and F3 open it; F4
  opens Parts.
- The **Parts** panel is the song's configuration: each part's Solo, Mute, color, timeline and
  lane, By channel, and the chord part, now chosen there from a list.
- A lane's settings, a part's lane and the chord part open lists instead of stepping on each
  click.
- A part's number key puts it on a lane or takes it off; Shift and Ctrl with it mute and solo it,
  Alt moves it to the next lane, Alt+Shift puts it alone on a new lane.
- The command line names lanes by letter (`--lane B:3,4`, `--lane-name`, `--lane-type`,
  `--lane-instrument`, `--lane-bass`, `--lane-clef`) and gains `--i-play`, `--lane-solo` and
  `--lane-hide`; `--lyrics-lane` is now `--lane-type D:lyrics`.
- Views saved before put their parts back on lettered lanes, but not the shape their lanes stood
  in.
- A lane's keys stretch to fill its box rather than the box following its keys, so the lanes no
  longer slide sideways as auto-fit changes the keys.

### Removed

- The four roles on each part (Play, View, Hear, Off): a part's lane and its lane's **I play**
  say the same.
- The 4 × 4 lane grid and its cell numbers, the **Layout** button with the row heights and
  **Equal boxes**: the lanes stand in one row.
- **Rotate** and Alt+`]` / Alt+`[`.
- The **Lyrics** and **Chords** rows of the parts list: they are lanes of lyrics and of chords.
- The single row of lanes, each as wide as its keys.
- PianoMachine Pocket: PianoMachine is now Pocket too, laying itself out as Pocket did on a phone or in a small window. On a computer, installing this version takes Pocket away, and PianoMachine takes in its settings and each song's lanes the first time it starts. On a phone, PM Pocket is another app with its own settings and songs: install PianoMachine, add your packages to it, and uninstall PM Pocket when you no longer need it.

### Fixed

- The Lanes panel scrolls to keep the part under the cursor in view, as the Parts panel does.
- With lane A gone (its last part taken off) and every other lane hidden, the Stage no longer draws a box for lane A: the one empty lane stands as it does with no lanes.

## [1.13.0] - 2026-12-12

### Added

- A part can be the song's chord part (the View panel, or Shift+C on a part): its chords can be
  written over the lyrics in songs with no chord chart, drawn on every lane, or given a lane of
  their own.
- Chords over the lyrics now sit over the letter sung when each chord starts.
- A lane of chords can show just the chords' names, large and centered, with how long each lasts
  and the next one at the foot; the names can be written in their root note's color.
- A color guide (Shift+H, or the View panel) shows what every note color means.
- Clicking All parts or Stage while it is already showing hides the side panel, and clicking again
  brings it back.
- A website, at https://rrgmc.github.io/pianomachine/, in English and Brazilian Portuguese: what PianoMachine is, its screenshots, what each platform gets, and links to the download and the user guide.

## [1.12.0] - 2026-12-10

### Added

- In **All parts**, each part on a lane has a small square in its lane's color in the corner of its picture.
- Each lane in the **Lanes** panel has an activity light after its number, lit while any part on it is playing.
- PianoMachine and PianoMachine Pocket tell you when a newer version is out, at most once a day,
  and offer its download or its release page over the song list. Settings (Pocket's **Updates**
  panel) switches the look off and has **Check now**. Nothing is downloaded or installed for you.

### Changed

- PianoMachine Pocket uses PianoMachine's names: its two song screens are now **All parts** and the **Stage**, and **Lane settings** is now **Lanes**, as in PianoMachine's title row.
- The QR code's window says to scan it with an iPad's or an iPhone's Camera app.
- The **Stage** side of the view switch is lit in yellow while it shows, as **All parts** is.

### Fixed

- On a tablet or a phone, dragging over a list that opens over the screen, such as the favorites menu, moves its chosen line with the finger instead of against it.
- Japanese songs whose lyrics or titles mix arrows, stars or other symbols with few kana and kanji, or have one stray byte, show their words in Japanese instead of garbled Latin letters.

## [1.11.1] - 2026-12-10

### Changed

- Much of PianoMachine now runs on code it shares with KaraokeMachine and TickTapDrum: its text,
  sound, MIDI, song packages and lyrics. Nothing is meant to look, sound or behave differently, so
  anything that does is a bug worth reporting.

### Fixed

- Portuguese translations now use the plural form for zero counts instead of the singular form.

## [1.11.0] - 2026-12-09

### Added

- **Ctrl+Backspace** or **Alt+Backspace** (**Cmd+Backspace** on a Mac) clears what is being
  typed: the song search, or a favorites folder's, a lane's or a view's name.
- The drums are a box of their own in the all-parts grid again, their hits falling in tracks onto
  pads at its foot, so a drummer can read the groove coming. **Drums in the grid** in the View
  panel (**Shift+D**, `--grid-drums off`) turns them back into the row of pads under the grid.
- On a computer, **Scan a QR code with the camera…** at the end of a song's Views list reads a favorites folder or a song's views shown as a QR code by another device, with the computer's camera.
- A favorites folder received from a QR code asks which folder its songs go into, with the folder of the same name chosen.
- A favorites folder, or a song's views, can be shown as a QR code: point an iPad's or an iPhone's
  camera at it and open the link in PianoMachine to add them there. Receiving only adds or replaces
  views of the same name; nothing on the receiving device is taken away.

### Changed

- In a song, **Esc** only closes the panel open at the right (Parts, Lanes, Practice, View,
  Settings); **Shift+Esc** goes back to the song list. On a tablet or a phone, Esc (and Android's
  BACK) with no panel open still goes back.
- Each favorites folder has a menu of its own: the ⋯ at the end of the chip of the folder shown, or a right-click (a long press on a tablet or a phone) on any folder's chip, opens it. It shows the folder as a QR code, scans a code into it with a computer's camera, exports it or imports a file into it, renames and deletes it, and exports or imports every folder at once.
- A song's star now only puts the song in a folder, takes it out, or makes a new folder for it.
- While the drums have their box in the all-parts grid, no second row of drum pads is drawn across
  the foot of the screen, even with **Drum pads always** on.
- The Lanes panel's **Layout** button is a small map of the lane grid: the lanes in use in their
  colors and the other cells dark, only as far as the lanes in use reach.
- The view of your own lanes is now called the **Stage**, and the title row switches between **All parts | Stage** with both named, the one showing lit.
- **All parts** now looks different from the Stage: a warm background and a yellow edge around the whole screen, so you can always tell which view you are in. PianoMachine Pocket's All screen gets the same warm background.
- **F1** shows All parts, **F2** the Stage, and **F3**–**F7** open and close the Parts, Lanes, Practice, View and Settings panels, in the order of the title row's buttons.
- The note colors moved to **Shift+F1**, **Shift+F2** and **Shift+F4**, and Softer colors to **Shift+F3**.
- A song's star always opens the list of favorites folders, even while the song list shows one
  folder, where it opens on that folder. Before, it took the song in or out of that folder at once,
  which left New folder, the files and the QR code out of reach there.

### Removed

- The **Auto-close All parts** setting and `--every-auto-close`: giving parts a role never closes **All parts** any more; switch to the **Stage** (F2) when you are ready.

## [1.10.1] - 2026-12-08

### Added

- **Auto-close All parts** setting in the View panel (on at first, remembered, `--every-auto-close on|off`) to control whether assigning the first part to view automatically turns **All parts** off.

## [1.10.0] - 2026-12-08

### Changed

- **All parts** is now a two-state toggle between the whole-song view and your selected lanes, rather than showing side-by-side with your lanes. Assigning the first part to play switches straight to your lanes, and toggling **All parts** back on keeps your roles while showing the whole song across the full stage.
- Replaced the configurable 3 × 3 lane grid with a fixed 4 × 4 reference grid (cells 1–16):
  - Every lane picker now shows all 16 cells with occupied cells bright and empty cells dimmed; only occupied lanes appear on the stage and in the Lanes panel, with empty cells and empty rows compacting automatically.
  - Clicking **Play** or **View** on a part not yet placed on a lane opens the 4 × 4 picker; once placed, toggling it off remembers its cell for one-click restore.
  - Moved **Equal boxes** and row-height controls to a **Layout** popup at the top of the **Lanes** panel, and added a standalone **Chords** row in the **Parts** panel for songs with a chord chart.
  - Existing saved views are automatically migrated from the old 3 × 3 layout to matching 4 × 4 cells.

### Fixed

- The song list no longer shows two **Favorites** folders when the app and Pocket first made their favorites in different languages: the two become one folder holding the songs of both.

## [1.9.1] - 2026-12-07

### Fixed

- On a phone or a tablet, a panel dragged with a finger (View, Sound, Parts and the others) follows it smoothly instead of jumping a step at a time behind it.
- On a phone, or anywhere many packages or favorites folders would wrap the filters onto several lines, they no longer push the songs off the screen: the filters keep to two lines, the packages (and then the favorites folders) becoming one chip that opens a list to pick from.

## [1.9.0] - 2026-12-07

### Added

- PianoMachine for Android tablets and PianoMachine Pocket for Android phones are in every release, as signed `.apk` files that install over the previous release.

### Changed

- A file dropped on the window or opened with the app that is neither a `.pmpkg` package nor a MIDI or KAR file is refused by its name, with a line saying so, rather than read.
- A thin rule in the title row now sets **All parts** apart from **Parts**, **Lanes** and the other buttons that open panels.
- **All parts** keeps its name wherever the title row has room for it, also on a touch screen and when the panel buttons show their pictures alone.
- A song now opens with no panel, so All parts fills the whole window; Tab opens the Parts panel.
- In the Parts panel, a part you neither play nor view now has a blank lane chip. Choosing a lane from it puts the part on that lane and turns its View on.

### Fixed

- On an iPad or an iPhone, hiding the on-screen keyboard leaves the search; the keyboard no longer comes back on the next key.
- On an iPad, choosing a MIDI device no longer hides "Out:" from the title row; where the MIDI instruments do not all fit, the output stays, its name cut short.

## [1.8.0] - 2026-12-07

### Added

- PianoMachine Pocket: `Ctrl+R` toggles portrait and landscape on desktop; clicking the stage (or `F`) on All cycles through part families; new Lane settings dialog (`C`) for show/hide, mute, solo, chord mode, guitar/ukulele/staff instruments, slash chord bass, and clef; full View settings panel (`V`) including top or bottom lyrics position (default top); Language panel for app language and instrument-name translation.
- **PianoMachine Pocket**, a second, simpler app for picking a song and playing along at once: the
  song list, All (the whole song in one lane, heard), and one or two lanes of the parts you choose
  in its Parts dialog, with the speed and loop, transpose, metronome and MIDI in a folding menu.
  It is made for a phone's screen and runs on the computer in a window of any size.
- Every desktop release carries it: a component of its own in the Windows setup program and the
  macOS package (`PianoMachine Pocket` in the Start menu and Applications), and
  `pianomachine-pocket` in the `.deb`, the tarball and the portable copies, with its menu entry
  on Linux (`pianomachine-pocket --register` for a portable copy). It reads the same songs and
  banks as PianoMachine and keeps its own settings.
- A lane of chords can now be drawn on a musical **Staff** (with per-lane `Auto` / `Treble` / `Bass` clef selection, falling mini-staff cards, a stationary foot staff, and optional note names on the staff), backed by a new generic `pm-staff` library crate.

### Changed

- PianoMachine and PianoMachine Pocket on the same computer now share Recent and the favorites
  folders: a song starred or opened in one is starred, or first in Recent, in the other, even with
  both open. Each app's own Recent and favorites are brought together the first time it starts.
  On an iPhone or an iPad each app still keeps its own.

### Fixed

- A tap is no longer lost when another pointer moves while the finger is down, such as a mouse
  resting on the window of a Windows touch screen, or a trackpad or pencil hovering on an iPad: the
  tap was taken for a drag and did nothing, so a button (Parts in the title row, a song in the list)
  needed a second tap. This is the same in PianoMachine and in PianoMachine Pocket.
- The keys sheet names Space, Left / Right, Up / Down and "H or ?" in Portuguese too, and in a narrow sheet, such as beside an open panel, a long key name wraps instead of squeezing what it does to a letter a line.
- `--keys PAGE` opens the keys sheet at that page over the song given, at the start and in a
  screenshot; it was read but did nothing. In a narrow window, what a key does wraps onto the next
  row of the keys sheet, and its footer wraps between hints, rather than being cut short.
- In a narrow window the song screen's tabs show as pictures alone, and narrower still **‹ Songs**
  as its arrow alone, so they no longer lie over **‹ Songs** (as at 600 pixels wide in Portuguese).
- In a narrow window the keys along the bottom of the song list wrap onto more lines, between two
  keys and never inside one, rather than being cut short, so every key shows. This is the same in
  PianoMachine and in PianoMachine Pocket on a computer.
- On a touch screen the slim Parts and Lanes panels show their names whole: on an iPad their five
  header buttons left room for only "Pa…" and "La…". The buttons now sit closer together, each
  still a finger's size.
- The first favorites folder is called **Favoritas** in Portuguese, and follows a change of
  language, until you rename it; it was **Favorites** wherever it had been made in English.
  Exported favorites bring its songs into the first folder of a device in another language.
- On a touch screen, the button last tapped no longer stays lit as if a mouse rested on it, so a
  lit Pin or Timelines says again that it is on. It still lights while the finger is down, and a
  mouse plugged into a tablet still lights what it points at. This is the same in PianoMachine
  and in PianoMachine Pocket.
- With every part shown as a grid and nothing played beside it, the grid stands in the middle of
  the screen, its drum pads under it, rather than at the left with all the room left over beside
  it (as on an iPad with the Parts or Lanes panel open).
- PianoMachine Pocket downloads the recommended Colombo bank at the start when no other bank is
  set, as PianoMachine does, and switches to it once it is ready, mid-song too; until now only
  **Download** in its menu started it. `--no-download` turns it off.
- On a phone or in a narrow window, what the empty song list says and how the recommended bank's
  download is going wrap onto more lines rather than being cut short, so the download's progress
  always shows. This is the same in PianoMachine and PianoMachine Pocket.
- In Portuguese, a count of none no longer reads as one: the song list said "1 música em 1 pacote"
  with no songs, and the Package Builder said the same of none of anything.
- PianoMachine Pocket on the iPhone: typing in the search in landscape no longer shrinks the screen
  to a narrow strip.
- On an iPad or an iPhone with a hardware keyboard, Esc on the song list no longer closes the app.

## [1.7.0] - 2026-12-06

### Added

- Timeline under seek bar, in the View panel (or `--seek-timeline on`), draws the combined part
  activity chart for all parts on the lanes directly under the song position slider in the bottom
  bar.
- Practice panel: right-click (or long-press on a touch screen) speed − or + to step by 10% instead of 5%.
- A lane can show chords instead of notes: from the song's chart or found in its parts' notes,
  each chord falls as a small keyboard diagram, with bars as long as it lasts, and lights its
  keys as it reaches them (`--lane-type 2:parts`).
- Chord keys in note colors and Chord bass key, in the View panel, light a lane of chords' keys in
  the notes' colors and show a slash chord's bass; a lane can override the bass for itself
  (`--lane-bass 2:off`).
- Darken sounding notes, in the View panel (or `--dim-sounding on`), draws a note dark once it
  starts sounding, so the notes still to play stand out.
- A lane of chords can be drawn for a guitar or a ukulele: each chord falls as a row of fret
  numbers across the strings, onto a neck that shows the shape sounding
  (`--lane-instrument 2:guitar`).
- Note names on the neck, in the View panel (`--neck-names on`): the dots and open-string rings
  on a guitar or ukulele lane's neck carry their notes' letters. Off at first.
- Power chords (`A5`: a root and its fifth alone, as a rock guitar plays them) are named, so a
  part of them gets chord names and a lane of chords.
- Lanes: rows of lanes can be given their own heights — drag the line between two rows, or step each row's percent in the Grid picker (Even shares the height again); a view saves the heights with the shape. **Equal boxes** in the Grid picker makes every lane a box of the same width that keeps its width while auto-fit changes its keys.

### Changed

- Parts panel: the slim panel's button that opens or closes every part's controls is now in the header, as on the Lanes panel.
- Parts panel: the pin button in the header is now icon-only, matching the Lanes panel.
- **All parts** always colors its notes by part, while the **Colors** you choose now color only your own lanes; turning All parts on or off no longer changes your colors.
- A lane's settings in the Lanes panel (what it shows, Rename) moved from its header to a line
  inside the lane, unfolded; the header keeps Show, Mute and Solo.
- The iPad app downloads the Colombo sound bank at its first start, as the computer programs do,
  instead of asking first.
- Lanes panel: a part picked on the screen (a note, its picture in a lane's label, or a click in a lane) is selected in the Lanes panel, its lane unfolded, instead of switching to the Parts panel.
- On a guitar or ukulele lane, an open string's falling bar is hollow, as its ring on the neck is.
- Keyboard: each C's octave number is written in its octave's color, readable on any lit key.
- The View and Settings panels are grouped into sections (Lyrics, Falling notes, Chords, Keyboard,
  Lanes and grid; Sound, MIDI out, MIDI in, Language, General), each with a line saying what it
  holds. Click a heading to fold a section away; the button beside Close folds or opens them all,
  and the app remembers which are folded.
- Many settings have clearer names and a line explaining them, and a setting that only matters
  with another one on (such as the last chord, with chords on the lanes) shows only then.
  *Playing from outside* is now *Package Builder control*, and *Thin* is *Fewer messages*.

### Removed

- View panel: removed the per-lane Rename rows, now that each lane has its own Rename button in the Lanes panel.

### Fixed

- The last chord in the corner now shows on a lane of chords too, keys or a guitar's or ukulele's neck, naming the chords that lane plays.
- With Show every part on, a lane of chords' Bass button set the lane beside it instead.
- A part's detected chord is no longer named over a rest of more than a bar where the part plays nothing.

## [1.6.0] - 2026-12-05

### Added

- Compact (slim) mode for the **Lanes** panel, toggled by the width button beside its close
  button and persisted across runs, matching the Parts panel's slim mode.
- **Ctrl+Tab** hides any open side panel and **All parts** so only your lanes remain, and
  pressing **Ctrl+Tab** again restores what the previous one closed (falling back to **Tab** when
  nothing was closed).
- Right-clicking (or long-pressing on a touch screen) a part's **Solo** button solos or unsolos
  every part of the same instrument family at once.
- **Two-line lyrics** in the View panel (and `--lyrics-lines 2` on the command line) stacks the
  lyrics above the notes on two lines instead of sharing one line side by side.
- The battery's level at the bottom right of the screen on an iPad, since the app hides the
  system's status bar.
- A long press on a part's View or lane chip in the Parts panel, on a touch screen, puts the
  part alone on a new lane, as a right-click does.
- New **Lanes** top menu panel listing every lane with **Show/Hide** (without deleting it),
  **Mute**, **Solo**, **Rename**, and a foldable panel under each lane showing its parts with
  full part controls. Hidden lanes are saved in views.
- Right-clicking a part's number in the Parts panel (or holding it on a touch screen) opens a
  color picker to choose any color for that part, with a **Default** button to restore its
  automatic kind color; custom part colors are saved in song views and cleared by **Reset**.
- On touch devices, long-pressing the **Parts** button in the top bar clears or restores open side
  panels and **All parts**, matching **Ctrl+Tab**.
- **Install** in the song list (Ctrl+I) adds packages chosen in the system's file dialog. On an
  iPad it opens the system's file browser, which reaches iCloud Drive and any cloud drive whose app
  is installed, such as Google Drive, Dropbox or OneDrive.
- Notes can be **colored by octave**: **F4**, **Octave** under Colors in the View panel, or
  `--colors octave`. Each octave has its own color, and its notes get lighter from a dark C to a
  pale B, so where a note sits on the keyboard shows at a glance.

### Changed

- Adding a new lane now grows horizontally into the last grid row with room before starting a
  new row below.
- Right-clicking a part's **View** icon in the Parts panel now puts that part alone on a new (or
  empty last) lane instead of clearing other parts on the same lane; middle-clicking it is
  removed.
- The **Parts** panel now keeps each part's color visible even when notes are colored by pitch
  class.
- The **All parts** lane and the boxes of the **All parts** grid no longer show the "Too narrow"
  banner.
- **Your own keyboard** across the foot of the screen now lights held MIDI-in keys in their
  pitch-class color.
- **Name the chord you play** now detects chords on both sides of the split key (left hand below
  the split, right hand from the split key up) and shows them to the left and right of **Your own
  keyboard** when it is enabled (or above the left and right ends of the lanes' keys when it is
  off).
- The app uses far less power while a song is paused and on the song list: it draws the screen
  only when something on it may have changed, instead of sixty times a second.
- The side panels take less of the processor to draw, which saves some battery on an iPad.
- The song screen takes less of the processor to draw while a song plays, which saves some
  battery on an iPad.
- On a short screen, such as an iPad in landscape, the piano keys under the falling notes are shorter,
  which leaves more room for the notes.
- The side-by-side places parts fall on are now called **lanes** (they were columns), and the
  Columns panel is the **Lanes** panel; a drum lane's lanes are now **tracks**. The old
  command-line options (`--columns`, `--column`, `--rolls` and the like) are gone.
- The **Views** button moved from the foot of the Parts panel to the header of the Lanes panel.
- In pitch colors, A is now magenta rather than pink, so A# no longer looks like D#.

### Fixed

- Song list: clicking the clear (X) button in the search field now clears the search text.

## [1.5.0] - 2026-12-05

### Added

- **Your own keyboard** (the View panel, off at first, or `--input-keyboard on`) draws every key
  your instrument has as a band across the foot of the screen, over the row of drum pads, and
  marks the keys you hold. The columns' keys fit the parts you play, so a press outside them is
  not marked there; this band is where every press lands, in its true octave. Set it to your
  instrument with **Your keyboard**, which steps through the usual sizes from 25 to 88 keys, or
  with `--input-keys C2:C7` for any range at all. It needs a MIDI instrument chosen under
  **MIDI in**.

### Changed

- The **hit line** is now a dashed green line instead of a solid white one. The stage is full of
  pale things, the line at the top of the keys among them, so a white line above the keys was hard
  to pick out; its own color and its dashes tell it apart at a glance.

## [1.4.0] - 2026-12-05

### Added

- `--screenshot` writes a PNG when the file name ends in `.png`, and a BMP otherwise as before.
- In the slim Parts panel, **holding** a part's role button, or **right-clicking** it, turns that
  part's **Solo** on and off. Solo used to be behind the line the button opens, two taps away each
  way; the headphones beside the part's light still say it is on.

### Changed

- A click on a part's **column chip** now opens a picker under it: the columns there are, laid out
  as the grid stands them, each cell in its column's color with its number on it, so a part goes
  straight to the column you mean instead of one click at a time. The column it is on now is
  ringed; a click anywhere else closes the picker and moves nothing. The **Lyrics** line's chip
  opens the same picker, and **Alt** with a part's number, **Alt+Enter** and a second click on
  **Play** or **Shown** still step one column on.
- The **Grid** picker is now the shape itself: a click on an empty cell lights it and adds a
  column there, and a click on a lit cell puts that column out. From a 2 × 2, the cell beside the
  top row makes five columns rather than taking one away, which is what the old rule did, since a
  click filled the whole rectangle through the cell. Rows of their own widths, such as 3 + 1 + 3,
  can now be picked, and a column added keeps the width you chose instead of evening the rows out.
- Picking a shape on the **Grid** picker no longer says it in a notice. The picker, the chip and
  the screen all draw the shape as you pick it, so the notice only read it back in words. A notice
  still says when parts moved off columns you took away, and the refusal that names how many
  columns are in use is unchanged.
- Stepping a part's column now walks **every column there is**, empty ones included. **Alt** with
  a part's number, **Alt+Enter** and a second click on *I play* or *Shown* go 1, 2, 3 and round to
  1 in a three-column grid, whatever stands on them; they used to stop at the last column in use
  and the first empty one after it, which left the rest of the grid out of reach. **View** again
  moves the lyrics the same way.

### Fixed

- The drums alone on the screen no longer take the whole grid: a column where only drums are
  played is drawn where it stands and every other column is drawn beside it, so the grid keeps its
  shape and moving the drums from one column to the next is seen to move them. They collapsed the
  screen to the columns of drums before, whatever the grid said.
- **All parts as a grid** now lays its boxes out by the box you actually see. A box is never
  wider than its own keys need, and that cap was left out of the choice, so the grid often chose
  an arrangement whose boxes could not fill the room: six kinds on a wide stage stood two across
  with a third of the screen left dark, and the arrangement barely moved when columns were added
  beside it. Alone on the screen the grid now fills the width it is given, and a box is no longer
  laid out too short to show the notes coming over its keys.
- **All parts as a grid** no longer stands every box in one tall column on a tablet or any other
  high-density screen. The shortest a box may be was counted in pixels, so at twice the display
  scale it asked for half the box, and beside your columns the grid stacked all six kinds in a
  narrow strip. It is now counted in lines of text, which follow the scale, as the rest of the
  screen does.
- A column with **no part on it, alone on a row of columns**, now shows the empty column's octave
  instead of the whole song's keys, which gave the one column with nothing on it the widest
  keyboard on the screen.

## [1.3.0] - 2026-12-04

### Changed

- Drums show as one row of **drum pads** across the foot of the screen, a band one line of text
  tall, lighting up as each drum is hit; the strip of falling lanes beside the keys is gone. To
  watch the hits coming, give the drums a column of their own, which falls in thirteen lanes.
- **D** and the View panel's switch now keep the drum pads shown; with the all-parts grid on, the
  row is drawn once across the whole width.
- The all-parts grid draws shorter keys and narrower notes, so most of a box is the notes coming
  down; in a grid of many small boxes the keys shrink further, and a box is only as wide as its
  keys, leaving the rest of the width to your own columns.
- The Parts panel's **Grid** is a chip drawing the shape the columns stand in; click it for the
  three-by-three picker, which stays open while you work.
- Clicking a cell a column stands on takes that column, and every column after it, away, so the
  last row can be left short (three columns as two over one, for instance).
- Every column you make is on the screen, an empty one too, as room waiting for a part.
- A view keeps the shape the columns stand in. A view saved before this version stands its columns
  on one row until it is saved again.
- In the slim Parts panel, a part's row ends in a button drawn as its role, with its column chip
  beside it and headphones marking a soloed part; the button opens the part's roles and Solo again.
- On a tablet or a phone a song opens with the slim panel, and the instrument pictures before the
  parts' names give their room to the names.
- On a touch screen the hints name no keys, and on an iPad the views and folders lists say only
  what a tap does.

### Removed

- **Narrow drum lanes** (`--narrow-lanes`), since there is no longer a strip of lanes beside the
  keys.

### Fixed

- The triangle marking a strong note is white, not the color of the part's name.
- A picture alone in a button too small to pad it is centered.

## [1.2.0] - 2026-12-04

### Added

- **Columns a row** in the Parts panel, under **Columns** (`--columns-per-row N|all`, All at
  first): with more than one column, say how many stand side by side on a row and the rest wrap
  onto rows under it, each row with its own keyboard. The choice is remembered.
- With more than one row of columns, each column is framed around its notes and its keys, so the
  rows read apart.
- **Folder** at the top right of the song list, or **Ctrl+Shift+O**, reads a whole folder of loose
  MIDI and KAR files into the list, the folders under it too. Its songs search, sort, star and open
  like any other, and get a chip of their own beside the packages'.
- The folders list keeps the ten folders read last, to open one again, and **the folder open is
  opened again the next time the app starts**. Close the folder takes its songs out of the list and
  keeps the folder in it.
- The song list shows each song's two scores, 0 to 10: how well it suits **playing** along and how
  well its words serve **singing** along, in the grid and as two columns of the table. A package's
  songs show what their curator scored them; a loose file is scored in the background.
- `--song-folder DIR` reads a folder of loose files for one run, without remembering it.
- A right-click on a part's picture in a column's label solos the part, or unsolos it.
- A song with lyrics lists a Lyrics line first in the Parts panel, to show or hide the lyrics and
  choose their column; alone on a column, they are drawn there in two large lines, as a karaoke
  screen draws them. `--lyrics-column N` starts with them on column N.

### Changed

- **Grid at full speed** is now **Boxes and rows at full speed**: it covers the rows of columns
  too, which are short for the same reason a grid box is.
- The line notes reach, and the hit line, are now drawn over the keys and the drum lanes alone,
  not across the dark between the columns or beside them.
- Every box of the All parts grid is framed, keys and all, as a column of a row of columns is.
- A package's parts are listed by instrument family too, the pianos first and the drums last, as
  they are by channel and for a file opened on its own; within a family they keep the curator's
  order.

## [1.1.0] - 2026-12-04

### Added

- **All parts as a grid** in the View panel, on at first (Shift+A, `--every-grid off`): a box per kind of instrument, each with its own keyboard. Beside your columns, the All parts column is now framed so it stands out.
- **Grid at full speed** in the View panel (on at first, `--grid-speed off`): grid boxes fall at the full screen's speed, each showing a little less ahead.
- Click a part's picture over a column, or a box of the grid, to select it in the Parts panel; click a grid box off its notes to step through its parts. The grid box of the selected part is framed.
- The Parts panel shows each part's instrument picture on its one-line layout too, not only the roomiest.
- **Hit line** in the View panel: play as notes cross a line a little above the keys, then watch them fall on to the keys (`--hit-line on`).
- **Open a file** in the song list (Ctrl+O) picks a MIDI or KAR file with the system's dialog and shows how well it suits playing along and singing along, from 0 to 10, before it opens.
- **Note timing** in the Settings panel moves the falling notes later or earlier against the sound, for a display or headphones that add their own delay (`--note-timing MS`).

### Changed

- A song now opens with no part played and **All parts** on, shown as the grid, with the Parts panel open whatever panel was open before. Reset goes back to the same.
- The **All parts** button is yellow while it shows beside your columns, and teal while it is alone.
- On a touch screen a tap turns **All parts** on and off, and a long press shows it alone, as a right-click does.
- A loose MIDI or KAR file opens with the parts the PM Package Builder would suggest (an instrument each, by kind of instrument, the drums last) instead of one per channel, and can be switched **By channel** (C) as a package's song can.
- The all-parts grid shows the drums as a row of pads across its foot, one line of text tall, lighting as they are hit, instead of a strip of lanes down the left of its boxes: the boxes keep nearly the whole grid, so the instrument you want to play is easier to find. The row has a pad for each of the thirteen drum sounds where there is room, the six lanes where there is not, and it is there whatever the drum lanes switch says.
- A song opened as a file, and the parts the Package Builder suggests, now list their parts by instrument family in General MIDI's order: the pianos first, then organs, guitars, basses, strings, brass, winds and synths, with the drums always last. Parts of one family stay in the order they first play.

### Fixed

- Falling notes reach the keys when the sound is heard, not about 40 ms before it.

## [1.0.0] - 2026-12-03

### Added

- The song list has a scroll bar at the right: drag it, or click it, to go far through the songs at once.

### Changed

- A column where the drums are the only part played shows them in thirteen drum lanes, beside the
  other columns' keys and beside Show every part; with a melody on the same column, the drums stay
  in the strip beside the keys.
- The chords on the columns, the last chord in their corner, the beat lines and the chord you play
  are no longer experimental: the View panel's Experimental heading is gone, and they sit with the
  other settings for the columns, after the drum lanes. They stay off until you switch them on.
- **Rotate** moved from the View panel to the Parts panel, between Reset and Views; it is dimmed
  while there is one column.
- Show every part moved from the Parts panel to the title row, as **All parts**, left of Parts. Right-click it
  (or tap it twice on a touch screen) to show only the every column, the whole width.

### Removed

- The Part lights switch in the View panel, the **N** key and `--no-lights`: the lights by each
  part's name are always on.

## [0.12.0] - 2026-12-03

### Added

- **MIDI out has a level**, from 10% to 100% (**Shift+[** and **Shift+]**, MIDI level in the
  Settings panel, or `--midi-level PERCENT`): it turns the song down on an arranger keyboard so the
  keys you press yourself are heard over it. It scales the channel volumes sent to the port and
  nothing else, takes effect as soon as it changes, and is remembered between runs.
- In the list of MIDI outputs, a device the system also lists as an input is followed by a line
  that chooses it as the output and the input at once.
- **The chord you play on a MIDI instrument is named above the keys** (Settings, under
  Experimental, with MIDI only; `--played-chord on|off` and `--chord-split KEY`): the keys held
  below the split are read, so the right hand's melody does not change the name, and an inversion
  names itself. Keys that spell nothing known stay unnamed.
- **Narrow drum lanes** (the View panel, or `--narrow-lanes on`) keeps every drum lane at its
  narrowest whatever room there is, so the keys take the rest of the width. Remembered between runs.
- The window title carries the version, such as "PianoMachine 0.12.0", to quote when you report a
  problem or check that an update took.

### Changed

- Every part can be taken off the screen: Play and View can be taken from every part, and the
  columns then stand empty, with their keyboards and no notes. A song still opens with its busiest
  part played, the last part played is no longer kept, and watch mode is gone with it.
- A chord's name stays at the column's left, on a faint plate that lifts it off the notes falling
  under it, instead of moving aside for them. Where a note's letter would fall under a name, the
  note keeps its box and loses the letter.
- Show every part is now a picture at the top of the Parts panel, left of the timelines button,
  lit while every part falls; under the rows only Reset and Views are left.
- A gap and a bright rule divide the drum lanes from the keys, the whole height of the window, so
  the last drum lane no longer reads as the first column of the piano roll.

### Fixed

- A tap picks the note the finger came down on, not the one that had fallen under it by the time
  the finger lifted. A finger landing within ten points of a note picks the nearest, so a black
  key's note or a short one can be tapped.
- A part that has proven it plays chords is named wherever it sounds, instead of losing its name
  wherever it thins out to two notes.
- The narrowest drum lane follows the font, so a pad's name is drawn whole on a tablet's dense
  screen instead of being squeezed to half its size.

## [0.11.0] - 2026-12-03

### Added

- **Softer colors** (**F3**, the View panel, or `--soft-colors on`): every note color drawn at 45%
  of its brightness, for a screen that glares less. It softens the notes, the drum lanes and their
  pads, the keys they light and the Parts panel's colors alike, and is remembered between runs.
- The slim Parts panel has a button that opens every part's controls at once, and closes them all.

### Changed

- A lone column shows its number and its parts' pictures at its top, as several columns do.

## [0.10.0] - 2026-12-03

### Added

- Favorites have folders, one level deep: the star asks which folder a song goes in, each folder
  is a filter in the song list, and folders are made, renamed and deleted from the same list. The
  songs starred before become the first folder, *Favorites*.
- Favorites can be exported to a file and imported from one; importing adds to the folders on the
  device and never replaces them.
- A right-click on a part's column chip, or a middle-click on its View, puts the part alone on a new column, or on the last column when no other part is played there; Alt+Shift with a number does the same.
- In the Parts panel, clicking a part's Play or View role that is already set moves the part to the
  next column, as a click on its column number does.
- A right-click on a part's Play or View role in the Parts panel makes it the only part falling on
  its column.
- The song list has a Language button that shows only the songs in one language, under any filter;
  Ctrl+Up and Ctrl+Down step through the languages, and the choice is remembered.
- Click a part's number in the Parts panel to pick the part out on the screen: for two seconds
  every other part's notes fade back, on every column, while this part's are left as they are.

### Changed

- The drums of a part you are not playing, shown with D, fall in full color like every other note.
- The slim Parts panel has the timelines button too, and the part under the cursor stands out, lit and outlined like the song browser's chosen song.
- Colored by pitch, the white keys take the rainbow's colors in order up the scale: C red, D orange, E yellow, F green, G blue, A purple, B pink. Sharps stay a darker shade of the note below.
- Show every part adds a column of its own, numbered 0, on which every part falls; the other
  columns, the first included, go on showing the parts as their roles say.
- Each part's notes fall in its full color, and the parts list draws the part's number and timeline in that same color.
- A sounding note's edge lights white, so it stands out on any part's color.
- G now draws each part's timeline faintly under its name in the Parts panel, wider than before, instead of in place of its roles: the roles stay, and the slim panel shows the timelines too.
- The part timelines are on at first, also for anyone who had turned the old ones off, and still remembered between runs; `--no-timelines` hides them for a run.
- The Parts panel's densest layout is gone, the one that replaced each part's four roles with a
  single button stepping through them. The panel now goes no further than one line a part with the
  roles as pictures, and scrolls when they do not fit, as it already did on a tablet.

### Fixed

- The click that brings the window to the front acts too, instead of being lost.

## [0.9.0] - 2026-12-03

### Added

- The Settings panel chooses the sound bank: **Choose…** picks a `.sf2` file, which is remembered, and **Default** goes back to Colombo.
- On an iPad the Colombo download waits until you tap **Download**, in a notice over the song or in Settings.
- The screen stays on only while a song plays, and on an iPad the song pauses when you leave the app.
- On an iPad, the Settings panel pairs a Bluetooth MIDI keyboard: **Pair…** under Bluetooth MIDI shows the system's pairing sheet.
- On the iPad, Settings has Keep the screen on: Never, While a song plays (as before) or Always.
- F10 opens the packages folder in the file manager, as in KaraokeMachine.
- A button beside Pin in the Parts panel shows the parts' timelines, as G does, for tablets.
- Each release has the iPad app, as an unsigned `.ipa` that you sign with your own Apple ID to install.
- G shows each part's timeline in the Parts panel in place of its roles: where in the song it plays and how busily, with a line where the song is now. It is remembered; `--timelines` turns it on for a run.
- On a computer the window opens where it was left, at the size it was left, as in KaraokeMachine; a place on a monitor no longer connected is ignored and the window is centered.
- The song list can be a table: a line a song with a column each for the title, the artist, the length and the parts. Two buttons at the right of the filters switch between it and the grid, and the choice is remembered.

### Changed

- The drum lanes are narrower unless you play a part with drums, leaving the keys more room.
- On the iPad, the light beside each part is always on, in the full and the slim Parts panel; the View panel no longer has its switch there.
- The lists to pick from (the MIDI ports, the languages, the song's views and Settings) and the keys sheet are drawn in the new colors, with rounded corners; on a tablet each line of a list is as tall as a fingertip.
- The song screen has a title row and a bottom bar in place of the two rows of buttons and the status line. The title row has the way back to the songs, the song's title and artist, the MIDI instruments, and the Parts, Practice, View and Settings tabs. The bottom bar has Restart, Play, the time, the seek bar, Loop and the speed.
- Practice, View and Settings open as panels at the right: beside the notes with a mouse, over them on a touch screen. The Settings panel replaces the Settings list, and `--panel practice|view|settings` replaces `--settings-list`.
- The Parts panel replaces the parts list. Each part has a role: I play, Shown, Heard or Off, with Solo and, with several columns, a chip for its column. The panel gets denser to fit the window and scrolls past that. On a tablet it stays pinned beside the notes until you unpin it.
- Tab opens and closes the Parts panel; Shift+Tab, Ctrl+Tab and G are gone, and so are the part timelines. `--panel parts|practice|view|settings|none` replaces `--parts-view`, and `--part-timelines` is gone.
- Right-clicks and middle-clicks on parts no longer play, mute or solo them alone or in pairs.
- The last part played can be set to Heard or Off: the screen then just shows the song falling.
- The song list shows each song as a row with a cover, the title and artist, its length and how many parts it has, in as many columns as fit.
- Filters under the search show All, Recent, Favorites or one package's songs; Ctrl+Left and Ctrl+Right step through them.
- A star on each song, or Ctrl+D, makes it a favorite; a song opened from the list has the same star in the title row. Recent and Favorites are kept on each device.
- On a tablet, a list let go while it moves keeps scrolling for a moment, and the empty song list says to copy packages into PianoMachine's folder in the Files app.
- The notices about the sound bank, the font and song views say what is happening in plain words, without naming command-line options or environment variables.
- The app remembers whether the Parts panel is slim and whether the panels are pinned, for the next time it starts. The slim panel no longer shows each part's instrument picture.
- One part always falls again: the last part with Play or View cannot be given Hear or Off, and a notice says why.
- The Parts panel's Pin now pins every panel: Practice, View and Settings open beside the notes too, or all over them.
- Tab, and the Parts tab, step the Parts panel through open, slim and closed; the slim panel shows each part's name and Solo, and Show every part, Reset and Views as pictures.
- The Parts panel shows the roles and Solo as pictures (play, an eye, a loudspeaker, a struck-through circle; headphones for Solo), and the role chosen is lit in its own color: I play yellow, Shown blue, Off red. The column chip shows just the column's number.
- How many columns there are is set at the top of the Parts panel instead of in the View panel, and By channel moved to the foot of the Parts panel.
- The Parts panel has a Pin button on a desktop too: pinned it sits beside the notes, unpinned it lies over them. Practice, View and Settings now always open over the notes.
- Show every part no longer changes the roles: every part falls while it is on, the roles keep their values and can be changed meanwhile, and the button says Showing every part.
- The slim Parts panel's three buttons under the parts are lower.
- Tab and the Parts tab only open and close the Parts panel again; a double-arrow button beside its close button makes it slim and back.
- The slim Parts panel keeps the columns and each part's picture, and a ⋯ button on each part opens a line under it with its roles, column and Solo; several can be open at once.
- A panel over the notes ends under its last row, as a card with a rounded corner, so the notes still fall below it; a click there reaches the notes. A panel taller than the window still fills it and scrolls.
- On a tablet, a song with many parts keeps all four role buttons on each part in the Parts panel, and the list scrolls, instead of a single button that steps through the roles.
- The README is a short page with screenshots; every feature, key and option is in the new user guide, `docs/GUIDE.md`.
- `PM_DATA` names another data folder for the run, so a trial run reads none of your packages.
- The piano rolls side by side are now called **columns**, since what a column shows may later be other than a piano roll: the Parts panel's **Columns** stepper, "Column 2" at a column's top, the keys' help and the notices all say so. `--columns`, `--column` and `--column-name` replace `--rolls`, `--roll` and `--roll-name`, which still work, and views saved before load as they were.

### Removed

- The Parts panel's header no longer says how many parts you play and on how many columns.
- On an iPad, Settings no longer shows the views folder, which cannot usefully change there.

### Fixed

- Adding a newer version of a package replaces the older one instead of asking to rename a file; the copy is named after the package, as in KaraokeMachine.
- The column of the part picked in the parts list is framed only while that part is played, and only where its notes fall, not over its keys.
- Note names drawn large on the falling notes, and the loop's A and B marks, sit where they belong again instead of below their notes when the lyrics are shown above the roll.

## [0.8.0] - 2026-12-02

### Added

- An iPad app, built from source on a Mac and not released yet: the whole app, landscape, with
  MIDI in and out. Packages go in its folder in the Files app, and a package or MIDI file can be
  opened in it from there. A tap works as a click; the on-screen keyboard shows when the search box
  is tapped.
- A **‹** before the song's name on the title line: a click or a tap on the name goes back to the
  song list, as Esc does.
- On a touch screen, dragging a finger scrolls the song list, the parts list and the open lists.
- Clicking a falling note on a piano roll selects its part's line in the parts list, showing the list
  and scrolling it there, so you can tell which part a note belongs to.
- With more than one piano roll shown, the roll of the part picked in the parts list is framed, so
  you see which roll it falls on.

### Changed

- A long song name is cut short with an ellipsis rather than drawn under the MIDI ports and the
  time.
- Text drawn once is kept for the next frames, which makes the screen smoother on slower machines
  such as an iPad.
- The falling notes move smoothly between the audio's timing reports rather than jumping to each,
  and no longer jump up and down when a song starts.
- On the iPad the screen draws with OpenGL ES, which keeps the falling notes smooth.
- The line marking a chord change on a piano roll now passes under the falling notes; only the
  chord's name is drawn over them.
- The parts list's Play box now also shows each part's piano roll, and the Roll column is gone. With
  several rolls the box holds the roll's number, filled with the roll's color while the part is
  played. Shift+click it (or turn the wheel over it) to move the part to the next roll, and
  Shift+right-click it to put the part alone on a new roll.
- Coloring notes by part uses a new palette ranked so the first parts get the most distinct colors;
  drum parts no longer use up the best ones, and every note of a part, black keys too, falls in its
  one color rather than a nearby hue that could be mistaken for another part's.

### Fixed

- Letters after some pairs, as in "Ty pe" or "PMTe st1", are no longer drawn with a gap before
  them, in DejaVu Sans and other fonts that kern.
- Package Builder: adding or removing a favorite on a package's **Sourced from** tab keeps you on that
  tab, so you can add one list after another, and says which list changed.

## [0.7.0] - 2026-12-02

### Added

- **Beat lines on the rolls** (Settings, under Experimental, or `--beat-lines on`): a faint line
  at every beat, and an amber one at the first beat of each bar; 6/8, 9/8 and 12/8 in dotted beats.
- Chords on the rolls can be drawn **where struck**: a detected chord's line falls where its notes
  are played instead of on the beat (Settings, under Experimental, or `--roll-chords struck`).
- **Ctrl+Tab** hides the parts list and, pressed again, brings back the view it had.
- A chord held for a long time is named again on the piano rolls, with no line, at a bar line about
  half a roll further up, so its name stays in sight while it lasts.
- **Last chord in the rolls' corner** (Settings, under Experimental, or `--last-chord on`): with
  chords on the rolls, the last chord to reach the keyboard is named in each roll's top-right corner,
  until two seconds after it ends with no chord after it.
- A piano roll can be named, such as "Right hand": click its number at its top, or press Alt+N, and type. The name shows after the number, is kept in views, and comes back on the next roll added after a roll is taken away by mistake.
- The second row of the song's controls has buttons for the chords over the lyrics, the chords and beat lines on the piano rolls, the drum lanes, and the MIDI in and out lists.
- The song's controls are in two rows: play/pause and stop buttons (drawn as icons), speed, transpose, metronome, loop and the seek bar on the first; what the screen shows on the second. Stop pauses and goes back to the start, or to the loop's A.

### Changed

- The chord names on the piano rolls are drawn a step smaller than the note names in the falling boxes, drawn over the notes rather than behind them, and moved right of any note or auto-fit arrow in their way so they never cover a note's name.
- The Package Builder mutes a channel the file keeps at volume 0 under every note, so it is no longer
  suggested as a part that plays nothing; its page says the channel is silent.
- Beat lines, when on, fall across the drum lanes too, not only the piano rolls.
- The drums are always the last part of a loose file, and of the parts the Package Builder suggests, instead of wherever they first play.
- **G** shows and hides the timelines in the full parts list, and the app remembers which (also in
  the Settings list, and `--part-timelines on|off` for a run). **Tab** now steps through three views
  (full, names only, hidden): the "no timeline" view is gone, and `--parts-view switches` with it.
- The parts list's Play, Mute, Solo and Roll columns are headed by pictures instead of words, so each is only as wide as its boxes, in every language, and the piano rolls get the room; point at a column to see its name.
- The **Roll** box of a part whose notes are not on the screen shows its roll's color darker.

### Fixed

- A part put alone on a new roll during Play all stays played when Play all is turned off.
- The mouse wheel moves through the lists that open over the song (Settings, Views, the language
  and the MIDI ports) instead of scrolling the parts beneath them.

## [0.6.0] - 2026-12-02

### Added

- The app speaks English and Brazilian Portuguese: it starts in the system's language, and
  **Ctrl+L** on either screen picks another, at once and remembered. `--locale` picks one for a run.
- The Package Builder edits a song's parts on its page: rename a part and change its instrument,
  split it by key, by time or by track, merge two, edit which notes each takes, add a channel or
  put the suggestion back, with test play, solo and mute beside them. Fixes and the default
  transpose are edited there too, and a song's parts can be copied from another version of it.
  Every change is saved at once, packages take the edited parts, and a scan never undoes them.
- The song list marks songs whose parts were edited, with a filter for edited and still-suggested
  songs.
- The General MIDI instrument names that name parts are translated with the app; **Ctrl+Shift+L**
  keeps them in their original English instead, and the choice is remembered.
- Chords on the rolls, an experimental setting (Settings, under Experimental, or `--roll-chords off|chart|detected`): a faint line across a piano roll where each chord starts, with its name, from the song's own chart or detected from each part's notes.
- Chords over the lyrics, an experimental setting (Settings, under Experimental, or `--chords on`): the chords a file marks among its lyrics are written above the words, each over the syllable where it starts.
- The parts list marks the part that plays the tune of the words with a small note after its name,
  found as KaraokeMachine finds a song's melody channel.
- The parts list draws a small picture of each part's kind of instrument (keys, guitar, bass,
  strings, voice, brass, winds, synth, drums and more) before its name.
- A song from a package, or sent by the Package Builder, can be played by channel instead of its
  curated parts: the **Curated / By channel** switch beside Reset, or **C**, starts it again with
  one part per MIDI channel, its fixes and transpose kept.
- A piano roll whose keys get too narrow to read says **Too narrow: widen the window** across
  its top. Rolls are never refused for the window's width.
- Rotate the piano rolls: Alt+], or the Rotate button beside the Rolls buttons, moves every part
  to the next roll and the last roll's parts to the first (1 to 2, 2 to 3, 3 to 1), so the
  rightmost roll comes to the left; Alt+[ rotates them the other way.
- The Package Builder measures each song's chords at the scan: how much of the song the piano rolls would name chords over and, where the file carries a chord chart, how often detection agrees with it. The Songs list filters by them and sorts by chords shown, and a song's page says them.
- A Settings list (Ctrl+, or the Settings button) shows the settings changed less often, each with its value, and changes them with a click or a key; the views folder is chosen there now.
- Song views: save a song's parts (played, muted, soloed, grouping, rolls, drum lanes) as named views and put one back with a click or a number (V, or the Views button); the view put back is named under the parts, with an asterisk once changed. Rename, delete with confirmation, and save changes into a view. Views live in a views folder (Documents\PianoMachine\Views unless you choose another), so a folder your cloud drive syncs shares them between computers; they can also be saved to and loaded from any other folder.

### Changed

- Auto-fit announces each change of keys: a blue line falls with the notes, the keys about to go
  are shaded and arrows show which way each end moves; the keys then glide to the new range
  instead of jumping.
- With MIDI out on, the count-in and the metronome click play on the MIDI device (a wood block on
  the drum channel) instead of the computer's audio.
- The suitability score no longer penalizes a channel whose instrument changes when its parts
  split it there, nor parts cut by track or time; a guitar's strum ringing into the next no longer
  counts as extra notes, and a part with a handful of notes no longer decides the playable range.
- Auto-fit is on by default.
- The metronome, count-in, click volume, lyrics, note names, repeated names, auto-fit and colors
  are remembered between runs, in `settings.json`; the speed, transpose, loop and parts still start
  afresh with each song.
- With the colors by part, a part's black-key notes fall in a slightly shifted, slightly darker shade of its color, so they stand apart from its white-key notes.
- The Play, Mute and Solo boxes take the mouse alike: a click toggles the box alone; a right-click
  checks it on that part only (for Play, only among the parts on the same roll); a middle-click on
  Play or Mute plays and mutes the part at once, and on Solo solos and plays it. Play and mute
  together, and solo and play together, moved from the right-click to the middle-click.
- A soft drum hit no longer has a white line along its bottom: its darker shade marks it, and only a
- strong hit keeps its line along the top.
- The screen shows one part at a time: until a part is played, only the part in focus falls
  (at first the busiest; Page Up/Down or a click on a part's name moves it), and the parts list
  shows a timeline of where each part plays. A click on the Play heading plays every part, so
  every part falls as before.
- A part keeps its color when played: its falling notes, its name's chip and its timeline stay
  as they were, and only its name in the parts list turns white.
- When the drums are alone on the screen, they take the whole width with no keyboard, in thirteen
  lanes: closed, pedal and open hi-hat, side stick, snare, clap, kick, three toms, crash, ride and
  other.
- The two small lines of keys under the title are gone: **H** (or **?**), or a click on "H: keys" on the title line, opens a sheet of every key over the song, in the full text size and grouped by what they are for, with pages when the window is too small for all of it.
- One part is always played: a song opens with its busiest part played, and the last part played
  cannot be unchecked. Clicking a part's name no longer changes what is shown; `0` plays only the
  part under the cursor; a second click on the Play heading goes back to the part played last.
- A click on a part's name only selects its line; right-click the name to play that part and no
  other on the first roll, leaving the parts on the other rolls as they are.
- Clicking a part's name selects its line in the parts list; right-clicking it also plays that
  part and no other.
- Right-clicking the Play box of the only part played toggles its mute and keeps it played,
  instead of being refused.
- The parts list has a column of its own at the right, so it no longer covers the notes and keys; its switches are rounded check boxes, closer together.
- **Tab** steps the parts list through four views (everything, no timeline, names only, hidden), **Shift+Tab** back; `--parts-view` picks one at the start.
- Reset and the curated / by channel switch moved from the parts list's heading to the control strip, where the switch is one **By channel** button, lit when on; the parts list is narrower for it, and its timeline column takes 6% of the window (60 to 120 pixels) instead of a fixed 120.
- The Package Builder edits a song's parts on a page of its own, opened with ♫ in the song list or *Edit the parts* on the song's page, which now only shows the parts, fixes and transpose. The parts page has **Play on the app**, sending the song to PianoMachine with what the page shows.
- A **Play all** button, left of Reset under the parts list, plays every part until it is clicked
  again, which puts every Play box back exactly as it was. While it is on, the Play boxes are
  green and still switch as usual. A click on the Play heading no longer does anything.
- **Reset** (and **R**) now asks to be confirmed: the first click lights the button as "Sure?", and
  only a second click within a few seconds resets the parts.
- Clicking **Play all** also colors the notes by part, and ending it puts your colors back; Pitch
  still switches in the meantime. A right-click on **Play all** starts it without changing the
  colors.
- Switching a packaged song between its curated parts and parts by channel carries on where it
  was, keeping the loop and transpose, instead of starting again from the beginning.
- Always showing the drum lanes (D) is remembered for the next start, like the other switches.
- The activity lights (N) are remembered for the next start, like the other switches.
- The **Reset** button moved from the control strip back to the parts list, on a line of its own under the parts, where it is harder to click by mistake.
- With more than one piano roll, each roll has its own color, always the same for the same roll:
  its number at the top and the Roll box of every part on it are filled with it. Beside the
  number are the pictures of the parts on that roll. A roll with no part on it is no longer
  shown as an empty octave.
- The part pictures beside a roll's number show only the parts played on that roll; with no part
  played, every part's picture shows, dimmed.
- Only the parts you play fall, on whichever piano roll they are: a part moved to another roll no
  longer falls there unplayed. A middle-click on a part's Roll box moves it and plays it, and a
  right-click that puts it on a new roll plays it too. The Roll box is no longer lit green.
- With auto-fit and several rolls, a roll whose parts have finished, or rest for a long while,
  shrinks to one octave, so the rolls still playing get its room.
- The parts list's timeline shows how busy each part is, not only where it plays: a bar stands taller the more of the part's notes start there, compared across all the parts, and a stretch where the part only holds notes is a low bar.
- Any number of piano rolls, up to nine, instead of one second roll. Alt+- and Alt+=, or the
  Rolls buttons at the end of the control strip, take one away and add one, while the window has
  room. The parts list's 2nd box is now a Roll box showing each part's roll: a click, the mouse
  wheel over it, or Alt with the part's number moves the part to the next roll; a right-click or
  Alt+Shift with the number puts it alone on a new roll. Each roll is numbered, and an empty one
  shows an octave, dimmed. `--second` is replaced by `--rolls N` and `--roll R:N,N`.

### Removed

- The PM Spec Editor is gone: a song's parts are edited on its page in the Package Builder. The
  setup programs take an installed Spec Editor away on upgrade; `pm-pack spec` and `pm-pack build`
  still make packages from a spec.
- A part can no longer be hidden (right-click on its Mute box, crossed box): with one part always
  played it no longer changed what was drawn.

### Fixed

- A falling note on a black key is always drawn over the notes on the white keys beside it,
  whatever part they belong to, so another part's note no longer hides it or its name.
- The Package Builder keeps the page of the song list in the address, so reloading it, a bookmark
  or the Songs tab comes back to the page you were on rather than to the first one.
- With the drum lanes always shown (**D**), the drum notes fall in them whichever part is in focus,
- whether a part is played or none is; before, the lanes stayed empty until the drums were picked.
- With auto-fit on, another piano roll is no longer refused for lack of room when the keys auto-fit
  shows leave room for it: the room is counted on the keys the rolls show together, section by
  section, not on each roll's keys over the whole song.
- On MIDI out, every new song starts with the keyboard put back in General MIDI mode, so it no
  longer inherits the reverb, chorus, bend range, tuning or drum bank the song before set.
- A song that makes a channel other than 10 a drum part, with Roland GS's "Use for Rhythm Part"
- message, plays those drums as a drum kit and shows them in the drum lanes, rather than playing them
- as a piano and showing them on the keyboard. MIDI out sends the message on, and a keyboard that
- sends it lights that channel's keys as drum pads.
- Words written once for each singer are read the way KaraokeMachine reads them: one singer's
  words in full, and only the lines the others sing alone, so a shared chorus no longer leaves
  fragments of two singers' lines, and a duet is left as it is.
- A line that several singers sing together, in a file that gives each singer a track of words,
  is shown once instead of once per singer ("Ain't Ain't Ain't Ain't").
- With the colors by part, each name in the parts list sits on a chip drawn like that part's
  falling notes, dim or bright with them, so a name no longer looks like another part's notes.
- With **Repeats** off, a run's name stays on its first note instead of appearing on each later
  note as the one before passes the keys, and a note back on its key after a rest of a second or
  more is named again.
- A right-click on a part's Roll box no longer refuses the new roll with "no room": the keys narrow to share the window, up to nine rolls.
- A song that picks its drum kit with a bank the SoundFont does not have, as XG songs do, now plays
  that kit (Power, Jazz, TR-808 and so on) on the built-in synthesizer, rather than the Standard kit.
- Connecting Bluetooth headphones or a phone while the app runs no longer leaves it silent with "Failed to get audio client: cannot change thread mode" until a restart: the sound moves to the new default device.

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
