# What PianoMachine's screen says, in US English. See `src/words.rs`.
#
# Plain application language, as KaraokeMachine's catalogs: a word for a control rather than an
# explanation of it. The key caps (H, Esc, Left/Right) stay in the messages, since they are what is
# printed on the keys. Song titles, artists and part names are data, never translated.

## The frame: the title row and the bottom bar

# Back to the song list.
frame-songs = Songs
frame-parts = Parts
frame-practice = Practice
frame-view = View
frame-settings = Settings
frame-speed = { $percent }%
frame-loop = Loop
# The loop's start set, its end not yet.
frame-loop-from = Loop { $from }-
frame-loop-span = Loop { $from }-{ $to }

## The parts list

screen-part = Part
# The heading when the list scrolls: which parts are in view.
screen-part-range = Part  ({ $first }-{ $last } of { $count })
screen-box-play = Play (Shift+click: next roll)
screen-box-mute = Mute
screen-box-solo = Solo
screen-reset = Reset
# Reset, waiting for a second click to confirm it.
screen-reset-armed = Sure?
screen-play-all = Play all
screen-view = View: { $name }

## A roll too narrow, longest first: the first that fits is drawn

screen-too-narrow-long = Too narrow: widen the window
screen-too-narrow-short = Too narrow

## The color schemes: a button's label, and the name a notice says

scheme-pitch-label = Pitch
scheme-part-label = Part
scheme-pitch-name = by pitch class
scheme-part-name = by part

## The drum lanes, and their finer sounds when the drums are alone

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

## Fonts

font-ttf-failed = No fonts: SDL_ttf failed: { $error }
font-none = No system font found; set PM_FONT to a .ttf file
