# PianoMachine Package Builder's pages, in English.
#
# Plain application language, as KaraokeMachine's catalogs: a sentence or two, consequence first,
# and a word for a control rather than an explanation of it. Keys are KaraokeMachine's where the
# two tools mean the same thing.
#
# `locale` is this interface's language and `language` is a song's; a key never crosses the two.
# The data stays as it arrives: titles, artists, folders and tags are values, never translated.
#
# A message that carries a number or a name is composed in Rust (`msg_with`); markup carries a key
# and nothing else.

## The header

app-name = PM Package Builder
nav-songs = Songs
nav-lyrics = Lyrics
nav-lyrics-title = Find songs by their words
nav-favorites = Favorites
nav-packages = Packages
nav-folders = Folders
nav-duplicates = Duplicates
nav-scan = Scan
nav-settings = Settings
nav-root-title = Open another folder
header-songs = { $count ->
    [one] { $count } song
   *[other] { $count } songs
 }
header-files = { $count ->
    [one] { $count } file
   *[other] { $count } files
 }
header-failed = { $count } unreadable
header-favorites = { $count ->
    [one] { $count } favorite
   *[other] { $count } favorites
 }
header-no-sound = no sound
header-builder = ▶ here
header-builder-title = The ▶ plays songs here, in the Package Builder; change it on Settings
header-app = ▶ PianoMachine
header-app-title = The ▶ sends songs to the PianoMachine app at
header-version-title = This build of the Package Builder
header-quit = Quit
header-quit-title = Stop the Package Builder
header-open-browser = Open in browser
header-open-browser-title = Open this page in your web browser

## What ui.js says, handed over on the body

js-answered = { "{" }what{ "}" } answered { "{" }status{ "}" }
js-unreachable = The Package Builder did not answer: is it still running?
js-timed-out = { "{" }what{ "}" } took too long to answer
js-swap-failed = { "{" }what{ "}" } answered something this page could not show
js-the-tool = The Package Builder

## Common words

action-save = Save
action-cancel = Cancel
action-apply = Apply…
action-delete = Delete
action-remove = Remove
action-yes = Yes, do it
any = any
back-to-songs = Back to the songs
not-shown = Not shown

## Opening a folder

open-title = Open a folder
open-back = ← back to it
open-choose-a-folder = Choose a folder of MIDI and KAR files to curate
open-recent = Recent folders
open-not-found = not found — a drive not plugged in?
open-database-gone = its .pmbuild is gone
open-forget-title = Take it off this list; nothing is deleted
open-browse = Browse
open-browse-this-computer = Browse this computer…
open-or-type-a-path = Or type a path
open-open = Open
open-create-here = Start curating here
open-create-here-title = Start curating this folder: makes pm-package-builder.pmbuild in it
open-top-title = Every drive
open-this-folder = Open this folder
open-create-database = Start curating this folder
open-this-computer = This computer
open-curated = curated
open-curated-title = Curated: it holds a .pmbuild
open-no-folders = No folders here.
open-home = Home
open-music = Music
open-type-a-path = Type the path of a folder.
open-press-create = Press “Start curating here” to make its database.
open-forgotten = Taken off the list.
open-scanning = A scan is running: stop it before opening another folder.
open-cannot-read = { $path } cannot be read: { $reason }
said-quit = Stopped: this page no longer answers. You can close it.
said-browser = Opened in your browser.
said-browser-ours = Only this tool's own pages open from here.
said-browser-none = No browser opened: { $reason }

## The Songs page: the filter bar

songs-find-placeholder = Find a title or artist
songs-find-title = Words at the start of words in the title or the artist
songs-only-this-artist = Only this artist
songs-artist-title = Exactly this artist; accents and case do not matter
songs-sort = Sort
songs-sort-title = Title
songs-sort-artist = Artist
songs-sort-suitability = Suitability
songs-sort-lyrics-suitability = Lyrics suitability
songs-your-score = Your score
songs-sort-parts = Parts
songs-sort-length = Length
songs-copies = Copies
songs-language = Language
songs-sort-updated = Last edited
songs-sort-added = Newest
songs-sort-chords = Chords shown
songs-show-filenames = File names
songs-show-filenames-title = Show each song's file name
songs-show-first-words = First words
songs-show-first-words-title = Show the first line of each song's words
songs-show-warnings = Warnings
songs-show-warnings-title = Show what the analysis found wrong with each song
songs-all-initials = All
songs-band-quality = Quality
songs-suitability-title = How well the song's instruments separate into parts, 0 to 10
songs-suitability-good = 8–10, good
songs-suitability-fair = 5–7, fair
songs-suitability-poor = 0–4, poor
songs-suitability-unset = not scored
songs-lyrics-suitability-title = How well the song's words serve singing along, 0 to 10; it does not count toward the suitability
songs-your-score-title = Your rating of how cleanly the song separates, 0 to 10
songs-unrated = not rated
songs-rated = rated
songs-parts-title = How many parts it has
songs-parts-many = 5 or more
songs-band-song = Song
songs-language-unknown = — unknown
songs-language-any-set = — any, if set
songs-tags = Tags
songs-add-tag-title = Only songs with this tag; pick another to narrow further
songs-add-one = — add one
songs-lyrics = Lyrics
songs-with-words = with words
songs-without-words = without
songs-backing-track = no part plays them
songs-backing-track-title = Songs with words that no single part plays: backing tracks, the tune left to the singer
songs-chords = Chords
songs-chords-title = How much of a song its piano rolls would name chords over (detected, in the part naming them longest), and whether its file carries a chord chart
songs-chords-shown = shown over 90% of the song
songs-chords-chart = the file has a chart
songs-chords-agrees = detection agrees with the chart (70%+)
songs-chords-few = shown under half of it
songs-chords-good = chord sheet: mostly right
songs-chords-poor = chord sheet: often wrong
songs-band-state = State
songs-favorite = Favorite
songs-working-lists = Working lists
songs-filed = Filed
songs-filed-title = Whether a song is in a favorite, and whether that is a filing or a working list
songs-in-any-favorite = in any favorite
songs-in-filed-favorite = in a filing
songs-in-no-favorite = in no favorite
songs-in-no-filed-favorite = in no filing
songs-copies-title = How many identical files on disk are this song
songs-more-than-one = more than one
songs-more-than-ten = more than ten
songs-added = Added
songs-added-title = When a scan first found the song
songs-added-day = today
songs-added-week = this week
songs-added-month = this month
songs-added-over-month = over a month ago
songs-every-version = Every version
songs-every-version-title = List every version of a group of near-identical songs, not only the best
songs-not-packaged = In no package
songs-only-deleted = Only thrown away
songs-only-deleted-title = Only the songs thrown away

## The Songs page: what narrows it

chips-showing = Showing
chips-remove-title = Stop narrowing by this
chips-clear-all = clear all
chip-words = words: { $value }
chip-artist = artist: { $value }
chip-initial = starts with { $value }
chip-folder = folder: { $value }
chip-favorite = in { $value }
chip-suitability = suitability: { $value }
chip-lyrics-suitability = lyrics suitability: { $value }
chip-user-score = your score: { $value }
chip-filed = filed: { $value }
chip-copies = copies: { $value }
chip-added = added: { $value }
chip-language = language: { $value }
chip-parts = parts: { $value }
chip-lyrics = lyrics: { $value }
chip-chords = chords: { $value }
chip-tag = tag: { $value }
chip-every-version = every version
chip-unpackaged = in no package
chip-deleted = thrown away

## The Songs page: the curation tabs

curate-favorites = Favorites
curate-package = Package
curate-tags = Tags
curate-language = Language
curate-delete = Delete
songs-put-into = Put into
songs-take-out-of = Take out of
songs-scope-ticked = the ticked songs
songs-scope-matching = every song matching the filter
songs-no-favorites = Make a favorite on the Favorites page first.
songs-make-package-called = Make a package called
songs-package-placeholder = Piano songbook
songs-from-filter = from every song matching the filter
songs-make = Make…
songs-add = Add
songs-to = to
curate-add = Add
songs-no-packages = Make a package on the Packages page first.
songs-tag = Tag
songs-untag = Untag
songs-with = with
songs-tag-placeholder = slow, classical…
songs-set-language-of = Set the language of
songs-set = Set…
songs-language-note = A language helps the player read a song's words in the right encoding.
songs-delete = Throw away
songs-undelete = Bring back
songs-delete-note = A song thrown away leaves the list and every count; its files stay on the disk, and “Only thrown away” brings it back.

## The Songs page: the rows

songs-no-matches = No song matches.
songs-never-scanned = If this folder was never scanned, scan it.
songs-select-all-title = Tick every song on this page
column-artist = Artist
column-title = Title
column-first-words = First words
column-language = Language
column-length = Length
column-suitability = Suitability
column-suitability-title = How well its instruments separate into parts, 0 to 10
column-lyrics-suitability = Lyrics
column-lyrics-suitability-title = How well its words serve singing along, 0 to 10; it does not count toward the suitability
column-score = Score
column-score-title = Your rating, 0 to 10: part of the suitability
column-parts = Parts
column-parts-title = How many parts were suggested
column-copies = Copies
column-copies-title = How many identical files on disk
column-versions = Versions
column-versions-title = How many near-identical versions
songs-range = { $first }–{ $last } of { $total }
songs-range-none = nothing
pager-scanning = scanning
pager-scanning-title = A scan is running: the list grows as it reads
pager-first-title = The first page
pager-previous = ← Previous
pager-next = Next →
pager-last-title = The last page
row-play-title = Play it, with its parts, where the header says
row-playing-title = Playing — press to stop
row-sent-title = The last song sent to PianoMachine — press to play it again
row-favorite-none = Put it in a favorite
row-favorite-some = { $count ->
    [one] In 1 favorite
   *[other] In { $count } favorites
 }
row-edit-title = Edit the title and artist
row-parts-title = Edit its parts, fixes and transpose
row-words-title = Other songs with these words
row-only-artist-title = Only this artist
row-deleted = thrown away
row-deleted-title = Thrown away: it is in no list or count
row-from-file-name = file name
row-no-title-title = Nobody named it and its file name said no title: this is the file's name
row-edited = edited
row-edited-title = A person changed its title or artist
row-file-name-title = Its file's name
row-score-title = Your rating of how cleanly it separates into parts, 0 to 10
row-versions-title = Near-identical versions of this song
row-hidden-version = set aside
row-hidden-version-title = A version set aside: the list shows another in its place
row-which-favorite = Which favorite?
row-no-favorites = No favorites yet.
row-new-favorite = A new favorite
row-create-and-file = Make it and file
said-playing = Playing { $title }
said-cannot-play = Cannot play it: { $reason }
said-playing-on-app = Playing { $title } on PianoMachine at { $url }

## Bulk actions

confirm-language = Set the language of { $count ->
    [one] { $count } song
   *[other] { $count } songs
 }?
confirm-language-clear = Clear the language of { $count ->
    [one] { $count } song
   *[other] { $count } songs
 }?
confirm-tag = Tag { $count ->
    [one] { $count } song
   *[other] { $count } songs
 } with { $tag }?
confirm-untag = Untag { $tag } from { $count ->
    [one] { $count } song
   *[other] { $count } songs
 }?
confirm-delete = Throw away { $count ->
    [one] { $count } song
   *[other] { $count } songs
 }?
confirm-undelete = Bring back { $count ->
    [one] { $count } song
   *[other] { $count } songs
 }?
confirm-file = Put { $count ->
    [one] { $count } song
   *[other] { $count } songs
 } into { $favorite }?
confirm-unfile = Take { $count ->
    [one] { $count } song
   *[other] { $count } songs
 } out of { $favorite }?
confirm-add-to-package = Add { $count ->
    [one] { $count } song
   *[other] { $count } songs
 } to the package?
confirm-package-from-filter = Make { $name } from { $count ->
    [one] { $count } song
   *[other] { $count } songs
 }?
said-tick-some = Tick some songs first.
said-choose-favorite = Choose a favorite.
said-favorite-gone = That favorite is gone.
said-language-set = Set the language of { $count ->
    [one] { $count } song
   *[other] { $count } songs
 }.
said-tagged = Tagged { $count ->
    [one] { $count } song
   *[other] { $count } songs
 }.
said-untagged = Untagged { $count ->
    [one] { $count } song
   *[other] { $count } songs
 }.
said-deleted = Threw away { $count ->
    [one] { $count } song
   *[other] { $count } songs
 }.
said-undeleted = Brought back { $count ->
    [one] { $count } song
   *[other] { $count } songs
 }.
said-filed-into = Put { $count ->
    [one] { $count } song
   *[other] { $count } songs
 } into { $favorite }.
said-took-out = Took { $count ->
    [one] { $count } song
   *[other] { $count } songs
 } out of { $favorite }.
said-filed = Filed { $count ->
    [one] { $count } song
   *[other] { $count } songs
 }.

## A song's page

song-back = ← Songs
song-tab-details = Details
song-tab-parts = Parts
song-tab-files = Files
song-tab-filing = Filing
song-tab-lyrics = Lyrics
song-the-song = The song
song-title = Title
song-artist = Artist
song-notes = Notes
song-empty-goes-back = An empty title or artist goes back to what the file said.
song-length = Length
song-note-count = Notes
song-notes-on-channels = { $notes } on { $channels ->
    [one] { $channels } channel
   *[other] { $channels } channels
 }
song-words = Words
song-lines = { $count ->
    [one] { $count } line
   *[other] { $count } lines
 }
song-none = none
song-unknown = unknown
song-found = Found
song-edited = Edited
song-never = never
song-id = Id
song-suitability = Suitability
component-arrangement = Arrangement
component-channels = One instrument per part
component-selectors = Selectors needed
component-range = Playable range
component-curator = Curator's rating
component-of-two = { $value } / 2
component-rated = { $value } / 2 (rated { $rating })
component-not-rated = not rated
song-lyrics-suitability = Lyrics suitability
song-lyrics-suitability-note = How well its words serve singing along, rated as KaraokeMachine rates them. PianoMachine needs no words, so this does not count toward the suitability.
component-lyrics = Lyrics
component-sync = Sync with the music
component-of-three = { $value } / 3
song-melody = Sung line:
song-melody-note = The channel that plays the tune of the words, found as KaraokeMachine finds it. Only shown: it changes neither score nor what a package plays.
song-melody-channel = channel { $channel }, { $confidence }% sure, from { $signals }.
song-melody-none = none claimed: { $why }.
song-melody-not-looked = not looked for yet; scan again.
song-chords = Chords:
song-chords-note = Detected as the player's piano rolls name them, in the suggested part naming them longest; the agreement is with the file's own chord marks, on root and major or minor. Only shown: it changes neither score nor what a package plays.
song-chords-named = named over { $coverage }% of the song
# How far the chords a sheet of the lyrics detects can be believed, a score of 100.
song-chords-good = a chord sheet of it would be mostly right (confidence { $confidence }%)
song-chords-fair = a chord sheet of it needs checking by ear (confidence { $confidence }%)
song-chords-poor = a chord sheet of it would often be wrong (confidence { $confidence }%)
song-chords-chart = its file marks { $marks } chords, though too little of them could be compared with what is detected
song-chords-chart-agrees = its file marks { $marks } chords, and detection agrees with them { $agreement }% of the time
song-chords-not-looked = not looked for yet; scan again.
melody-signal-track-name = its track's name
melody-signal-lyric-alignment = notes on the syllables
melody-signal-note-per-syllable = a note for each syllable
melody-signal-monophonic = one note at a time
melody-signal-vocal-range = a singable range
melody-signal-conventional-channel = channel 4, the karaoke custom
melody-abstained-no-candidates = only drums play
melody-abstained-nothing-monophonic = no channel plays one note at a time
melody-abstained-outside-vocal-range = every single line is outside singing range
melody-abstained-silent-under-the-words = the single lines rest while the words are sung
melody-abstained-no-supporting-evidence = nothing ties any channel to the singing
melody-abstained-ambiguous = two channels are as likely as each other
song-sings = sings
song-sings-title = Plays the channel of the sung line
song-rate = Rate
song-drums = Drums
## The song page's parts editor.
parts-title = Parts
parts-edit = Edit the parts
parts-page-back = ← The song
parts-send = Play on the app
parts-send-title = Send it to the PianoMachine app, to play with the parts, fixes and transpose shown here
parts-no-transpose = none
parts-edited = edited
parts-edited-title = A curator changed these parts or fixes: a package plays them.
parts-suggested = suggested
parts-suggested-title = Nobody changed these yet: they are what the Builder suggested.
parts-back = Back to the suggestion
parts-back-confirm = Put the suggested parts and the automatic fixes back? Your changes to them are lost.
parts-note = What a package plays of this song, and what a player picks from. Every change is saved at once.
parts-no-problems = No problems: a package can take these parts.
parts-problems = A package cannot take these parts yet:
parts-test-play = Play or pause it here
parts-test-position = Where it plays
parts-test-note = Solo hears only the parts soloed; Mute silences one. They change only what you hear here, never the song.
parts-test-on-app = Songs play on the PianoMachine app (Settings), so solo and mute are its own: try the parts there.
parts-hear = Hear
parts-solo = Solo
parts-solo-title = Hear only the parts soloed
parts-mute = Mute
parts-mute-title = Silence this part
parts-name-and-instrument = Name and instrument
parts-name = Name
parts-instrument = Instrument
parts-percussion = Drums (no instrument)
parts-notes = Notes
parts-keys = Keys
parts-channels = Channels
parts-tracks = Tracks
parts-up = Move up
parts-down = Move down
parts-change = Change…
parts-split = Split
parts-split-key = Split at key
parts-split-key-note = Notes below it go to one part, the rest to another. A key is a name (C4) or a number (60).
parts-split-time = Split at second
parts-split-time-note = Notes starting before it go to one part, the rest to another. It starts where the song is playing.
parts-split-track = Split by track
parts-split-track-note = One part for each track its notes come from.
parts-merge-into = Merge into
parts-merge = Merge
parts-selectors = Which notes it takes
parts-selectors-note = A part takes every note any of these matches. An empty field matches everything.
parts-channel-label = Channel
parts-channel = Channel { $channel }
parts-track = Track
parts-any = any
parts-low = Lowest key
parts-high = Highest key
parts-from = From second
parts-start = start
parts-to = Until second
parts-end = end
parts-add-selector = Also take channel
parts-add = Add
parts-delete = Delete this part
parts-delete-note = Its notes go to no part.
parts-unassigned = Notes in no part
parts-unassigned-note = They sound in PianoMachine but nobody can pick them.
parts-add-part = Add a part for
parts-add-choice = channel { $channel }, { $instrument }
parts-add-choice-loose = , with notes in no part
parts-resuggest = Suggest again
parts-resuggest-title = Replace every part with the ones the Builder suggests for this song
parts-resuggest-confirm = Replace every part with the suggested ones?
parts-in-no-part = no part
parts-file-channels = Channels of the file
parts-file-channels-note = what each channel and track plays, and which part takes it
parts-at-once = At once
parts-at-once-title = The most notes sounding at once
parts-instruments = Instruments
parts-goes-to = Goes to
parts-fixes = Fixes
parts-fixes-note = Corrections applied when the song plays, before its notes go to parts.
parts-no-fixes = None.
parts-fix-automatic = from the file
parts-fix-automatic-title = The file calls for this fix by itself
parts-fix-suggested = Suggested:
parts-fix-suggested-add = add it in Edit the parts
parts-fix-kind = What the fix does
parts-fix-kind-mute = Silence a channel
parts-fix-kind-program = Play a channel as an instrument
parts-fix-kind-bank = Ignore a channel's bank select
parts-fix-kind-bend = Recenter a channel's pitch bend
parts-fix-program = The instrument, for "Play a channel as an instrument"
parts-add-fix = Add the fix
parts-transpose = Transpose
parts-semitones = semitones
parts-transpose-note = How far the song is moved when it opens, up or down; the player can still change it. The keys a part needs are checked as they will play.
parts-copy = Parts of another version
parts-copy-note = A near-identical file of the same song: its parts and fixes can be given to this one.
parts-copy-from = Use its parts
parts-copy-confirm = Replace this song's parts and fixes with that version's?
parts-count = { $count ->
    [one] { $count } part
   *[other] { $count } parts
}
fix-mute-channel = Channel { $channel } is silent
fix-force-program = Channel { $channel } plays as { $program }
fix-ignore-bank = Channel { $channel } ignores bank select
fix-recenter-bend = Channel { $channel } has a bend left off center recentered
fix-unknown = A fix this version does not know, kept and not applied
part-refused-form = That change makes no sense: reload the page and try again.
part-refused-no-part = There is no part { $part }.
part-refused-channel = Channels are 1 to 16.
part-refused-key = Split at a key from C#-1 to G9.
part-refused-key-name = A key is a name such as C4 or F#2, or a number from 0 to 127.
part-refused-seconds = A time is a number of seconds, such as 12.5.
part-refused-track = A track is a whole number, or empty for every track.
part-refused-transpose = Transpose by a whole number of semitones, from -24 to 24.
part-refused-one-track = Part “{ $name }” plays on one track only: there is nothing to split.
part-refused-merge-itself = A part cannot be merged into itself.
part-refused-no-name = A part needs a name.
part-refused-keys = The lowest key cannot be above the highest.
part-refused-times = A time range has to end after it starts.
part-refused-no-selector = That part has no such selector: reload the page.
part-refused-last-selector = A part keeps at least one selector: delete the part instead.
part-refused-one-side = Part “{ $name }” has nothing on one side of that point.
part-name-below = { $name } below { $value }
part-name-from-key = { $name } from { $value }
part-name-until = { $name } until { $value }
part-name-from-time = { $name } from { $value }
part-name-track = { $name }, track { $value }
part-name-drums = Drums
part-name-channel = Channel { $channel }
problem-no-parts = It has no parts.
problem-no-channel = Part “{ $name }” takes channel { $channel }, where the file plays no note.
problem-no-track = Part “{ $name }” takes track { $track }, where the file plays no note.
problem-overlap = Parts “{ $first }” and “{ $second }” both take { $key } on channel { $channel } at { $at }.
problem-overlap-more = { $count ->
    [one] …and one more note two parts take.
   *[other] …and { $count } more notes two parts take.
}
problem-empty-part = Part “{ $name }” takes no note.
refused-copy-parts = Not copied, as it does not fit this file: { $reason }{ $more ->
    [0] {""}
   *[other] {" "}(and { $more } more)
}
songs-curated = Edited
songs-curated-title = Whether a curator edited its parts or fixes
songs-curated-edited = edited
songs-curated-suggested = still suggested
row-parts-edited-title = A curator edited its parts or fixes
chip-curated = parts: { $value }
song-favorites = Favorites
song-packages = Packages
song-in-no-package = In no package.
song-number = number { $number }
song-files = Files
song-other-versions = Other versions
said-saved = Saved.
said-rated = Rated.
said-filed-one = Filed.
said-taken-out = Taken out.

## Favorites

favorites-new-placeholder = A new favorite
favorites-create = Make it
favorites-name = Name
favorites-songs = Songs
favorites-working-list = Working list
favorites-working-list-title = Songs waiting to be decided rather than filed
favorites-set-aside-title = A working list: where songs wait instead of being filed
favorites-rename = Rename
favorites-none-yet = No favorites yet.
favorites-note = A favorite is where a decision about a song is put; a package can be sourced from favorites. Mark one a working list for songs waiting to be decided rather than filed: the Songs page's Filed filter tells the two apart.
favorites-delete-confirm = Delete the favorite { $name }? Its songs stay in the folder.
favorites-imported = KaraokeMachine
favorites-imported-from = Imported from { $name }: change it in KaraokeMachine and import again.
favorites-imported-title = Imported from KaraokeMachine: change it there and import again.
said-made = Made.
said-renamed = Renamed.
said-deleted-one = Deleted.
said-now-a-working-list = Now a working list.
said-now-a-filing = Now a filing.

## Packages

packages-new = A new package
packages-name = Name
packages-name-placeholder = Piano songbook
packages-version = Version
packages-publisher = Publisher
packages-first-number = First number
packages-numbering = Songs are numbered from the first number, in the order they are added.
packages-create = Make it
packages-filling = Filling one
packages-filling-note = Add songs from the Songs page (its Package tab adds the ticked songs or every song a filter matches), or source a package from favorites on its own page and press “Add what is new”. Each song goes in with the parts the Builder suggests for it, scored with your rating.
packages-none-yet = No packages yet.
packages-from = From
packages-last-built = Last built
packages-never = never
packages-delete-confirm = Delete the package { $name }? Its songs stay; a file already built stays too.
package-back = ← Packages
package-find-songs = Find songs in no package →
package-id = Id
package-id-title = A package keeps its id across versions
package-tab-songs = Songs
package-tab-sources = Sourced from
package-tab-build = Build
package-advanced = Advanced
package-renumber = Renumber from { $number }
package-renumber-confirm = Number every song again, one after another from { $number }, in their order?
package-renumber-note = Closes the gaps removing songs left.
package-no-sources = No favorites yet: a package sourced from favorites takes in what is filed in them.
package-working-list = working list
package-no-favorites = Make a favorite on the Favorites page first.
package-every-list-is-a-source = Every favorite is a source already.
package-also-source-from = Also source from
package-add-new = Add what is new
package-add-new-note = Adds the songs filed in these favorites that are not in the package yet, numbered after the last. Nothing is taken out.
package-file = File
package-build = Build
package-build-note = Each song goes in with its suggested parts and its fixes, scored with your rating. A song that cannot go in stops the build, with every reason listed.
package-empty = No songs yet.
package-count = { $count ->
    [one] { $count } song
   *[other] { $count } songs
 }
package-number = Number
package-source-missing = No copy of its file is on the disk any more.
package-numbering-note = A number is yours: removing a song leaves a gap, which Renumber closes.
said-choose-package = Choose a package.
said-added = Added { $count ->
    [one] { $count } song
   *[other] { $count } songs
 }.
said-added-some = Added { $count ->
    [one] { $count } song
   *[other] { $count } songs
 } (the others were in it already).
said-nothing-new = Nothing new: every song filed there is in the package already.
said-no-match = No song matches the filter.
said-number-whole = A number is a whole number from 1.
said-numbered = Numbered.
said-removed = Removed.
said-renumbered = Renumbered.
said-source-added = Now sourced from { $name }. Press Add what is new to bring in its songs.
said-source-removed = No longer sourced from { $name }. The songs it put in stay.
said-say-where = Say where to write the package.
said-built = Built { $name } with { $count ->
    [one] { $count } song
   *[other] { $count } songs
 } into { $path }.

## Folders and duplicates

folders-all = All folders
folders-none = Nothing here yet. Scan the folder to count its songs.
folders-folder = Folder
folders-songs-title = Distinct songs at or under it
folders-suitability-title = Their mean suitability
folders-up = ← up
folders-files-here = files in this folder
folders-browse = Browse
folders-only-this = Only these songs
duplicates-heading = Near-identical songs
duplicates-none = No two songs play the same notes. A scan groups them as it reads.
duplicates-found = { $groups ->
    [one] { $groups } group
   *[other] { $groups } groups
 } of songs that play the same notes; { $hidden ->
    [one] { $hidden } version is
   *[other] { $hidden } versions are
 } set aside behind the best of each (the highest suitability, then the most copies on disk).
duplicates-nothing-to-judge = Nothing here asks to be judged: the Songs page lists the best version of each group, and its Every version box lists them all, to listen to both.
duplicates-every-version = Every version →
duplicates-look-again = Group them again
duplicates-look-again-note = From nothing, over every song as it is now.
duplicates-identical-heading = Identical files
duplicates-identical = Files with the same bytes are one song already: { $count ->
    [one] { $count } song has
   *[other] { $count } songs have
 } more than one copy on disk.
duplicates-more-than-one-copy = Songs with more than one copy →
said-grouped = Grouped again: { $groups ->
    [one] { $groups } group
   *[other] { $groups } groups
 }, { $hidden } set aside.
said-scan-groups = A scan is running: it groups them when it finishes.

## Lyrics

lyrics-contain = Words that contain
lyrics-part-of-a-line = part of a line
lyrics-how-it-matches = Every word must be in the song; accents and case do not matter.
lyrics-put-ticked-in = Put the ticked songs in
lyrics-file-them = File them
lyrics-type-a-line = Type a line, or part of one.
lyrics-none-indexed = No song has words yet. Scan the folder first.
lyrics-not-found = No song sings that.

## Scan

scan-reads = Reads every MIDI and KAR file under { $root }, suggests each song's parts and scores how well they separate.
scan-unchanged-skipped = Files unchanged since the last scan are skipped. “Read everything again” reads every file, for after a change to how songs are scored.
scan-changed = Scan for changes
scan-reanalyze = Read everything again
scan-last-run = Last finished { $when }
scan-never-run = Never scanned
scan-none-yet = No scan since the folder was opened.
scan-finished = Finished
scan-tally = { $found ->
    [one] { $found } song file
   *[other] { $found } song files
 } found · { $read } of { $total } new or changed read
scan-failed = { $count } could not be read
scan-stopping = Stopping…
scan-stop = Stop
scan-stop-title = Stop after the files being read now; what was read is kept
scan-stopped-early = Stopped early: what was read is kept, and the next scan carries on.
scan-steps = Steps
scan-step-looking = Looking for files
scan-step-reading = Reading new and changed files
scan-step-forgetting = Forgetting files that are gone
scan-step-grouping = Grouping near-identical songs
scan-step-folders = Counting the folders
step-not-needed = not needed
scan-browse-what-was-found = Browse what was found →
failures-heading = Files that could not be read
failures-count = Files
failures-reason = Why
failures-example = For example
failures-set-aside = Set aside
failures-set-aside-title = Set them aside: they stop counting as unreadable. The files stay on the disk.
failures-restore = Bring back
failures-dismissed = { $count ->
    [one] { $count } file set aside
   *[other] { $count } files set aside
 }
failures-still-here = They are still on the disk, and still read by every scan.
failure-unreadable = the file could not be read from the disk
failure-not-midi = not a MIDI file, or a damaged one
failure-no-notes = a MIDI file with no notes
failure-other = could not be read

## Settings

settings-this-folder = This folder
settings-publisher = New packages are published by
settings-default-tags = Tags offered before any song has them
settings-default-tags-placeholder = classical, slow, beginner
settings-out-folder = Packages are written to
settings-kept = These are kept in this folder's database, { $database }, so they travel with it. A relative folder is read from the root.
settings-test-play = Test play
settings-soundfont-note = Set PM_SOUNDFONT to a General MIDI bank, or start the Builder with --soundfont, to play with another bank.
settings-sound-ok = Test play uses the SoundFont set for it.
settings-play-heading = Where songs play
settings-play-on = The row's ▶ plays a song
settings-play-builder = here, in the Package Builder
settings-play-app = on the PianoMachine app, with its suggested parts, fixes and transpose
settings-app-port = PianoMachine's port
settings-app-note = Start PianoMachine on this computer and turn on Package Builder control in its Settings. The port is the one shown when this box is empty, unless --api-port moved it.
app-error-unreachable = PianoMachine is not answering at { $url }: start it and turn on Package Builder control in its Settings, or play here instead. ({ $why })
app-error-refused = PianoMachine would not play it: { $reason }
app-error-unexpected = Something other than PianoMachine answered ({ $status }): { $body }

# The song library packages are sent to (Settings, and Send on a package's page).
settings-library-heading = Song library
settings-library-none = Packages are sent to no song library yet. A song library keeps packages for every PianoMachine in the house: type its code or password, then pick it below or type its address.
settings-library-chosen = Send on a package's page sends it to { $name } at { $url }.
settings-library-forget = Stop sending to it
settings-library-code = Its code or password
settings-library-found = Found on the home network
settings-library-looking = Looking…
settings-library-address = Or its address
settings-library-use = Use this library
settings-library-note = The code is the six digits the library prints when it starts and shows on its own page on its computer, unless you chose a password there; a library on this computer needs neither. Packages go to a song library only: Play stays on this computer, and no app is sent a package.
discovered-none = No song library found yet. Is pm-library running on a computer on this network? Its address can be typed instead.
discovered-select = Use
discovered-already-set = in use
package-send = Send to { $library }
package-send-none = To send packages to a song library, choose it in
said-library-chosen = Packages will be sent to { $name } at { $url }.
said-library-forgotten = Packages are sent to no song library now.
said-sent-to-library = Built { $name } and sent it to { $library } at { $url }: { $report }
library-none-chosen = Choose a song library in Settings first.
library-say-where = Type a song library's address, or pick one found.
library-type-the-code = Type the code the library shows, or the password chosen on its page, and choose it again.
library-code-again = Type its code or password again in Settings.
library-error-unreachable = No song library is answering at { $url }: is pm-library running there? ({ $why })
library-error-an-app = { $url } is a PianoMachine app, not a song library: packages go to a song library only.
library-error-not-a-library = What answers at { $url } is not a song library.
library-error-another = Another song library answers at { $url } now; choose it again in Settings if it is the one you want.
library-error-wrong-code = The song library at { $url } refused the code or password.
library-error-too-many = The song library at { $url } refused too many wrong codes: wait a minute and try again.
library-error-refused = The song library would not take it: { $reason }
library-error-unexpected = The song library answered with something unexpected ({ $status }): { $body }
settings-locale-heading = Language of these pages
settings-locale-note = Remembered for this computer; until one is chosen, the browser's language is used.
settings-kmbuild-heading = Import from KaraokeMachine
settings-kmbuild-path = KaraokeMachine's .kmbuild
settings-kmbuild-songs = Of its songs
settings-kmbuild-names = The titles and artists typed there
settings-kmbuild-language = Their language
settings-kmbuild-notes = Their notes
settings-kmbuild-overwrite = Replace what is already set here, rather than only filling blanks
settings-kmbuild-favorites = Favorites
settings-kmbuild-reading = Reading its favorites…
settings-kmbuild-no-lists = It has no favorites.
settings-kmbuild-here = Here
settings-kmbuild-here-title = Its songs in this folder, of all it has in KaraokeMachine
settings-kmbuild-imported = imported before: its songs are replaced
settings-kmbuild-taken = a favorite made here has its name
settings-kmbuild-none-here = none of its songs are here
settings-kmbuild-import = Import
settings-kmbuild-note = Songs are matched by their bytes, so a song is found whatever its folder or file name. Only what a person typed comes over, and the .kmbuild is only read. Imported favorites follow KaraokeMachine's: they cannot be changed here, and importing again replaces the songs of each one ticked, and its name if it was renamed there. A list not ticked is left as it is.
said-kmbuild-none = Give the path of a KaraokeMachine .kmbuild.
said-kmbuild-nothing = Choose something to import: a field of the songs, or a favorite.
confirm-kmbuild-overwrite = Replace the titles, artists, languages and notes set here with KaraokeMachine's, where it has one?
said-kmbuild-songs = { $renamed ->
    [0] No song renamed
    [one] One song renamed
   *[other] { $renamed } songs renamed
}, { $languages ->
    [0] no language set
    [one] one language set
   *[other] { $languages } languages set
}, { $notes ->
    [0] no notes
    [one] one song's notes
   *[other] { $notes } songs' notes
}{ $missing ->
    [0] .
   *[other] ; { $missing } songs there are not in this folder.
}
said-kmbuild-languages-refused = { $count ->
    [one] One language was not a language code, and was left out.
   *[other] { $count } languages were not a language code, and were left out.
}
said-kmbuild-favorites = { $made } favorites imported, { $updated } brought up to date, { $filed } songs filed{ $missing ->
    [0] .
   *[other] ; { $missing } of their songs are not in this folder.
}
said-kmbuild-taken = Not imported, because a favorite made here has the name: { $names }.
said-kmbuild-gone = No longer in KaraokeMachine, kept here until deleted: { $names }.
said-kmbuild-empty = { $count ->
    [one] One favorite was left out: none of its songs are in this folder.
   *[other] { $count } favorites were left out: none of their songs are in this folder.
}

## What the database refuses, in words

refused-no-folder = No folder is open: open one first.
refused-busy = The folder is busy (a scan is writing): try again in a moment.
refused-favorite-name = A favorite needs a name.
refused-favorite-taken = There is already a favorite called { $name }.
refused-favorite-imported = { $name } was imported from KaraokeMachine and cannot be changed here: change it there and import again.
refused-favorite-km-prefix = A favorite made here cannot start with { $prefix }: that is how imported ones are told apart.
refused-not-kmbuild = { $path } is not a KaraokeMachine .kmbuild.
refused-no-song = There is no song { $id }.
refused-tag-name = A tag needs a name.
refused-package-name = A package needs a name.
refused-no-package = There is no package { $id }.
refused-number-from-one = Numbers start at 1.
refused-number-taken = Number { $number } is already taken.
refused-not-indexed = { $path } has not been curated yet: it holds no .pmbuild.
refused-not-a-folder = { $path } is not a folder.
refused-newer = This .pmbuild was written by a newer Package Builder (schema { $schema }); update this one.
build-refused = The package was not built:
build-no-songs = the package has no songs
build-no-parts = it has no parts
build-no-file = no copy of its file is on the disk any more
build-other = { $reason }
