# The admin page the app serves to a phone's, a tablet's or a computer's browser, in US English:
# what `pm-api` says. Every other catalog holds exactly these keys (`words.rs`'s tests). The panels'
# words are not here: the app describes its panels in its own words.

## The title row
songs-back = ‹ Songs
song-back = Back to the song ▶
live-lost = Reconnecting…

## The window
tab-song = Song
tab-songs = Songs
song-none = No song is open. Pick one on the Songs tab.
song-browsing = PianoMachine's screen shows the song list; the song waits there, paused.

## The code
login-title = The code
login-hint = Type the six digits PianoMachine shows in Settings, under Address and code, or the password chosen on this page. This browser remembers it.
login-code = Code
login-send = Go on

## The Settings tab's password: what the home network is asked for, KaraokeMachine's Access

password-title = Password
# What the home network is asked for now: the code the app made, shown on its address card.
password-made = The code PianoMachine shows
password-made-hint = Six digits, on PianoMachine's address card. Choose a password of your own here instead.
# Or a password the person chose on this page, which is never shown.
password-own = A password of your own
password-own-hint = Chosen on this page. Forgotten? New code on PianoMachine's address card puts a code back.
password-new = New password
password-again = The same again
password-rules = At least 4 letters, digits or signs, with no space
password-mismatch = The two passwords are not the same
password-set = Change
# Said once the password is changed: this browser stays in, the others ask.
password-set-done = Password changed: every other browser and remote asks for it

## The song list
songs-send = Send songs or packages
songs-send-hint = Packages (.pmpkg), MIDI and KAR files: pick them, or drop them on this page.
songs-add = Add songs
songs-pick = Pick files
songs-search = Search titles and artists
songs-filter-all = Every song
songs-filter-recent = Recent
songs-filter-favorites = Favorites
songs-filter-packages = Packages
songs-language-all = Every language
songs-none = No song matches.
songs-more = More songs
songs-open = Open on PianoMachine

## The song library, on the song list
library-title = Song library
library-none = No song library
library-hint = A computer in the house running the song library (pm-library) keeps packages for every device. Pick one found on the home network, or type its address.
library-find = Find libraries
library-found-none = No song library answered on the home network.
library-address = Address, such as 192.168.1.20
library-address-title = A library's address
library-password = Its read password
library-use = Use this library
library-leave = Stop using it
library-mark = library
library-state-copying = Copying its packages from %address%…
library-state-ready = %packages% packages, %songs% songs, from %address%.
library-state-unreachable = %address% is not answering; the songs already copied stay.
library-state-password = The library's read password changed: choose it again with the new one.
library-state-failed = Its packages could not be copied; the songs already copied stay.

## The favorites
star-title = Favorites folders
folder-new = New folder
folder-new-name = The new folder's name
folder-rename = Rename the folder
folder-rename-name = The folder's new name
folder-delete = Delete the folder
folder-delete-sure = Sure? Delete the folder
folder-delete-confirm = Press Delete the folder again to delete it. Its songs stay in the song list.
favorites-download = Download the favorites
favorites-add = Add a favorites file

## The song's views
views-title = Views
views-no-song = No song is open. Open one to see its views.
views-empty = This song has no views yet.
views-apply = Put back
views-update = Save changes
views-changed = changed
views-rename = Rename
views-rename-name = The view's new name
views-delete = Delete
views-delete-sure = Sure? Delete
views-delete-confirm = Press Delete again to delete the view
views-save = Save as a new view
views-save-name = The new view's name (leave it empty for the next number)
views-download = Download the views
views-add = Add a views file
views-clear-lanes = Clear all lanes
views-clear-lanes-sure = Sure? Clear all lanes
views-clear-lanes-confirm = Press Clear all lanes again to take every part off its lane

## A name typed in place
name-keep = OK
name-cancel = Cancel

## The Stage, as boxes
stage-all = All parts
stage-band = Parts band
stage-title = Stage
stage-all-hint = Every part on PianoMachine's screen; the map stays the Stage's layout.
stage-band-hint = The parts band over the Stage.
stage-shapes = Shapes
stage-hint = Drag the gap between two lanes, or near it, to resize them; Shapes stands the lanes in another layout.
stage-every-hint = The app shows All parts; the map is still the Stage's layout, and moving a lane on it shows the Stage.
stage-empty = No lanes yet: add one with New lane in the Lanes tab.
stage-hidden = Hidden:
stage-no-song = No song is open. Open one to see its lanes and parts.

## The Lanes panel
lanes-title = Lanes
lane-find = Find its parts' notes
lane-i-play = I play
lane-solo = Solo
lane-wait = The lane wait mode waits on
lane-shown = Shown
lane-settings = Its settings, name, letter and Remove lane
lane-add-part = Put a part on this lane
lanes-off = Not on a lane
lane-rename = Rename
lane-rename-name = The lane's name (leave it empty for none)
lane-remove = Remove lane
lane-remove-sure = Sure? Remove lane
lane-remove-confirm = Press Remove lane again to remove the lane and its settings
lane-letter = Swap letters with
lane-new = New lane
lane-new-with = What the new lane shows
lane-parts-show = Show its parts
lane-parts-hide = Fold it: its parts and its settings
lanes-unfold-all = Unfold every lane
lanes-fold-all = Fold every lane

## The Parts panel
parts-title = Parts
part-mute = Mute
part-solo = Solo
part-find = Find its notes; right-click or hold for its color
part-color-auto = Automatic color
parts-chord-part = Chord part
parts-reset = Reset
parts-reset-sure = Sure?
parts-reset-confirm = Press Reset again to reset every part

## The panels' switches
switch-on = On
switch-off = Off

## The bottom bar
bar-restart = Restart
bar-play = Play
bar-pause = Pause
bar-seek = Where the song is

## What the script says
js-sending = Sending
js-unreachable = PianoMachine did not answer. Is it still open, on the same network?

## Refusals, by their code
error-bad-request = That could not be read. Try again.
error-code-needed = Type the code PianoMachine shows in Settings.
error-wrong-code = That is not the code PianoMachine shows.
error-too-many-tries = Too many wrong codes. Wait a minute and try again.
error-forbidden = PianoMachine refused that from this page.
error-local-only = That is changed only on PianoMachine's own screen.
error-not-found = PianoMachine does not know that.
error-unknown = That is no longer there in PianoMachine.
error-not-taken = Only packages (.pmpkg) and MIDI or KAR files can be sent.
error-too-large = That file is larger than PianoMachine takes.
error-no-song = No song is open in PianoMachine.
error-rejected = PianoMachine could not take that.
error-unavailable = PianoMachine cannot do that now. Try again in a moment.
error-password-needed = The song library wants its read password.
error-internal = Something went wrong in PianoMachine.
