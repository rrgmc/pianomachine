# What the PianoMachine app says, in US English. See `src/words.rs`.
#
# Plain application language, as KaraokeMachine's catalogs: a sentence or two, consequence first.
# The key caps (Space, Shift+O, Ctrl+L) stay in the messages and in the keys sheet's code, since
# they are what is printed on the keys. Song titles, artists, part names, port names and errors
# from the system are data and arrive as values.
#
# The screen's own labels (the control strip, the parts list, the drum lanes) are in
# `pm-display/i18n/`.

## The keys sheet: its title, its sections, and what each key does

keys-title = Keys
keys-section-playing = Playing
keys-section-parts = Parts
keys-section-rolls = Rolls
keys-section-practice = Practice
keys-section-view = View
keys-section-midi = MIDI
keys-play-pause = play / pause
keys-seek = back / ahead 5 s
keys-home = to the start, or to A
keys-back = back to the songs
keys-sheet = this sheet
keys-language = language
keys-settings = settings
keys-play-part = play a part
keys-mute-part = mute it
keys-solo-part = solo it
keys-pick-part = pick a part
keys-play-picked = play the part picked
keys-mute-solo-picked = mute / solo it
keys-only-focus = play only the focus part
keys-unmute-all = unmute all
keys-unsolo-all = unsolo all
keys-reset-parts = reset the parts
keys-grouping = curated / by channel
keys-views = the song's views
keys-next-roll = part to the next roll
keys-new-roll = part to a new roll
keys-picked-next-roll = picked part, next roll
keys-picked-new-roll = picked part, new roll
keys-fewer-more-rolls = fewer / more rolls
keys-rotate-rolls = rotate the rolls
keys-all-first-roll = every part on roll 1
keys-name-roll = name the picked part's roll
keys-speed = slower / faster
keys-transpose = transpose
keys-loop = loop start / end
keys-clear-loop = clear the loop
keys-metronome = metronome
keys-count-in = count-in
keys-click-volume = click quieter / louder
keys-parts-view = parts list view
keys-parts-hide = hide or show the parts list
keys-lyrics = lyrics
keys-note-names = note names
keys-repeated-names = repeated note names
keys-auto-fit = keys fit the section
keys-colors = colors by pitch / part
keys-part-lights = part lights
keys-part-timelines = part timelines (whole list)
keys-drums-always = drum lanes always
keys-instrument-names = instrument names translated / original
keys-next-port = next MIDI out / in
keys-list-ports = list the outs / ins
keys-thru = thru
keys-thin = thin for a slow link

## The song list

songs-keys = Type to search  Up/Down choose  Enter play  Esc quit  Ctrl+L language
songs-count = { $shown } of { $total ->
    [one] { $total } song
   *[other] { $total } songs
 }
songs-unplayable = ({ $count } unplayable)
songs-back = Tab back to the song
songs-none-in = No songs yet: put .pmpkg packages in { $folder }, or drop a MIDI or KAR file here
songs-none = No songs yet: drop a MIDI or KAR file here
songs-added = { $package }: { $count ->
    [one] { $count } song
   *[other] { $count } songs
 } in the list
folder-cannot-create = Cannot create { $folder }: { $error }
folder-none = No data folder for packages on this system

## Opening a file dropped on the window

open-cannot-open = Cannot open { $name }: { $error }
open-no-folder = Cannot add { $name }: there is no packages folder on this system
open-no-name = Cannot add { $name }: it has no file name
open-name-taken = Cannot add { $name }: a different package of that name is already in { $folder }; rename one
open-cannot-copy = Cannot add { $name } to { $folder }: { $error }
songs-cannot-play = Cannot play { $name }: { $error }

## The status line

status-press-space = Press Space to play
status-paused = Paused
status-count-in = Count-in { $beat }
tag-speed = Speed { $percent }%
# `signed` carries its sign: +2, -1.
tag-transpose = Transpose { $signed }
tag-loop = Loop { $from }-{ $to }
tag-loop-a = A { $at }
tag-metronome = Metronome
tag-no-count-in = No count-in
tag-click = Click { $percent }%

## The parts and the rolls

parts-one-always = One part is always played
parts-reset-confirm = Click Reset again (or press R) to reset every part
parts-reset = Parts reset
parts-curated = Curated parts
parts-by-channel = Parts by channel
parts-cannot-switch = Cannot switch the parts: { $error }
parts-loose-by-channel = A loose file's parts are already by channel
rolls-count = { $count ->
    [one] One roll
   *[other] { $count } rolls
 }
rolls-no-part = There is no part { $part }
rolls-alone = Part { $part } is alone on its roll already
rolls-nothing-to-rotate = One roll: nothing to rotate
rolls-at-most = { $count } rolls at most
rolls-at-least = One roll at least
rolls-rotated-left = Rolls rotated left
rolls-rotated-right = Rolls rotated right
rolls-all-first = Every part on roll 1
rolls-naming = Naming roll { $roll }: Enter keeps, Esc drops

## What a key or a button just did

notice-click-volume = Click volume { $percent }%
notice-part-lights-on = Part lights on
notice-part-lights-off = Part lights off
notice-part-timelines-on = Part timelines shown
notice-part-timelines-off = Part timelines hidden
notice-drums-always = Drum lanes always shown
notice-drums-with-part = Drum lanes only with a drum part played
notice-loop-a = A at { $at }: press B to close the loop
notice-loop-a-first = Set A first (A), then B
notice-loop-b-after-a = B must come after A
notice-metronome-on = Metronome on
notice-metronome-off = Metronome off
notice-count-in-on = Count-in on
notice-count-in-off = Count-in off
notice-no-lyrics = This song has no lyrics
notice-lyrics-on = Lyrics on
notice-chords-on = Chords over the lyrics on
notice-chords-off = Chords over the lyrics off
notice-no-chords = This song marks no chords
notice-roll-chords = Chords on the rolls: { $value }
notice-beat-lines-on = Beat lines on
notice-beat-lines-off = Beat lines off
notice-last-chord-on = Last chord in the rolls' corner on
notice-last-chord-off = Last chord in the rolls' corner off
notice-lyrics-off = Lyrics off
notice-note-names-on = Note names on
notice-note-names-off = Note names off
notice-repeated-named = Repeated notes named
notice-first-named = Only the first of repeated notes named
notice-fit-section = Keys fit the section being played
notice-fit-song = Keys fit the whole song
notice-colors = Colors { $scheme }
notice-instruments-translated = Instrument names in English
notice-instruments-original = Instrument names in their original English
notice-api-port-busy = Remote play is off: port { $port } is in use

## The language

language-title = Show PianoMachine in
# The first line of the list: follow the system's language, named after the colon.
language-system = System language: { $language }
# Said in the language just chosen, so whoever picked the wrong one can tell at once.
language-chosen = PianoMachine is now in English
list-hint = Up/Down choose   Enter or click pick   Esc close

## The Settings list: the switches used less often, and the views folder

settings-title = Settings
settings-line = { $setting }: { $value }
settings-hint = Enter, Right or click changes   Left or right-click goes back   Esc closes
settings-on = on
settings-off = off
settings-language = Language
settings-instrument-names = Instrument names
settings-instruments-translated = translated
settings-instruments-original = in English
settings-note-names = Note names
settings-repeated-names = Name repeated notes
settings-auto-fit = Keys fit
settings-fit-section = the section played
settings-fit-song = the whole song
settings-colors = Colors
settings-drum-lanes = Drum lanes
settings-drums-always = always
settings-drums-with-part = while a drum part plays
settings-part-lights = Part lights
settings-part-timelines = Part timelines
settings-count-in = Count-in
settings-click-volume = Click volume
settings-percent = { $percent }%
settings-experimental = Experimental
settings-chords = Chords over the lyrics
settings-roll-chords = Chords on the rolls
settings-roll-chords-chart = the song's chart
settings-roll-chords-detected = detected per part
settings-roll-chords-struck = detected per part, where struck
settings-last-chord = Last chord in the rolls' corner
settings-beat-lines = Beat lines on the rolls

## Sound and the SoundFont bank

audio-stopped = The audio device stopped ({ $reason }); press Space to try again
audio-still-lost = Still no sound: { $reason }
audio-back = Sound is back
audio-lost = No sound: { $reason }; Space tries again
bank-none = No SoundFont set
bank-cannot-load = Cannot load SoundFont { $path }: { $error }
bank-bundled-failed = The bundled { $bank } did not load: { $error }
bank-refused = SoundFont refused: { $error }
bank-download-refused = { $bank } refused: { $error }
bank-now-playing = Now playing with { $bank }
bank-bundled-for-now = Playing the bundled { $bank } for now
bank-bundled-advice = Playing the bundled { $bank }; Colombo is recommended: pass --soundfont BANK.sf2 or set PM_SOUNDFONT
bank-next-start = { $bank } is downloaded at the next start; or pass --soundfont BANK.sf2 or set PM_SOUNDFONT
fetch-downloading = Downloading { $bank }, the recommended bank: { $percent }% of { $total } MB
fetch-loading = Loading { $bank }
fetch-failed = Could not download { $bank }: { $reason }

## MIDI out and in

midi-starts-with-audio = MIDI starts with the audio output
midi-no-devices = No MIDI devices: playing on the built-in synthesizer (Shift+O lists every port)
midi-builtin = Playing on the built-in synthesizer
midi-no-inputs = No MIDI input devices (Shift+I lists every port)
midi-in-off = MIDI in off
midi-thru-no-input = Thru on: choose a MIDI input with I
midi-thru-held = Thru on, held back: the input is also the output, which sounds its own keys
midi-thru-on = Thru on: what you play sounds with the song
midi-thru-off = Thru off
midi-thin-no-output = Thin on: choose a MIDI output with O
midi-thin-on = Thin on: fewer messages for a slow link such as Bluetooth
midi-thin-off = Thin off
midi-list-out = Play the song on
midi-list-out-none = Built-in synthesizer
midi-list-in = Light the keys played on
midi-list-in-none = No MIDI input
midi-out-back = MIDI out { $port } is back
midi-in-back = MIDI in { $port } is back
midi-out-connected = MIDI out: { $port }
midi-in-connected = MIDI in: { $port }
midi-out-lost = MIDI out { $port } lost: playing on the built-in synthesizer until it returns
midi-in-lost = MIDI in { $port } lost: keys are not lit until it returns
midi-out-not-found = MIDI out { $port } not found: playing on the built-in synthesizer until it appears
midi-in-not-found = MIDI in { $port } not found: keys are not lit until it appears
midi-out-failed = MIDI out { $port } cannot be opened ({ $reason }): playing on the built-in synthesizer
midi-in-failed = MIDI in { $port } cannot be opened ({ $reason }): keys are not lit
tag-out-builtin = Out: built-in
tag-out = Out: { $port }
tag-out-missing = Out: built-in ({ $port } missing)
tag-in = In: { $port }
tag-in-missing = In: { $port } missing
tag-channels = { $tag } ch { $channels }
tag-thin = Thin
tag-thru = Thru
tag-thru-same = Thru (same device)

## Song views: the list, its questions and what it says

views-default-name = View
views-title = Views of this song
views-update = Save changes to “{ $name }”
views-save = Save as new view
views-import = Import views from…
views-export = Export all views to…
views-folder = Views folder: { $folder }
views-folder-none = Views folder: none yet
views-hint-rename = Type the name   Enter keeps it   Esc cancels
views-hint-delete = Press Delete again (or right-click it) to delete “{ $name }”
views-hint-empty = Enter or click picks   Esc closes
views-hint = Enter or click applies   1–9 apply   F2 renames   Delete or right-click deletes   Esc closes
views-moving-title = { $count ->
    [one] The old views folder has views of { $count } song
   *[other] The old views folder has views of { $count } songs
 }
views-moving-append = Bring them, keeping this folder's views and adding the old ones
views-moving-overwrite = Bring them, replacing this folder's views where they differ
views-moving-leave = Leave them in the old folder
views-moving-hint = { $count ->
    [one] { $count } of them differs from this folder's
   *[other] { $count } of them differ from this folder's
 }
views-import-title = { $count ->
    [one] { $count } song has other views here
   *[other] { $count } songs have other views here
 }
views-import-append = Append: keep the views here and add the imported ones
views-import-overwrite = Overwrite: replace the views here with the imported ones
views-import-cancel = Cancel: import nothing
views-import-hint = { $new ->
    [one] { $new } new song and { $same } the same are imported either way
   *[other] { $new } new songs and { $same } the same are imported either way
 }
views-none-kept = This run keeps no views: PM_VIEWS is set and empty
views-no-hash = This song's file is not known, so it has no views
views-cannot-save = Cannot save the views: { $error }
views-saved-changes = Saved the changes to “{ $name }”
views-saved-new = Saved “{ $name }”: F2 renames it
views-applied = View “{ $name }”
views-applied-missing = { $count ->
    [one] View “{ $name }”: one of its parts is not in this song
   *[other] View “{ $name }”: { $count } of its parts are not in this song
 }
views-delete-confirm = Press Delete again (or right-click it) to delete “{ $name }”
views-deleted = Deleted “{ $name }”
views-folder-now = Views folder: { $folder }
views-exported = { $count ->
    [one] Exported the views of { $count } song to { $folder }
   *[other] Exported the views of { $count } songs to { $folder }
 }
views-cannot-export = Cannot export the views: { $error }
views-nothing-to-import = No views to import in { $folder }
views-cannot-read = Cannot read { $folder }: { $error }
views-left-in-old = The old folder's views stay where they are
views-nothing-imported = Nothing imported
views-imported-appended = { $new ->
    [one] Views: { $new } new song, { $changed } appended to, { $same } the same
   *[other] Views: { $new } new songs, { $changed } appended to, { $same } the same
 }
views-imported-overwritten = { $new ->
    [one] Views: { $new } new song, { $changed } overwritten, { $same } the same
   *[other] Views: { $new } new songs, { $changed } overwritten, { $same } the same
 }
views-not-views = { $count ->
    [one] , { $count } file not views
   *[other] , { $count } files not views
 }
views-cannot-bring = Cannot bring in the views: { $error }
