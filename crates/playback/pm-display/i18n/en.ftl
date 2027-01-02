# What PianoMachine's screen says, in US English. See `src/words.rs`.
#
# Plain application language, as KaraokeMachine's catalogs: a word for a control rather than an
# explanation of it. The key caps (H, Esc, Left/Right) stay in the messages, since they are what is
# printed on the keys. Song titles, artists and part names are data, never translated.

## The frame: the title row and the bottom bar

# Back to the song list.
frame-songs = Songs
frame-parts = Parts
frame-lanes = Lanes
frame-every = All parts
frame-band = Parts band
frame-practice = Practice
frame-view = View
frame-settings = Settings
frame-views = Views
frame-speed = { $percent }%
frame-loop = Loop
# The loop's start set, its end not yet.
frame-loop-from = Loop { $from }-
frame-loop-span = Loop { $from }-{ $to }

## The parts list

# The heading when the list scrolls: which parts are in view.
# Reset, waiting for a second click to confirm it.

## A lane too narrow, longest first: the first that fits is drawn

screen-too-narrow-long = Too narrow: widen the window
screen-too-narrow-short = Too narrow
screen-no-chords-long = No chords: its parts play single notes
screen-no-chords-short = No chords

## The lane of its own that Show every part adds, left of the others

screen-every-lane = Every part

## Arrange, on the Stage: the bar across its top while the lanes are arranged

screen-arrange-hint = Drag a lane onto another's edge, or onto its middle to swap the two
screen-arrange-shapes = Shapes
screen-arrange-done = Done

## The name over each box of the grid that shows every part, by kind of instrument

screen-grid-keys = Keys
screen-grid-mallets = Mallets
screen-grid-guitar = Guitars
screen-grid-bass = Bass
screen-grid-strings = Strings
screen-grid-voice = Voices
screen-grid-brass = Brass
screen-grid-winds = Winds
screen-grid-synth = Synths
screen-grid-drums = Drums
screen-grid-effects = Effects

## The color schemes: a button's label, and the name a notice says

scheme-pitch-label = Pitch
scheme-part-label = Part
scheme-octave-label = Octave
scheme-pitch-name = by pitch class
scheme-part-name = by part
scheme-octave-name = by octave

## The drum tracks, and their finer sounds when the drums are alone

drum-hi-hat = Hi-hat
drum-pedal-hat = Pedal hat
drum-open-hat = Open hat
drum-side-stick = Side stick
drum-snare = Snare
drum-clap = Clap
drum-kick = Kick
drum-high-tom = High tom
drum-mid-tom = Mid tom
drum-floor-tom = Floor tom
drum-toms = Toms
drum-crash = Crash
drum-ride = Ride
drum-cymbals = Cymbals
drum-other = Other

## The keys sheet's footer

help-more = (more)
help-footer = H or Esc: close
help-footer-pages = Page { $page } of { $pages }    Left/Right or a click: more    H or Esc: close
help-colors-title = Note colors
help-colors-in-use = in use
help-colors-pitch = Each key its own color in every octave, a sharp darker than the key below
help-colors-part = By kind of instrument; a second part of one kind takes its next shade
help-colors-octave = Each octave its own color, from its dark C to its light B
help-colors-chords = Chords, on the lanes and over the lyrics
help-colors-footer = A click or Esc: close

## The song browser

browser-search-hint = Type to search
browser-unplayable = Unplayable
browser-unplayable-why = Unplayable: { $problem }
browser-back = Back to the song
browser-open-file = Open a file
browser-folders = Folder
browser-install = Install
browser-samples = Add sample songs
browser-page = From a phone
browser-remote = Remote
browser-leave = Leave
browser-all = All
browser-recent = Recent
browser-packages = Packages
browser-favorites = Favorites
browser-column-title = Title
browser-column-artist = Artist
browser-column-play = Play
browser-column-sing = Sing
browser-column-chords = Chords
browser-column-length = Length
browser-column-parts = Parts
# How well a song suits playing along, and its words singing along, each out of 10.
browser-score-play = Play { $play }
browser-score-sing = Sing { $sing }
browser-score-both = Play { $play } · Sing { $sing }
# How good a chord sheet of the song would be, out of 10.
browser-score-chords = Chords { $chords }
browser-parts = { $count ->
    [one] { $count } part
   *[other] { $count } parts
}

## Fonts

font-ttf-failed = No fonts: SDL_ttf failed: { $error }
font-none = No system font found, so the text is drawn in a plain font

## The side panels: Practice, View and Settings.
panel-speed = Speed
panel-speed-hint = Slower to learn it
panel-transpose = Transpose
panel-transpose-hint = In semitones
panel-wait = Wait for me
panel-wait-hint = Stops at each note of the wait lane until you play it
panel-wait-no-input = Needs a MIDI input
panel-wait-octaves = Octaves
panel-wait-octaves-hint = Where a note may be played for the song to go on
panel-wait-octaves-exact = Its own
panel-wait-octaves-near = ±1 octave
panel-wait-octaves-any = Any
panel-wait-lane = Wait on
panel-wait-lane-hint = The lane whose notes the song waits for
panel-wait-both = Both hands
panel-wait-both-hint = Waits on two lanes, one for each hand
panel-wait-second = And on
panel-wait-second-hint = The other hand's lane
panel-wait-chord = Chord time
panel-wait-chord-hint = How long you have between the keys of one chord
panel-wait-chord-quick = 1 s
panel-wait-chord-steady = 2 s
panel-wait-chord-slow = 3 s
panel-wait-doubles = Doubled notes
panel-wait-doubles-hint = Which keys a note needs when a chord has it in more than one octave
panel-wait-doubles-all = All
panel-wait-doubles-no-bass = No bass
panel-wait-doubles-one = One
panel-metronome = Metronome
panel-count-in = Count-in
panel-count-in-hint = A bar of clicks before playing
panel-click-volume = Click volume
panel-loop = Loop
panel-loop-none = Repeat part of the song
panel-loop-from = From { $from }, waiting for the end
panel-loop-span = { $from } to { $to }
panel-loop-start = Start here
panel-loop-end = End here
panel-loop-clear = Clear

# The View panel's sections: each heading's name, and what it holds under it.
panel-section-lyrics = Lyrics
panel-section-lyrics-hint = The words, and the chords over them
panel-section-notes = Falling notes
panel-section-notes-hint = Names, colors, and how they are drawn
panel-section-chords = Chords
panel-section-chords-hint = Named on the lanes, and as you play them
panel-section-keyboard = Keyboard
panel-section-keyboard-hint = The keys the notes fall onto
panel-section-lanes = Lanes and grid
panel-section-lanes-hint = Guide lines, the grid of parts, the drum pads
panel-lyrics = Show the lyrics
panel-lyrics-position = Lyrics position
panel-lyrics-top = Top
panel-lyrics-bottom = Bottom
panel-lyrics-two-lines = Two lines above the notes
panel-lyrics-two-lines-hint = One above the other, not side by side
panel-sheet-size = Chord sheet letters
panel-sheet-size-hint = Large ones shrink where a song's lines would not fit
panel-sheet-size-small = Small
panel-sheet-size-medium = Medium
panel-sheet-size-large = Large
panel-chords = Chords over the lyrics
panel-chords-hint = From the song's chart, or its chord part
panel-chords-off = Off
panel-chords-chart = Chart
panel-chords-part = Chord part
panel-note-names = Note names
panel-note-names-hint = Written on each falling note
panel-repeated-names = Name repeated notes
panel-repeated-names-hint = Not only the first of a run on one key
panel-auto-fit = Fit to what is playing
panel-auto-fit-hint = Only the keys of the section playing
panel-colors = Color by
panel-soft-colors = Softer colors
panel-soft-colors-hint = Every note color at 45% brightness
panel-note-strength = Note strength
panel-note-strength-hint = Strong ones marked, soft ones lighter
panel-dim-sounding = Darken struck notes
panel-dim-sounding-hint = So the notes still to play stand out
panel-bends = Show bends
panel-bends-hint = The key a note bends to gets a note of its own, with an arrow
panel-bend-join = Join bent notes
panel-bend-join-hint = A bend to the next key is one box, cut corner to corner
panel-color-guide = Color guide
panel-color-guide-hint = What every note color means
panel-color-guide-open = Show
panel-chord-note-colors = Chord keys in note colors
panel-chord-note-colors-hint = As the notes are colored, rather than blue
panel-staff-note-colors = Staff notes in note colors
panel-staff-note-colors-hint = On a staff chord lane, rather than blue
panel-neck-names = Note names on the neck
panel-neck-names-hint = On a guitar or ukulele lane's dots
panel-staff-names = Note names on the staff
panel-staff-names-hint = Beside a staff lane's noteheads
panel-chord-bass = Slash chord bass
panel-chord-bass-hint = Its bass key, on a lane of chords
panel-chord-name-colors = Chord names in root colors
panel-chord-name-colors-hint = On a lane of chord names, rather than blue
panel-drum-tracks = Drum pads always
panel-drum-tracks-hint = Across the foot, not only under the grid
panel-beat-lines = Beat lines
panel-beat-lines-hint = A line at every beat, and every bar
panel-hit-line = Hit line
panel-hit-line-hint = Play as notes cross a line above the keys
panel-staff-durations = Note values on the staff
panel-staff-durations-hint = A staff lane's notes as half, quarter, eighth… notes, not lines
panel-staff-line = Staff play line
panel-staff-line-hint = How far into a staff lane notes are played
panel-staff-line-quarter = 25%
panel-staff-line-third = 33%
panel-staff-line-half = 50%
panel-every-grid = All parts as a grid
panel-grid-speed = Grid at full speed
panel-grid-speed-hint = As fast as on one lane
panel-grid-drums = Drums in the grid
panel-grid-drums-hint = A box with the hits falling
panel-seek-timeline = Timeline under the seek bar
panel-seek-timeline-hint = The parts on the lanes, charted
panel-part-timelines = Part timelines
panel-part-timelines-hint = When each part plays, charted under its name in the Parts panel
panel-by-channel = Parts by channel
panel-by-channel-hint = One part per MIDI channel, as the file has them
panel-every-grid-hint = A box per kind of instrument
panel-roll-chords = Chords on the lanes
panel-roll-chords-hint = From the song's chart, or found in its notes
panel-roll-chords-off = Off
panel-roll-chords-chart = Chart
panel-roll-chords-part = Chord part
panel-roll-chords-detected = Detected
panel-roll-chords-struck = Struck
panel-last-chord = Last chord in the corner
panel-last-chord-hint = The chord that last reached the keys
panel-played-chord = Name the chord you play
panel-played-chord-hint = Held on your MIDI instrument
panel-chord-split = Left hand below
panel-chord-split-hint = Keys under this one make the left-hand chord
panel-input-keyboard = Show your keyboard
panel-input-keyboard-hint = Every key your instrument has
panel-input-size = Your keyboard's size
panel-input-size-hint = How many keys it has, and where they start

# The Settings panel's sections.
panel-section-sound = Sound
panel-section-sound-hint = The instruments' sound, and the notes' timing
panel-section-midi-out = MIDI out
panel-section-midi-out-hint = Sending the song to a keyboard or synthesizer
panel-section-midi-in = MIDI in
panel-section-midi-in-hint = Playing along on your own instrument
panel-section-language = Language
panel-section-language-hint = The words the app speaks
panel-section-general = General
panel-section-general-hint = The screen, files and the Package Builder
panel-section-updates = Updates
panel-section-updates-hint = Hearing of a newer PianoMachine
panel-section-about = About
panel-section-about-hint = Licenses of what the app contains
panel-bank = Sound bank
panel-bluetooth = Bluetooth MIDI
panel-bluetooth-hint = Pair a keyboard; it then shows under MIDI out and in
panel-bluetooth-connect = Pair…
panel-bank-choose = Choose…
panel-bank-default = Default
panel-bank-download = Download
panel-note-timing = Note timing
panel-note-timing-hint = Later if the notes come first; earlier for a TV
panel-note-timing-value = { $ms } ms
panel-midi-out = Device
panel-midi-in = Device
panel-midi-level = Volume sent
panel-midi-level-hint = How loud it is sent
panel-midi-builtin = The built-in sound
panel-midi-none = None
panel-change = Change
panel-channels = Channels heard
panel-channels-hint = The channels of your instrument that are read
panel-channels-all = All
panel-thru = MIDI thru
panel-thru-hint = What you play is sent on to MIDI out
panel-thin = Fewer messages
panel-thin-hint = For a slow link, as Bluetooth can be
panel-language = Language
panel-instrument-names = Instrument names
panel-names-translated = Translated
panel-names-original = Original
panel-views-folder = Views folder
panel-api = Playing from outside
panel-api-hint = The Package Builder, or a browser on the home network
panel-api-off = Off
panel-api-this-device = This device
panel-api-home-network = Home network
panel-api-address = Address and code
panel-api-show = Show
panel-song-library = Song library
panel-song-library-none = None
panel-updates-auto = Look for new versions
panel-updates-auto-hint = Once a day at most; nothing is installed
panel-updates-check = Newer version
panel-updates-check-now = Check now
panel-licenses = Licenses
panel-licenses-hint = Sounds, libraries and fonts
panel-licenses-open = Show
panel-samples = Sample songs
panel-samples-hint = Short tunes to try the app with
panel-samples-remove = Remove
panel-privacy-policy = Privacy policy
panel-privacy-policy-hint = Opens in the browser
panel-privacy-policy-open = Open
panel-views-folder-none = Views are not kept this run
panel-screen-on = Keep the screen on
panel-screen-on-never = Never
panel-screen-on-playing = While a song plays
panel-screen-on-always = Always

## The Parts panel.
parts-lyrics = Lyrics
parts-chords = Chords
parts-reset = Reset
parts-reset-sure = Sure?
parts-color-default = Default
# A part's own switches, and its lane chip's list: the lanes, then these two.
parts-solo = Solo
parts-mute = Mute
parts-no-lane = No lane
parts-new-lane = New lane
# The part whose chords are the song's, chosen from a list; Auto finds it.
parts-chord-part = Chord part
parts-chord-part-hint = The part whose chords are the song's
parts-chord-part-auto = Auto
# In a part's lane chip list: makes the part the song's chord part, or back to Auto while it is.
parts-set-chord-part = Set as chord part

## The Lanes panel.
lanes-none = No lanes yet. Put a part on a lane to play it.
# A lane with no name of its own, dim beside its letter's badge.
lanes-unnamed = Lane
# What a dedicated lane of the song's chords is called while unnamed, beside its letter's badge.
lanes-song-chords = Song chords
lanes-new = New lane
# The compact Lanes sheet's button beside New lane, opening the list of shapes its lanes stand in.
lanes-shape = Shape
# The names of the shapes in Arrange's Shapes and the compact Lanes sheet's Shape, beside each picture. $boxes
# counts the boxes in each row or column, `2 · 1`; a row split again shows its own in brackets.
lanes-shape-whole = Whole stage
lanes-shape-across = Side by side
lanes-shape-down = Stacked
lanes-shape-rows = Rows: { $boxes }
lanes-shape-columns = Columns: { $boxes }
lanes-add-part = Add a part
lanes-swap-with = Swap letters with
lanes-not-on = Not on a lane
lanes-no-lane = No lane
# Which lane a part is on, after its name in a list; $letter is A to F.
lanes-on-lane = Lane { $letter }
lanes-wait-here = Wait on this lane
lanes-rename = Rename
lanes-remove = Remove lane
lanes-remove-sure = Sure? Remove lane
# The menu a right-click on a lane on the Stage opens: its heading, $letter A to F and $name
# what the lane's card calls it; then its switches, ticked while on.
lanes-menu-heading = Lane { $letter } · { $name }
lanes-switch-i-play = I play
lanes-switch-solo = Solo
lanes-summary-setting = { $setting }: { $value }
lanes-switch-hide = Hide lane
# A lane's settings, each a row of its list, and the values they take.
lanes-setting-shows = Shows
lanes-setting-from = From
lanes-setting-drawn = Drawn as
lanes-setting-bass = Bass
lanes-setting-clef = Clef
lanes-setting-capo = Capo
lanes-setting-drums = Drums
lanes-setting-simplify = Simplify
lanes-shows-notes = Notes
lanes-shows-chords = Chords
lanes-shows-lyrics = Lyrics
lanes-from-chart = Chart
lanes-from-detected = Detected
lanes-from-chord-part = Chord part
lanes-value-auto = Auto
lanes-value-on = On
lanes-value-off = Off
lanes-value-treble = Treble
lanes-value-bass = Bass
lanes-value-grand = Grand
# A lane's capo: on no fret, or on a fret from 1 to 7. With the song's key known, a fret also
# names the key of the shapes held there, such as "3, plays in G".
lanes-capo-none = None
lanes-capo-plays-in = { $fret }, plays in { $key }
# At the foot of a lane with a capo: its fret, and what the chord held sounds as.
lanes-capo-at = Capo { $fret }
lanes-capo-sounds = sounds { $chord }
lanes-drums-sounds = Every sound
lanes-drums-drums = By drum
lanes-simplify-off = As written
lanes-simplify-on = Repeats and octaves merged
# How a sheet of the lyrics writes its chords: as found, or as triads (G7/B as G).
lanes-simplify-sheet-off = Whole chords
lanes-simplify-sheet-on = No sevenths or basses
# The badge of a lane of chords: where they come from, and what they are drawn as.
lanes-badge-chords = { $from } · { $drawn }
# The badge of a lane of notes drawn other than on keys.
lanes-badge-notes = Notes · { $drawn }
# A lane of lyrics drawn as a sheet: "Lyrics · Sheet".
lanes-badge-lyrics = Lyrics · { $drawn }
# What a lane of chords is drawn as.
lanes-instrument-keys = Keys
lanes-instrument-guitar = Guitar
lanes-instrument-ukulele = Ukulele
lanes-instrument-staff = Staff
lanes-instrument-names = Names
# The lyrics as a page, the chords over the words.
lanes-instrument-sheet = Sheet
# The lyrics as a karaoke screen shows them, two lines at a time.
lanes-lyrics-karaoke = Karaoke

## The sheet of the lyrics

# The song's key, such as "Key: Am".
sheet-key = Key: { $key }
# The same, worked out from the notes, as the file writes none.
sheet-key-estimated = Key: { $key } (estimated)
# The same with a capo: $key is the key of the shapes held, $sounds the song's.
sheet-capo-key = Capo { $fret }, key of { $key }, sounds in { $sounds }
sheet-capo-key-estimated = Capo { $fret }, key of { $key }, sounds in { $sounds } (estimated)
sheet-from-chart = Chords: the song's chart
sheet-from-chord-part = Chords: the chord part's
# Detected from the notes, and how far they can be believed.
sheet-detected-good = Chords: detected, mostly right
sheet-detected-fair = Chords: detected, check them by ear
sheet-detected-poor = Chords: detected, often wrong in this song
# What a chord in a dimmer color is.
sheet-guesses = dimmer = a guess
sheet-no-chords = No chords found

# The folding menu of a compact screen.
menu-songs = Songs
menu-all = All parts
menu-stage = Stage
menu-lanes = Lanes
menu-view = View
menu-speed = Speed and loop
menu-transpose = Transpose
menu-metronome = Metronome and count-in
menu-sound = MIDI and sound
menu-language = Language
menu-updates = Updates
menu-about = About

# The Licenses page: what the app carries that others made, and the bank it downloads.
licenses-title = Licenses
licenses-about = What this app contains, and the license of each. Choose one to read it.
licenses-bank = ColomboGMGS2 SoundFont (Vanilla) 17.11
licenses-bank-author = Author: W.D. Tharinda Perera
licenses-bank-license = License stated in its file: Creative Commons Attribution-ShareAlike 4.0 International (CC BY-SA 4.0)
licenses-bank-address = https://creativecommons.org/licenses/by-sa/4.0/
licenses-bank-apart = This is the recommended sound bank. The app does not contain it: it can download it as a separate file.
