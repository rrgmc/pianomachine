# What the PianoMachine app says, in US English. See `src/words.rs`.
#
# Plain application language, as KaraokeMachine's catalogs: a sentence or two, consequence first.
# The key caps (Space, Shift+O, Ctrl+L) stay in the messages and in the keys sheet's code, since
# they are what is printed on the keys. Song titles, artists, part names, port names and errors
# from the system are data and arrive as values.
#
# The screen's own labels (the control strip, the parts list, the drum tracks) are in
# `pm-display/i18n/`.

## The keys sheet: its title, its sections, and what each key does

keys-title = Keys
keys-section-playing = Playing
keys-section-parts = Parts
keys-section-lanes = Lanes
keys-section-practice = Practice
keys-section-view = View
keys-section-midi = MIDI
keys-key-space = Space
keys-key-left-right = Left / Right
keys-key-h-or-question = H or ?
keys-key-up-down = Up / Down
keys-play-pause = play / pause
keys-seek = back / ahead 5 s
keys-home = to the start, or to A
keys-back = back to the songs
keys-close-panel = end Arrange, or close the panel at the right
keys-sheet = this sheet
keys-color-guide = the color guide
keys-language = language
keys-settings = settings
keys-packages-folder = the packages folder
keys-admin-page = the page in a browser
keys-play-part = a part on or off its lane
keys-mute-part = mute a part
keys-solo-part = solo a part
keys-pick-part = pick a part
keys-play-picked = the part picked on or off its lane
keys-mute-solo-picked = mute / solo the part picked
keys-unmute-all = unmute every part
keys-unsolo-all = unsolo every part
keys-reset-parts = reset the parts
keys-grouping = curated / by channel
keys-chord-part = the picked part as the chord part, or back to auto
keys-views = the song's views
keys-next-lane = part to the next lane
keys-new-lane = part to a new lane
keys-picked-next-lane = picked part, next lane
keys-picked-new-lane = picked part, new lane
keys-name-lane = name the picked part's lane
keys-clear-lanes = every part off its lane
keys-speed = slower / faster
keys-transpose = transpose
keys-loop = loop start / end, on the beat
keys-loop-exact = loop start / end, exactly here
keys-clear-loop = clear the loop
keys-metronome = metronome
keys-count-in = count-in
keys-click-volume = click quieter / louder
keys-every = All parts on / off
keys-panels = the Lanes, Parts, Practice, View and Settings panels
keys-lanes-panel = open or close the Lanes panel
keys-clear-stage = hide or restore panels and All parts
keys-lyrics = lyrics
keys-note-names = note names
keys-repeated-names = repeated note names
keys-every-grid = all parts as a grid
keys-grid-drums = drums in the grid as a box / pads
keys-auto-fit = keys fit the section
keys-colors = colors by pitch / part / octave
keys-soft-colors = softer note colors
keys-part-timelines = part timelines under the names
keys-parts-band = the parts band over the Stage
keys-drums-always = drum pads always
keys-instrument-names = instrument names translated / original
keys-next-port = next MIDI out / in
keys-list-ports = list the outs / ins
keys-thru = thru
keys-thin = thin for a slow link
keys-wait = wait for me: the song waits for your notes
keys-midi-level = the song quieter / louder on the device

## The song list

songs-keys = Type to search  Arrows choose  Enter play  Ctrl+O open a file  Ctrl+Shift+O a folder  Ctrl+I install packages  Ctrl+D star  Ctrl+Left/Right filter  Ctrl+Up/Down language of the songs  Esc quit  Ctrl+L language
songs-count = { $shown } of { $total ->
    [one] { $total } song
   *[other] { $total } songs
 }
songs-unplayable = ({ $count } unplayable)
songs-back = Tab back to the song
songs-none-computer = No songs yet: click Install, or drop a .pmpkg package or a MIDI or KAR file here
songs-none = No songs yet: drop a MIDI or KAR file here
songs-subtitle = { $songs ->
    [one] { $songs } song
   *[other] { $songs } songs
 } in { $packages ->
    [one] { $packages } package
   *[other] { $packages } packages
 }
# The same, with the loose files of a folder among them.
songs-subtitle-folder = { $songs ->
    [one] { $songs } song
   *[other] { $songs } songs
 } in a folder
songs-subtitle-both = { $songs ->
    [one] { $songs } song
   *[other] { $songs } songs
 } in { $packages ->
    [one] { $packages } package
   *[other] { $packages } packages
 } and a folder
songs-none-files = No songs yet: copy .pmpkg packages into the PianoMachine folder in the Files app
songs-none-install = No songs yet: tap Install, or open a .pmpkg package from Downloads
songs-none-tv = No songs yet: send them from a phone or a computer, at the address From a phone shows
songs-no-match = No song matches.
songs-no-recent = The songs you open show here.
songs-no-favorites = Star a song to find it here.

## The list the song list's Packages chip opens, when the packages are one chip

song-packages-title = Show the songs of

## The song list's language chip and its list

song-language-chip = Language: { $language }
song-language-chip-any = Language: any
song-language-title = Show the songs in
song-language-any = Every language
song-language-count = { $language } ({ $count })
song-language-en = English
song-language-pt = Portuguese
song-language-es = Spanish
song-language-fr = French
song-language-de = German
song-language-it = Italian
song-language-nl = Dutch
song-language-sv = Swedish
song-language-no = Norwegian
song-language-da = Danish
song-language-fi = Finnish
song-language-pl = Polish
song-language-cs = Czech
song-language-hu = Hungarian
song-language-ro = Romanian
song-language-ru = Russian
song-language-uk = Ukrainian
song-language-el = Greek
song-language-tr = Turkish
song-language-he = Hebrew
song-language-ar = Arabic
song-language-hi = Hindi
song-language-ja = Japanese
song-language-ko = Korean
song-language-zh = Chinese
song-language-id = Indonesian
song-language-la = Latin
songs-added = { $package }: { $count ->
    [one] { $count } song
   *[other] { $count } songs
 } in the list
songs-samples-removed = The sample songs were removed
songs-samples-not-removed = The sample songs could not be removed: { $error }
folder-cannot-create = Cannot create { $folder }: { $error }
folder-none = No data folder for packages on this system

## Opening a file dropped on the window

open-cannot-open = Cannot open { $name }: { $error }
open-no-folder = Cannot add { $name }: there is no packages folder on this system
open-name-taken = Cannot add { $name }: { $folder } already holds 32 files of other packages under its name
open-cannot-copy = Cannot add { $name } to { $folder }: { $error }

## A song library chosen on the admin page: why it was not
library-not-an-address = { $address } is not an address.
library-unreachable = The song library at { $address } is not answering.
library-not-a-library = { $address } is not a song library.
library-not-the-one = Another song library answers at { $address }.
library-password-needed = The song library wants its read password.
library-wrong-password = That is not the song library's read password.
library-too-many-tries = Too many wrong passwords. Wait a minute and try again.
library-failed = The song library could not be used: { $error }
library-failed-no-folder = This device has no folder to keep a song library's songs in.

## The song library chosen on the screen: Settings' Song library list

library-list-title = Song library
# The first line, with no library in use.
library-list-none = No song library
# The first line, with a library in use: it stops using it.
library-list-leave = Stop using { $name }
# Over the libraries found on the home network: a heading, while none is found yet and once some are.
library-list-looking = Looking on the home network…
library-list-found = On the home network
# A library found on the home network: its name and its address.
library-list-library = { $name } · { $address }
# A library with a read password, which is chosen on the admin page instead.
library-list-locked = { $name } · read password
library-list-asking = Asking { $name }…
library-list-on-the-page = { $name } has a read password: choose it on the admin page, from a phone or a computer, where the password is typed
library-list-hint = A computer running the song library keeps packages for every device · Enter chooses · Esc closes
library-list-hint-touch = A computer running the song library keeps packages for every device
# Said once a library is chosen on the screen, or left.
notice-library-chosen = Using the song library { $name }: its songs are being copied
notice-library-left = Stopped using the song library { $name }
folder-cannot-open = Cannot open { $folder }: { $error }
# F11 with Playing from outside off: there is no page to open.
api-page-off = No page to open: Playing from outside is off
api-page-cannot-open = Cannot open { $address }: { $error }
songs-cannot-play = Cannot play { $name }: { $error }
open-not-song = Cannot open { $name }: not a package or a song

## A file picked from the song list, scored before it is opened

pick-play = Playing along: { $score } of 10
pick-sing = Singing along: { $score } of 10
pick-sing-none = Singing along: no words
pick-open = Open it
pick-another = Choose another file

## The folder of loose files

song-folder-title = Songs from a folder
song-folder-choose = Choose a folder…
song-folder-close = Close the folder
song-folder-opened = { $folder }: { $count ->
    [one] { $count } song
   *[other] { $count } songs
}
song-folder-empty = No MIDI or KAR file in { $folder }
songs-no-folder = No folder is open: choose one with Folder.

## The status line

status-count-in = Count-in { $beat }
notice-try-again = Try again

## The parts and the lanes

parts-reset-confirm = Click Reset again (or press R) to reset every part
parts-reset-confirm-touch = Tap Reset again to reset every part
lanes-remove-confirm = Click Remove lane again to remove lane { $letter } and its settings
lanes-remove-confirm-touch = Tap Remove lane again to remove lane { $letter } and its settings
parts-reset = Parts reset
parts-curated = Curated parts
parts-by-channel = Parts by channel
parts-cannot-switch = Cannot switch the parts: { $error }
parts-loose-by-channel = A loose file's parts are already by channel
lanes-no-part = There is no part { $part }
lanes-alone = Part { $part } is alone on its lane already
lanes-at-most = { $count } lanes at most
lanes-arrange-two = Arrange needs two lanes shown
lanes-naming = Naming lane { $lane }: Enter keeps, Esc drops
lanes-naming-touch = Naming lane { $lane }: Return or a tap away keeps it

## What a key or a button just did

notice-click-volume = Click volume { $percent }%
notice-screen-on-never = The screen sleeps as the device is set to
notice-screen-on-playing = The screen stays on while a song plays
notice-screen-on-always = The screen stays on
notice-part-timelines-on = Part timelines shown
notice-part-timelines-off = Part timelines hidden
notice-drums-always = Drum pads always shown
notice-drums-with-part = Drum pads only under the all-parts grid
notice-loop-a = A at { $at }: press B to close the loop
notice-loop-a-touch = A at { $at }: End here closes the loop
notice-loop-a-first = Set A first (A), then B
notice-loop-b-after-a = B must come after A
notice-metronome-on = Metronome on
notice-metronome-off = Metronome off
notice-count-in-on = Count-in on
notice-count-in-off = Count-in off
notice-wait-on = Waiting for you on lane { $lane }
notice-wait-off = Not waiting
notice-wait-needs-input = Waiting for you needs a MIDI input
notice-wait-no-lane = Waiting for you: no lane of notes to wait on
notice-wait-octaves-exact = Waiting for each note in its own octave
notice-wait-octaves-near = Waiting for each note in its octave, or one above or below
notice-wait-octaves-any = Waiting for each note in any octave
notice-wait-chord-quick = A chord's keys may come a second apart
notice-wait-chord-steady = A chord's keys may come two seconds apart
notice-wait-chord-slow = A chord's keys may come three seconds apart
notice-wait-doubles-all = Every key of a chord is needed
notice-wait-doubles-no-bass = A chord's doubled bass may be left out
notice-wait-doubles-one = One key of each note of a chord is enough
notice-wait-lane = The song waits on lane { $lane }
notice-wait-on-both = Waiting for both hands, on lanes { $lane } and { $second }
notice-wait-lanes = The song waits on lanes { $lane } and { $second }
notice-wait-one-hand = Waiting for one hand, on lane { $lane }
notice-wait-input-lost = The MIDI input is gone: paused where the song waited
notice-no-lyrics = This song has no lyrics
notice-lyrics-on = Lyrics on
notice-lyrics-two-lines-on = Two-line lyrics on
notice-lyrics-two-lines-off = One-line lyrics
notice-lyrics-top = Lyrics at the top
notice-lyrics-bottom = Lyrics at the bottom
notice-sheet-size-small = Chord sheet letters small
notice-sheet-size-medium = Chord sheet letters medium
notice-sheet-size-large = Chord sheet letters large
notice-chords-on = Chords over the lyrics on
notice-chords-off = Chords over the lyrics off
notice-no-chords = This song marks no chords
notice-chords-part = Chords over the lyrics from the chord part
notice-no-chord-part = No part of this song plays chords
notice-chord-part = Chord part: { $part }
notice-roll-chords = Chords on the lanes: { $value }
notice-beat-lines-on = Beat lines on
notice-beat-lines-off = Beat lines off
notice-hit-line-on = Hit line on: play as notes cross it
notice-hit-line-off = Hit line off: play as notes reach the keys
notice-staff-line-quarter = Staff play line a quarter of the way in
notice-staff-line-third = Staff play line a third of the way in
notice-staff-line-half = Staff play line half way in
notice-every-grid-on = All parts: a box per kind of instrument
notice-grid-speed-on = Boxes and rows fall as fast as one lane
notice-grid-speed-off = Boxes and rows show the whole lookahead
notice-grid-drums-on = Drums in the grid: a box with the hits falling
notice-grid-drums-off = Drums in the grid: a row of pads
notice-seek-timeline-on = Timeline shown under the seek bar
notice-seek-timeline-off = Timeline hidden under the seek bar
notice-parts-band-on = Parts band shown over the Stage
notice-parts-band-off = Parts band hidden
notice-every-grid-off = All parts: one lane
notice-last-chord-on = Last chord in the lanes' corner on
notice-last-chord-off = Last chord in the lanes' corner off
notice-played-chord-on = The chord you play named above the keys
notice-played-chord-off = The chord you play not named
notice-chord-split = Left hand below { $key }
notice-input-keyboard-on = Your own keyboard across the foot of the screen
notice-input-keyboard-off = Your own keyboard not shown
notice-input-size = Your keyboard: { $size }
midi-keyboard-size = { $keys } keys, { $first } to { $last }
notice-note-timing = Note timing { $ms } ms
notice-lyrics-off = Lyrics off
notice-note-names-on = Note names on
notice-note-names-off = Note names off
notice-repeated-named = Repeated notes named
notice-first-named = Only the first of repeated notes named
notice-fit-section = Keys fit the section being played
notice-fit-song = Keys fit the whole song
notice-colors = Colors { $scheme }
notice-soft-colors-on = Softer colors on
notice-soft-colors-off = Softer colors off
notice-note-strength-on = Note strength on
notice-note-strength-off = Note strength off
notice-dim-sounding-on = Sounding notes darkened
notice-dim-sounding-off = Sounding notes at full color
notice-bends-on = Bends shown
notice-bends-off = Bends hidden
notice-bend-join-on = Bent notes joined
notice-bend-join-off = Bent notes with an arrow
notice-chord-note-colors-on = Chord keys in note colors
notice-chord-note-colors-off = Chord keys in blue
notice-neck-names-on = Note names on the neck
notice-neck-names-off = No note names on the neck
notice-staff-names-on = Note names on the staff
notice-staff-names-off = No note names on the staff
notice-staff-durations-on = Note values on the staff
notice-staff-durations-off = Note lengths as lines on the staff
notice-staff-note-colors-on = Staff notes in note colors
notice-staff-note-colors-off = Staff notes in blue
notice-chord-bass-on = Chord bass keys shown
notice-chord-bass-off = Chord bass keys hidden
notice-chord-name-colors-on = Chord names in root colors
notice-chord-name-colors-off = Chord names in blue
notice-instruments-translated = Instrument names in English
notice-instruments-original = Instrument names in their original English
notice-api-port-busy = Playing from outside is off: port { $port } is in use
notice-api-this-device = Playing from outside: this device, at port { $port }
notice-api-home-network = Playing from outside: the home network, at { $address }
notice-api-off = Playing from outside is off
# The page set a password of the person's own, which the home network is asked for from now on.
notice-api-password = The page's password is now your own
# The address card made a new code, which every browser and remote is asked for again.
notice-api-new-code = A new code: every browser and remote asks for it again
# A MIDI or KAR file sent from another device, opened.
api-song-opened = Opened { $file }

## The card that says how to reach the app from the home network

api-card-title = Open PianoMachine from a phone or a computer
# The code the page asks for, in two groups of three digits.
api-card-code = Code: { $code }
# In place of the code while the person's own password, chosen on the page, is asked for; never shown.
api-card-password = Password: your own, chosen on the page
# The card's one line to pick: drops the code, or the person's password, for a new code.
api-card-new-code = New code
api-card-hint = On the same network, open the address, or scan a code with a phone's camera; the page asks for the code once. Down, then Enter: a new code
# Under the card's two QR codes: the page's, then the one that makes the app on a phone a remote.
api-card-for-browser = The page, for a browser
api-card-for-app = PianoMachine on a phone or a tablet, as a remote

## Another app's remote: typing where it is, and what the remote says

remote-connect-title = Control another PianoMachine
# The address being typed, as the other app's address card shows it.
remote-connect-address = Address: { $address }
# The code being typed: the six digits on the other app's address card, or the password chosen on its page.
remote-connect-code = Code: { $code }
remote-connect-go = Connect
remote-connect-cancel = Cancel
remote-connect-hint = Type the address and the code the other app's From a phone button shows · Enter connects · Esc closes
remote-connect-hint-touch = Type the address and the code the other app's From a phone button shows
remote-connect-no-address = Type the other app's address, such as 192.168.1.5:7370
remote-connect-code-short = The code is the six digits on its card, or the password chosen on its page
# Over the apps found on the home network: a heading, while none is found yet and once some are.
remote-connect-looking = Looking on the home network…
remote-connect-found = On the home network
# An app found on the home network: its device's name and its address.
remote-connect-app = { $name } · { $address }
# Said after an app found is picked whose code this device does not know yet.
remote-connect-type-code = Type the code { $name }'s From a phone button shows
remote-connect-hint-found = Pick an app found, or type an address and its code · Enter connects · Esc closes
remote-connect-hint-found-touch = Pick an app found, or type an address and its code
remote-connecting = Connecting to { $address }…
# Why the other app cannot be reached, said while the remote tries again by itself.
remote-trying-again = { $why } Trying again…
remote-away = PianoMachine at { $address } does not answer.
remote-late = PianoMachine at { $address } took too long to answer.
remote-wrong-code = PianoMachine at { $address } refused the code.
remote-too-many-tries = Too many wrong codes: wait a minute.
remote-no-song = No song is open.
remote-local-only = That works only on the app's own device.
# The app refused a command with an error this build does not know: its code.
remote-refused = The app refused it ({ $code }).
remote-retry = Try again
remote-leave = Leave
# Under the other app's name on its song list: its address, then how many songs it has
# (songs-subtitle's words).
remote-songs-subtitle = { $address } · { $library }
remote-songs-loading = Asking for the songs…
remote-songs-none = No songs yet on that PianoMachine: send them from its own screen, or from its page.
remote-songs-keys = Type to search  Arrows choose  Enter open  Ctrl+D star  Ctrl+Left/Right filter  Ctrl+Up/Down language of the songs  Esc leave
remote-reset-confirm = Click Reset again to reset every part

## The language

language-title = Show PianoMachine in
# The first line of the list: follow the system's language, named after the colon.
language-system = System language: { $language }
# Said in the language just chosen, so whoever picked the wrong one can tell at once.
language-chosen = PianoMachine is now in English
list-hint = Up/Down choose   Enter or click pick   Esc close
list-hint-touch = Tap to pick   Tap away to close

## A newer release, offered over the song list, and Check now's answers

update-title = PianoMachine { $version } is out (you have { $current })
# The first line when the release has a download for this system.
update-download = Download it
# The first line when it has none: the release's page lists every download.
update-open-page = Open the release page
update-skip = Skip this version
update-later = Later
update-latest = PianoMachine { $version } is the latest version
update-failed = Could not check for a newer version
# Found by Check now while a song is open: the offer waits on the song list.
update-found-elsewhere = PianoMachine { $version } is out: the song list offers it
update-open-failed = Could not open { $address }
# Under the Settings panel's Check now.
update-version = This is version { $version }
update-version-checking = This is version { $version }; checking…

## What the chords on the lanes are, in the notice that says it

settings-off = off
settings-roll-chords-chart = the song's chart
settings-roll-chords-part = the chord part
settings-chord-part-auto = Auto: { $part }
settings-chord-part-none = None found
settings-roll-chords-detected = detected per part
settings-roll-chords-struck = detected per part, where struck

## Sound and the sound bank

audio-stopped = The audio device stopped ({ $reason }); press Space to try again
audio-stopped-touch = The audio device stopped ({ $reason }); Play tries again
audio-still-lost = Still no sound: { $reason }
audio-back = Sound is back
audio-lost = No sound: { $reason }
bank-none = No sound bank chosen
bank-cannot-load = Cannot load the sound bank { $path }: { $error }
bank-bundled-failed = The bundled { $bank } did not load: { $error }
bank-refused = The sound bank was refused: { $error }
bank-download-refused = { $bank } refused: { $error }
bank-now-playing = Now playing with { $bank }
bank-bundled-for-now = Playing the bundled { $bank } for now
bank-bundled-advice = Playing the bundled { $bank }; Colombo sounds better
bank-next-start = { $bank } will be downloaded the next time the app starts
bank-offer-line = { $bank }, { $size } MB
bank-loading = Loading { $bank }…
# The question at the first start, over the song list, and its two answers. The question wraps on a
# phone; an answer has one line.
bank-question = Download the { $bank } sound bank ({ $size } MB)? It sounds better than the one that comes with the app.
bank-question-download = Download
bank-question-not-now = Not now
# Said after Not now.
bank-question-later = Download it later under Sound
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
midi-level = MIDI level { $percent }%: the song's parts sent that loud to the device
midi-level-no-output = MIDI level { $percent }%: choose a MIDI output with O
midi-list-out = Play the song on
midi-list-out-none = Built-in synthesizer
midi-list-out-also = … and light the keys played on it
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
tag-midi-level = Level { $percent }%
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
views-hint-rename = Type the name   Enter keeps it   Esc cancels
views-hint-delete = Press Delete again (or right-click it) to delete “{ $name }”
views-hint-empty = Enter or click picks   Esc closes
views-hint-empty-touch = Tap picks   Tap away closes
views-hint = Enter or click applies   1–9 apply   F2 renames   Delete or right-click deletes   Esc closes
views-hint-touch = Tap applies a view   Tap away closes
views-hint-tv = A view picked is put back   Views are made and changed from a phone or a computer
views-hint-empty-tv = No saved views yet: they are made from a phone or a computer, with From a phone on the song list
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
views-none-kept = Song views are turned off for this run
views-no-hash = This song's file is not known, so it has no views
views-cannot-save = Cannot save the views: { $error }
views-saved-changes = Saved the changes to “{ $name }”
views-saved-new = Saved “{ $name }”: F2 renames it
views-saved-new-touch = Saved “{ $name }”
views-applied = View “{ $name }”
views-applied-missing = { $count ->
    [one] View “{ $name }”: one of its parts is not in this song
   *[other] View “{ $name }”: { $count } of its parts are not in this song
 }
views-delete-confirm = Press Delete again (or right-click it) to delete “{ $name }”
views-deleted = Deleted “{ $name }”
views-renamed = Renamed the view “{ $name }”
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
views-share = Show these views as a QR code…
views-share-showing = Views of “{ $title }”: { $count ->
    [one] { $count } view
   *[other] { $count } views
 }
views-share-too-large = These views are too many for one QR code
views-received = { $count ->
    [one] Received { $count } view of “{ $title }”
   *[other] Received { $count } views of “{ $title }”
 }
views-received-same = This device has these views of “{ $title }” already
views-received-kept = { $count ->
    [one] Kept { $count } view of a song not on this device: it shows once the song is here
   *[other] Kept { $count } views of a song not on this device: they show once the song is here
 }

favorites-first-folder = Favorites
favorites-title = Favorites folders
favorites-new-folder = New folder…
favorites-hint = Enter or click puts the song in or takes it out   Esc closes
favorites-hint-touch = Tap puts the song in or takes it out   Tap away closes
favorites-hint-naming = Type the name   Enter keeps it   Esc cancels
favorites-hint-naming-touch = Type the name   Return or a tap away keeps it
favorites-hint-delete = Delete once more to delete “{ $name }”: its songs only leave it
favorites-added = Put in “{ $name }”
favorites-removed = Taken out of “{ $name }”
favorites-deleted = Deleted the folder “{ $name }”
favorites-last-folder = The last folder cannot be deleted
favorites-made = Made the folder “{ $name }”
favorites-renamed = Renamed the folder “{ $name }”
favorites-exported = { $folders ->
    [one] { $folders } folder
   *[other] { $folders } folders
 } ({ $songs ->
    [one] { $songs } song
   *[other] { $songs } songs
 }) exported to { $file }
favorites-cannot-export = Cannot export the favorites: { $error }
favorites-cannot-read = Cannot read { $file }: { $error }
favorites-not-ours = { $file } is not a PianoMachine favorites file
favorites-damaged = { $file } is damaged: nothing imported
favorites-nothing-imported = Nothing new to import: every folder and song is here already
favorites-imported = Imported { $folders ->
    [one] { $folders } new folder
   *[other] { $folders } new folders
 } and { $songs ->
    [one] { $songs } song
   *[other] { $songs } songs
 }, adding to yours
favorites-share-showing = “{ $name }”: { $songs ->
    [one] { $songs } song
   *[other] { $songs } songs
 }
favorites-share-left-out = Scan it with an iPad's or an iPhone's Camera app. { $count ->
    [one] { $count } song is left out: no other device can find it
   *[other] { $count } songs are left out: no other device can find them
 }
favorites-share-empty = “{ $name }” has no song another device could find
favorites-share-too-large = “{ $name }” has too many songs for one QR code: about 350 fit
favorites-receive-title = Add the { $songs ->
    [one] { $songs } song
   *[other] { $songs } songs
} of “{ $name }” to which folder?
favorites-receive-new = A new folder, “{ $name }”
favorites-receive-hint = Enter or click adds them there   Esc adds nothing
favorites-receive-hint-touch = Tap adds them there   Tap away adds nothing
favorites-received = Added { $songs ->
    [one] { $songs } song
   *[other] { $songs } songs
 } to “{ $name }”
favorites-received-nothing = “{ $name }” already has every song of that QR code
favorites-imported-nothing-into = “{ $name }” already has every song of that file
favorites-no-folder = That favorites folder is not here any more
folder-title = Folder “{ $name }”
folder-share = Show as a QR code
folder-scan = Scan a QR code into this folder…
folder-export = Export this folder to a file…
folder-import = Import a file into this folder…
folder-rename = Rename
folder-delete = Delete
folder-export-all = Export all folders to a file…
folder-import-all = Import folders from a file…
folder-hint = Enter or click chooses   F2 renames   Delete deletes   Esc closes
folder-hint-touch = Tap chooses   Tap away closes
favorites-received-missing = { $count ->
    [one] , and { $count } is not on this device
   *[other] , and { $count } are not on this device
 }
favorites-received-none-here = None of the songs of that QR code is on this device
share-done = Done
share-scan-hint = On an iPad or an iPhone, scan it with the Camera app and tap its link
share-damaged = That QR code could not be read whole: nothing was added
# The address card's second code, opened: the app to control at the address.

# Reading a code off the computer's camera, from the favorites list and the Views list.
scan-open = Scan a QR code with the camera…
scan-title = Scan a QR code
scan-cancel = Cancel
scan-hint = Hold the other device's code up to the camera
scan-hint-waiting = Waiting for permission to use the camera
scan-hint-not-ours = That code is not a PianoMachine code
scan-hint-unreadable = That code does not read whole: from a later PianoMachine?
scan-no-camera = No camera was found
scan-camera-failed = The camera cannot be opened: { $error }
scan-refused = PianoMachine may not use the camera: allow it in the system's privacy settings
