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
frame-practice = Practice
frame-view = View
frame-settings = Settings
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

## The song browser

browser-search-hint = Type to search
browser-unplayable = Unplayable
browser-unplayable-why = Unplayable: { $problem }
browser-back = Back to the song
browser-open-file = Open a file
browser-folders = Folder
browser-install = Install
browser-all = All
browser-recent = Recent
browser-column-title = Title
browser-column-artist = Artist
browser-column-play = Play
browser-column-sing = Sing
browser-column-length = Length
browser-column-parts = Parts
# How well a song suits playing along, and its words singing along, each out of 10.
browser-score-play = Play { $play }
browser-score-sing = Sing { $sing }
browser-score-both = Play { $play } · Sing { $sing }
browser-parts = { $count ->
    [one] 1 part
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
panel-lyrics = Lyrics
panel-lyrics-two-lines = Two-line lyrics
panel-lyrics-two-lines-hint = Each line on its own row above the notes
panel-chords = Chords over the lyrics
panel-note-names = Note names
panel-repeated-names = Name repeated notes
panel-auto-fit = Fit the keyboard
panel-auto-fit-hint = To the section being played
panel-colors = Colors
panel-soft-colors = Softer colors
panel-soft-colors-hint = Every note color at 45% brightness
panel-note-strength = Note strength
panel-note-strength-hint = A triangle on strong, lighter on soft
panel-dim-sounding = Darken sounding notes
panel-dim-sounding-hint = Dark once struck, so the next ones stand out
panel-chord-note-colors = Chord keys in note colors
panel-chord-note-colors-hint = On a lane of chords, not blue
panel-chord-bass = Chord bass key
panel-chord-bass-hint = A slash chord's bass, under the chord
panel-drum-tracks = Drum pads
panel-drum-tracks-hint = The row of pads always, not only under the all-parts grid
panel-lane = Lane { $lane }
panel-beat-lines = Beat lines
panel-hit-line = Hit line
panel-hit-line-hint = Play as notes cross a line above the keys
panel-every-grid = All parts as a grid
panel-grid = Grid
panel-grid-row = Row { $row }
panel-grid-even = Even
panel-grid-equal = Equal boxes
panel-grid-speed = Boxes and rows at full speed
panel-grid-speed-hint = Notes fall as fast as on one lane; each shows less ahead
panel-seek-timeline = Timeline under seek bar
panel-seek-timeline-hint = Combined chart of the parts on the lanes
panel-every-grid-hint = A box per kind of instrument (Shift+A)
panel-roll-chords = Chords on the lanes
panel-roll-chords-off = Off
panel-roll-chords-chart = Chart
panel-roll-chords-detected = Detected
panel-roll-chords-struck = Struck
panel-last-chord = Name the last chord played
panel-played-chord = Name the chord you play
panel-played-chord-hint = The chords held on the MIDI instrument, left and right of the split
panel-chord-split = Left hand below
panel-chord-split-hint = Keys below this one name the left chord; this key and above name the right chord
panel-input-keyboard = Show your own keyboard
panel-input-keyboard-hint = Every key your instrument has, across the foot of the screen
panel-input-size = Your keyboard
panel-input-size-hint = How many keys it has, and where they start
panel-bank = Sound bank
panel-bluetooth = Bluetooth MIDI
panel-bluetooth-hint = Pair a keyboard; it then shows under MIDI out and in
panel-bluetooth-connect = Pair…
panel-bank-choose = Choose…
panel-bank-default = Default
panel-bank-download = Download
panel-note-timing = Note timing
panel-note-timing-hint = Later if notes come first
panel-note-timing-value = { $ms } ms
panel-midi-out = MIDI out
panel-midi-in = MIDI in
panel-midi-level = MIDI level
panel-midi-level-hint = How loud the song is sent to the device
panel-midi-builtin = The built-in sound
panel-midi-none = None
panel-change = Change
panel-channels = Channels heard
panel-channels-all = All
panel-thru = MIDI thru
panel-thru-hint = Play what comes in
panel-thin = Thin
panel-thin-hint = Fewer messages, for a slow link
panel-language = Language
panel-instrument-names = Instrument names
panel-names-translated = Translated
panel-names-original = Original
panel-views-folder = Views folder
panel-api = Playing from outside
panel-api-hint = Lets the Package Builder play here
panel-views-folder-none = Views are not kept this run
panel-screen-on = Keep the screen on
panel-screen-on-never = Never
panel-screen-on-playing = While a song plays
panel-screen-on-always = Always

## The Parts panel.
parts-lyrics = Lyrics
parts-lyrics-default = Default
parts-role-play = Play
parts-role-shown = View
parts-role-heard = Hear
parts-role-off = Off
parts-by-channel = By channel
parts-by-channel-hint = One part per MIDI channel
parts-reset = Reset
parts-reset-sure = Sure?
parts-rotate = Rotate
parts-color-default = Default

## The Lanes panel.
lanes-empty = No parts
# What a lane shows, on its card's button: its parts' notes, or chords voiced on its keys,
# from the song's chart or detected from its parts.
lanes-type-notes = Notes
lanes-type-chart = Chart
lanes-type-parts = Chords
lanes-bass-auto = Bass: auto
lanes-bass-on = Bass: on
lanes-bass-off = Bass: off
lanes-instrument-keys = Keys
lanes-instrument-guitar = Guitar
lanes-instrument-ukulele = Ukulele
