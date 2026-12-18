# The song library's page, in US English: what `pm-library` says. Every other catalog holds exactly
# these keys (`page.rs`'s tests). A blank to fill is written `%name%`, which the page's script fills.

page-title = Song library
js-unreachable = The song library is not answering. Is it still running?

## The tabs
tab-library = Library
tab-songs = Songs

## The code
login-title = The code or password
login-hint = Type the password chosen on this page or, if none was, the six digits the song library printed when it started: in its console, in its log, or on this page opened on the computer it runs on. This browser remembers it.
login-send = Go on

## The Library tab
about-title = This library
about-counts = %packages% packages, %songs% songs.
about-addresses = A PianoMachine on the home network reaches it at:
about-code = Code:
about-code-hint = Shown only on the computer the library runs on. Type it on another device to change the library from there.
about-version = Version %version%
name-title = Its name
name-save = Rename
name-saved = Renamed.
read-title = Who may read
read-opened = Anyone on the home network may read this library's songs.
read-closed = Reading needs the read password. A PianoMachine asks for it once.
read-new = New read password
read-set = Set the read password
read-set-done = The read password is set. Every PianoMachine using this library asks for it again.
read-open = Open reading again
read-open-done = Anyone on the home network may read this library again.

## Who may change it: the code the library made, or a password of its owner's
password-title = Who may change it
password-made = Whoever has the code this library made.
password-made-hint = Six digits, printed when the library starts. Choose a password of your own here instead.
password-own = Whoever has the password you chose.
password-own-hint = Forgotten? Open this page on the library's computer, which asks for none, and choose another. Or run pm-library --reset-password there and start the library again.
password-new = New password
password-again = The same again
password-rules = At least 4 letters, digits or signs, with no space or accent
password-mismatch = The two passwords are not the same
password-set = Change
password-set-done = Password changed: every other browser and Package Builder asks for it.

## Starting at sign-in
autostart-title = Start when I sign in
autostart-hint = Starts this library to its icon in the bar whenever you sign in on its computer, so it is there for every PianoMachine without being started by hand.
autostart-on = On
autostart-off = Off
autostart-approval = macOS is waiting for you: allow PM Library in System Settings, under General, Login Items.

## The Songs tab
songs-send = Send packages
songs-send-hint = Packages (.pmpkg): pick them, or drop them here. Every PianoMachine using this library gets them.
songs-add = Add packages
songs-pick = Pick files
songs-sending = Sending…
songs-none = This library holds no packages yet.
songs-row = %songs% songs · %version%
songs-remove = Take away
songs-remove-sure = Take away from every device?

## Refusals, by their code
error-bad-request = That could not be read. Try again.
error-code-needed = Type the library's code or password.
error-wrong-code = That is not right.
error-too-many-tries = Too many wrong tries. Wait a minute and try again.
error-forbidden = The song library refused that from this page.
error-local-only = That is changed only on the library's own computer.
error-not-found = The song library does not know that.
error-unknown = That is no longer in the song library.
error-not-taken = Only packages (.pmpkg) can be sent.
error-too-large = That file is larger than the song library takes.
error-no-song = A song library has no song open.
error-rejected = The song library could not take that.
error-unavailable = The song library cannot do that now. Try again in a moment.
error-password-needed = That needs the read password.
error-internal = Something went wrong in the song library.
