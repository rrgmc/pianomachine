# Decisions

Every product-level decision, with the reasoning that produced it. A decision here is authoritative:
where an architecture note disagrees with one, the note is out of date.

**A new product decision gets written down here**, in the file for its area. What the product must
do is here too: a requirement and the decision that serves it are the same entry. How the thing is
built is [`ARCHITECTURE.md`](../ARCHITECTURE.md).

[Foundations](foundations.md) · [Parts](parts.md) · [The screen](display.md) ·
[Playback](playback.md) · [Packages](packaging.md) · [Curation](curation.md) ·
[The interface](interface.md) · [Failures](failures.md) · [Distribution](distribution.md) ·
[The repository itself](repository.md)

## [Foundations](foundations.md)

- [What PianoMachine is](foundations.md#what-pianomachine-is)
- [What the first version does, and does not](foundations.md#what-the-first-version-does-and-does-not)
- [Language and toolkit](foundations.md#language-and-toolkit)
- [Desktop first](foundations.md#desktop-first)
- [The iPad is the first device, Android after it](foundations.md#the-ipad-is-the-first-device-android-after-it)
- [The iPad port runs the whole app, and starts now](foundations.md#the-ipad-port-runs-the-whole-app-and-starts-now)
- [PianoMachine Pocket is a second app, for playing along](foundations.md#pianomachine-pocket-is-a-second-app-for-playing-along)
- [Pocket on the iPhone is an app of its own, "PM Pocket"](foundations.md#pocket-on-the-iphone-is-an-app-of-its-own-pm-pocket)
- [The Android port: Pocket first, then the full app](foundations.md#the-android-port-pocket-first-then-the-full-app)
- [A folder with everything in it](foundations.md#a-folder-with-everything-in-it)
- [Two executables on Windows](foundations.md#two-executables-on-windows)
- [Every program has its own icon](foundations.md#every-program-has-its-own-icon)
- [Code from KaraokeMachine is copied, not shared](foundations.md#code-from-karaokemachine-is-copied-not-shared)
- [No grading of the player](foundations.md#no-grading-of-the-player)

## [Parts](parts.md)

- [A part is a list of selectors](parts.md#a-part-is-a-list-of-selectors)
- [Playing a part and muting it are separate switches](parts.md#playing-a-part-and-muting-it-are-separate-switches)
- [A part can be soloed](parts.md#a-part-can-be-soloed)
- [Parts never overlap](parts.md#parts-never-overlap)
- [A loose file opens with the Builder's suggested parts](parts.md#a-loose-file-opens-with-the-builders-suggested-parts)
- [Parts by channel](parts.md#parts-by-channel)
- [Parts are listed by kind of instrument, the drums last](parts.md#parts-are-listed-by-kind-of-instrument-the-drums-last)
- [A packaged song can be played by channel instead of its curated parts](parts.md#a-packaged-song-can-be-played-by-channel-instead-of-its-curated-parts)
- [A song's parts can be saved as views, kept by the player](parts.md#a-songs-parts-can-be-saved-as-views-kept-by-the-player)
- [Clicking a part's number picks it out on the screen](parts.md#clicking-a-parts-number-picks-it-out-on-the-screen)
- [Right-clicking a part's number changes its color, saved in views](parts.md#right-clicking-a-parts-number-changes-its-color-saved-in-views)

## [The screen](display.md)

- [Only the parts being played are drawn](display.md#only-the-parts-being-played-are-drawn)
- [A part is no longer hidden](display.md#a-part-is-no-longer-hidden)
- [With no part played, nothing falls](display.md#with-no-part-played-nothing-falls)
- [All parts toggles between the whole song and the selected lanes](display.md#all-parts-toggles-between-the-whole-song-and-the-selected-lanes)
- [Every part can be a grid, a box per kind of instrument](display.md#every-part-can-be-a-grid-a-box-per-kind-of-instrument)
- [One part on the screen, the rest on a timeline](display.md#one-part-on-the-screen-the-rest-on-a-timeline)
- [Each part's kind of instrument is drawn before its name](display.md#each-parts-kind-of-instrument-is-drawn-before-its-name)
- [The part playing the sung line is marked in the parts list](display.md#the-part-playing-the-sung-line-is-marked-in-the-parts-list)
- [A part's notes fall in one color, played or not](display.md#a-parts-notes-fall-in-one-color-played-or-not)
- [A piano roll for every melodic part, behind a view per part](display.md#a-piano-roll-for-every-melodic-part-behind-a-view-per-part)
- [The places parts fall on are lanes; a piano roll is what one shows](display.md#the-places-parts-fall-on-are-lanes-a-piano-roll-is-what-one-shows)
- [After v1, a fretboard, a pitch track and chord boxes](display.md#after-v1-a-fretboard-a-pitch-track-and-chord-boxes)
- [Busy parts can fall on lanes of their own](display.md#busy-parts-can-fall-on-lanes-of-their-own)
- [The keyboard fits the parts played](display.md#the-keyboard-fits-the-parts-played)
- [Auto-fit: the keys can follow the song, in sections of fifteen seconds](display.md#auto-fit-the-keys-can-follow-the-song-in-sections-of-fifteen-seconds)
- [The keyboard leaves out stray notes](display.md#the-keyboard-leaves-out-stray-notes)
- [Drums are a row of pads, and fall in tracks only on a lane of their own](display.md#drums-are-a-row-of-pads-and-fall-in-tracks-only-on-a-lane-of-their-own)
- [A note's color is its pitch class](display.md#a-notes-color-is-its-pitch-class), or its
  octave in a third scheme
- [Every note color can be drawn softer](display.md#every-note-color-can-be-drawn-softer)
- [The note colors have a guide](display.md#the-note-colors-have-a-guide)
- [A note can go dark once it sounds, so the next one stands out](display.md#a-note-can-go-dark-once-it-sounds-so-the-next-one-stands-out)
- [Lyrics are shown as KaraokeMachine shows them](display.md#lyrics-are-shown-as-karaokemachine-shows-them)
- [The lyrics are a line of the parts list, and can have a lane of their own](display.md#the-lyrics-are-a-line-of-the-parts-list-and-can-have-a-lane-of-their-own)
- [A file's own chord marks are kept, and can be shown over the lyrics](display.md#a-files-own-chord-marks-are-kept-and-can-be-shown-over-the-lyrics)
- [Chords can be shown on the piano rolls, from the chart or detected per part](display.md#chords-can-be-shown-on-the-piano-rolls-from-the-chart-or-detected-per-part)
- [One part can be the song's chord part](display.md#one-part-can-be-the-songs-chord-part)
- [Beat lines can be drawn on the piano rolls](display.md#beat-lines-can-be-drawn-on-the-piano-rolls)
- [The moment to play can be a line above the keys](display.md#the-moment-to-play-can-be-a-line-above-the-keys)
- [A lane can show chords in place of its notes](display.md#a-lane-can-show-chords-in-place-of-its-notes)
- [A lane of chords can be drawn as a guitar's or a ukulele's](display.md#a-lane-of-chords-can-be-drawn-as-a-guitars-or-a-ukuleles)
- [A lane of chords can be drawn on a musical staff](display.md#a-lane-of-chords-can-be-drawn-on-a-musical-staff)
- [A lane of chords can be drawn as the chords' names alone](display.md#a-lane-of-chords-can-be-drawn-as-the-chords-names-alone)
- [The last chord can be named in the lanes' corner](display.md#the-last-chord-can-be-named-in-the-lanes-corner)
- [The chord played on a MIDI instrument can be named above the keys](display.md#the-chord-played-on-a-midi-instrument-can-be-named-above-the-keys)
- [A combined timeline of the parts on the lanes can be drawn under the seek bar](display.md#a-combined-timeline-of-the-parts-on-the-lanes-can-be-drawn-under-the-seek-bar)
- [The widgets are a crate of their own, kept apart as a library](display.md#the-widgets-are-a-crate-of-their-own-kept-apart-as-a-library)
- [Pocket's All keeps its notes tall, and its keys narrow in portrait](display.md#pockets-all-keeps-its-notes-tall-and-its-keys-narrow-in-portrait)
- [Pocket's lanes stretch to fill their width](display.md#pockets-lanes-stretch-to-fill-their-width)

## [Playback](playback.md)

- [The built-in synthesizer, with a bank that always plays](playback.md#the-built-in-synthesizer-with-a-bank-that-always-plays)
- [A GS drum part is drums](playback.md#a-gs-drum-part-is-drums)
- [Practice aids](playback.md#practice-aids)
- [A note reaches the keys when it is heard](playback.md#a-note-reaches-the-keys-when-it-is-heard)
- [MIDI in and out are a build feature](playback.md#midi-in-and-out-are-a-build-feature)

## [Packages](packaging.md)

- [PianoMachine has its own package format](packaging.md#pianomachine-has-its-own-package-format)
- [A song can declare its lyrics' encoding](packaging.md#a-song-can-declare-its-lyrics-encoding)
- [A package holds many songs](packaging.md#a-package-holds-many-songs)
- [A song's MIDI file ships unchanged](packaging.md#a-songs-midi-file-ships-unchanged)
- [The catalog is held in memory](packaging.md#the-catalog-is-held-in-memory)
- [Where packages are found](packaging.md#where-packages-are-found)
- [pm-pack is the command line over specs](packaging.md#pm-pack-is-the-command-line-over-specs)

## [Curation](curation.md)

- [Parts are required to package a song](curation.md#parts-are-required-to-package-a-song)
- [The Builder suggests parts, the curator decides](curation.md#the-builder-suggests-parts-the-curator-decides)
- [A channel the file keeps at volume 0 is muted, not suggested as a part](curation.md#a-channel-the-file-keeps-at-volume-0-is-muted-not-suggested-as-a-part)
- [Suitability also rates how well the parts separate](curation.md#suitability-also-rates-how-well-the-parts-separate)
- [The words are scored apart, and never move the suitability](curation.md#the-words-are-scored-apart-and-never-move-the-suitability)
- [The Package Builder is a local web page](curation.md#the-package-builder-is-a-local-web-page)
- [The Package Builder curates a folder, as KaraokeMachine's does](curation.md#the-package-builder-curates-a-folder-as-karaokemachines-does)
- [A package takes each song's suggested parts until they are edited](curation.md#a-package-takes-each-songs-suggested-parts-until-they-are-edited)
- [A song's parts are edited on its page in the Builder](curation.md#a-songs-parts-are-edited-on-its-page-in-the-builder)
- [The Spec Editor is retired](curation.md#the-spec-editor-is-retired)
- [The Builder shows which channel plays the sung line](curation.md#the-builder-shows-which-channel-plays-the-sung-line)
- [The Builder counts a song's chords for picking songs, and stores none](curation.md#the-builder-counts-a-songs-chords-for-picking-songs-and-stores-none)
- [The curator's rating is the Builder's "Your score"](curation.md#the-curators-rating-is-the-builders-your-score)
- [The Builder's pages are translatable](curation.md#the-builders-pages-are-translatable)
- [The Builder plays a song on the PianoMachine app, when Settings says so](curation.md#the-builder-plays-a-song-on-the-pianomachine-app-when-settings-says-so)

## [The interface](interface.md)

- [One layout for the mouse and for touch](interface.md#one-layout-for-the-mouse-and-for-touch)
- [No setting is experimental: each is in its panel's own groups](interface.md#no-setting-is-experimental-each-is-in-its-panels-own-groups)
- [The View and Settings panels are in foldable sections](interface.md#the-view-and-settings-panels-are-in-foldable-sections)
- [Songs are picked in the app's own window](interface.md#songs-are-picked-in-the-apps-own-window)
- [There is no phone remote](interface.md#there-is-no-phone-remote)
- [The song list is one list, searched as you type](interface.md#the-song-list-is-one-list-searched-as-you-type)
- [Recent and Favorites are kept on each device, and shared by the app and Pocket](interface.md#recent-and-favorites-are-kept-on-each-device-and-shared-by-the-app-and-pocket)
- [A favorites folder or a song's views go to another device by QR code](interface.md#a-favorites-folder-or-a-songs-views-go-to-another-device-by-qr-code)
- [The screen stays on while a song plays](interface.md#the-screen-stays-on-while-a-song-plays)
- [The keys for parts](interface.md#the-keys-for-parts)
- [Text is drawn in a system font](interface.md#text-is-drawn-in-a-system-font)
- [On a touch screen the hints name no keys](interface.md#on-a-touch-screen-the-hints-name-no-keys)
- [Esc never ends the app on a tablet or a phone](interface.md#esc-never-ends-the-app-on-a-tablet-or-a-phone)
- [Esc closes a panel, Shift+Esc leaves the song](interface.md#esc-closes-a-panel-shiftesc-leaves-the-song)
- [Ctrl or Alt with Backspace clears what is typed](interface.md#ctrl-or-alt-with-backspace-clears-what-is-typed)
- [The keys for the practice aids](interface.md#the-keys-for-the-practice-aids)
- [Shift+H shows the color guide, Shift+C picks the chord part](interface.md#shifth-shows-the-color-guide-shiftc-picks-the-chord-part)
- [The practice aids with the mouse](interface.md#the-practice-aids-with-the-mouse)
- [The Settings list holds what is changed less often](interface.md#the-settings-list-holds-what-is-changed-less-often)
- [The player's switches are remembered; a song's are not](interface.md#the-players-switches-are-remembered-a-songs-are-not)
- [The window opens where it was left](interface.md#the-window-opens-where-it-was-left)
- [The window title says which version is running](interface.md#the-window-title-says-which-version-is-running)
- [The keys for MIDI](interface.md#the-keys-for-midi)
- [The app has a control API, on the loopback address only](interface.md#the-app-has-a-control-api-on-the-loopback-address-only)
- [The app speaks a language chosen in it](interface.md#the-app-speaks-a-language-chosen-in-it)
- [The instrument names can stay in English](interface.md#the-instrument-names-can-stay-in-english)
- [The click that brings the window to the front also acts](interface.md#the-click-that-brings-the-window-to-the-front-also-acts)
- [A lane's settings are inside it, unfolded](interface.md#a-lanes-settings-are-inside-it-unfolded)
- [All parts is always in part colors, and Colors is only for the lanes played](interface.md#all-parts-is-always-in-part-colors-and-colors-is-only-for-the-lanes-played)
- [Pocket's screens: the song list, All and the lanes](interface.md#pockets-screens-the-song-list-all-and-the-lanes)
- [Pocket's screens take the full app's names: All parts, Stage and Lanes](interface.md#pockets-screens-take-the-full-apps-names-all-parts-stage-and-lanes)
- [Pocket's All: the lane over the pads, the lyrics and the bar, the menu at the bar's end](interface.md#pockets-all-the-lane-over-the-pads-the-lyrics-and-the-bar-the-menu-at-the-bars-end)
- [Pocket's lanes: the Parts dialog, a panel at a time, each song's lanes kept on the device](interface.md#pockets-lanes-the-parts-dialog-a-panel-at-a-time-each-songs-lanes-kept-on-the-device)
- [Pocket keeps its own settings, and shares the songs, banks, Recent and Favorites](interface.md#pocket-keeps-its-own-settings-and-shares-the-songs-banks-recent-and-favorites)
- [A window's size and touch sizes can be chosen for a run](interface.md#a-windows-size-and-touch-sizes-can-be-chosen-for-a-run)

## [Failures](failures.md)

- [Every failure is shown, with its reason](failures.md#every-failure-is-shown-with-its-reason)
- [What each failure does](failures.md#what-each-failure-does)
- [A lost audio device is opened again on the next play](failures.md#a-lost-audio-device-is-opened-again-on-the-next-play)
- [Unplayable songs are found after the list opens](failures.md#unplayable-songs-are-found-after-the-list-opens)

## [Distribution](distribution.md)

- [A release carries KaraokeMachine's kinds of carriers](distribution.md#a-release-carries-karaokemachines-kinds-of-carriers)
- [The Android apps are signed with the project's key](distribution.md#the-android-apps-are-signed-with-the-projects-key)
- [One carrier holds every program](distribution.md#one-carrier-holds-every-program)
- [The Windows setup program installs per user](distribution.md#the-windows-setup-program-installs-per-user)
- [macOS packages are notarized or not published](distribution.md#macos-packages-are-notarized-or-not-published)
- [A release is a draft until somebody publishes it](distribution.md#a-release-is-a-draft-until-somebody-publishes-it)
- [The app says when a newer release is out](distribution.md#the-app-says-when-a-newer-release-is-out)
- [Every carrier is built by CI, and a dry run builds them all](distribution.md#every-carrier-is-built-by-ci-and-a-dry-run-builds-them-all)
- [The portable copy is the programs, not yet a portable mode](distribution.md#the-portable-copy-is-the-programs-not-yet-a-portable-mode)
- [File associations](distribution.md#file-associations)
- [Opening a package adds it](distribution.md#opening-a-package-adds-it)

## [The repository itself](repository.md)

- [How the documents are organized](repository.md#how-the-documents-are-organized)
- [The README is for the people who use it](repository.md#the-readme-is-for-the-people-who-use-it), and short; the user guide has the detail; its pictures are drawn by `task screenshots`, in a pull request of their own, never a feature's
- [The website is a page per language that sends readers to the release and the guide](repository.md#the-website-is-a-page-per-language-that-sends-readers-to-the-release-and-the-guide), at rrgmc.github.io/pianomachine
- [The order things are built in](repository.md#the-order-things-are-built-in)
- [The song corpus is used, never copied](repository.md#the-song-corpus-is-used-never-copied)
- [The code mirrors KaraokeMachine's](repository.md#the-code-mirrors-karaokemachines)
- [What is copied from KaraokeMachine is listed](repository.md#what-is-copied-from-karaokemachine-is-listed)
- [The Android shell is Kotlin, in KaraokeMachine's layout](repository.md#the-android-shell-is-kotlin-in-karaokemachines-layout)
- [Everything is written in US English](repository.md#everything-is-written-in-us-english)
- [PianoMachine never uses KaraokeMachine's ports](repository.md#pianomachine-never-uses-karaokemachines-ports)
- [Trial runs keep off the person's own ports and data](repository.md#trial-runs-keep-off-the-persons-own-ports-and-data)
- [Agent instructions live in AGENTS.md](repository.md#agent-instructions-live-in-agentsmd), which `CLAUDE.md` imports
- [Code only one platform compiles is a file named for it](repository.md#code-only-one-platform-compiles-is-a-file-named-for-it), for CI's `platforms` rules
- [Master is reached through pull requests that pass CI](repository.md#master-is-reached-through-pull-requests-that-pass-ci), the `CI ok` check
