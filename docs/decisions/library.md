# The song library

A home with PianoMachine on a computer, a tablet and a television puts every package on every one
of them, and the television can only be given one over the network. These decisions put one copy
on one computer instead. They follow KaraokeMachine's
[`The library server`](https://github.com/rrgmc/karaokemachine/blob/master/docs/decisions/library.md)
where its reasons hold here, and say so where they do not. How it is built is in
[`library.md`](../architecture/library.md).

## One library serves every device in the house

**`pm-library` holds packages, and a PianoMachine on the home network can take songs from it**
(2026-12-15, the person's). A package added once is on every device that uses the library,
including a television, where adding anything else is hard.

- **A program of its own, with no screen and no sound**, as KaraokeMachine's `km-library`: it
  needs packages, the API's guard and the admin page, and nothing that draws or plays, so it runs
  on a desktop in another room or a box with no monitor, and opens no audio device.
- **For the home network only**, on the judgment
  [`The app has an API on the home network`](interface.md#the-app-has-an-api-on-the-home-network-on-every-platform)
  already makes. It listens on every address, on **port 7372**, the next free one of
  [PianoMachine's block](repository.md#pianomachine-never-uses-karaokemachines-ports).
- **It takes the app's routes for packages, with the same meaning**: `GET /api/v1/packages` lists
  them, and `POST /api/v1/admin/packages/upload` adds them. It adds `DELETE
  /api/v1/admin/packages/{id}`, KaraokeMachine's path, since a library is where a package is
  taken away from every device at once. The admin page sends a package to a library as it sends
  one to an app. *Changed 2026-12-15:* the Package Builder sends packages to a library and to no
  app, from *Send* on a package's page, to the library chosen in its Settings
  ([the decision](curation.md#the-builder-sends-packages-to-a-song-library-never-to-an-app)); it
  never sent one to an app, whose ▶ Play reaches the app on the same computer only.
- **Sound banks stay on each device**, as in KaraokeMachine: a device needs its bank before its
  first note, including on an evening when the library is off, and a bank is chosen per device.

## A device shows its own songs and the library's together

**A device that uses a library lists its own packages and the library's in one song list; a
package on both is listed once, as the device's own** (2026-12-15, the person's). *This is where
PianoMachine parts from KaraokeMachine*, whose machine takes its songs from its own folders or
from one library, never both.

- **Why KaraokeMachine chose one or the other, and why it does not hold here**: there a package's
  bank and a song's number must be the same on every machine, and two sources would be two
  allocators over one catalog. PianoMachine has no numbers and no banks; a song is known by the
  hash of its file, so Recent, the favorites and a song's views name the same song wherever it came
  from.
- **The device's own copy wins** over the library's, silently: it is the one the person put there,
  and two copies of one package are not a problem to report.
- **One library at a time.** A second would be a second set of duplicates to settle for no use
  a home has.
- **Choosing or leaving a library takes effect at once**, with no restart: nothing is renumbered, so
  the song list is read again, as when a package is added. *KaraokeMachine waits for the next
  start, for the numbers' sake.*

## A device copies the library's packages whole

**A device keeps a copy of every package of the library, in a folder of its own, and plays them
from there** (2026-12-15, the person's). *KaraokeMachine copies the catalog and fetches a song when
it is queued*; here the packages are copied, with `sm-mirror`, as KaraokeMachine copies its
wallpaper packs.

- **Why**: a package is MIDI files and words, a few megabytes for a songbook. A whole copy plays
  every song with the library switched off, opens a song with no wait on the network, and needs no
  second catalog, cache or fetch: the copied folder is read as another package folder.
- **The copy is the library's, and follows it**: a package added there arrives, one replaced is
  replaced, one taken away goes. A copy is changed all at once or not at all, so a library that
  stops answering mid-copy leaves the copy as it was.
- **When**: at the start, when the library is chosen, and every five minutes while the app runs.
  The song list is read again only when something arrived or went.
- **A library that does not answer leaves the copy in place**: every song still plays. Absence is
  never evidence that a package went away, as in KaraokeMachine.
- **The copy is in `library/<library id>/` in the data folder**, with the token, and nothing of the
  library is written anywhere else. **Leaving the library deletes it**: the packages are the
  library's, and the room is the device's.

## A device is put on a library from its admin page

**The admin page's Songs tab has a *Song library* card: the library in use, the libraries found on
the home network, an address box, and *Stop using it*; the app's Settings show which library is in
use** (2026-12-15). Every device has the admin page, including a television from a phone; the
app's own screen chooses too, as the next section says.

- **A library is asked before it is chosen, and nothing is written for one that refuses.** It must
  answer `/discover` as a song library; one picked from the list must answer with the id it was
  found under, so a different library at that address is never taken, as in KaraokeMachine.
- **A device anchors on the library's id**, and follows it to a new address, by the rule the
  remote already keeps for an app.

## The app's own screen chooses an open library; one with a read password is the admin page's

**Settings' *Song library* row opens a list of the libraries found on the home network
(`_pmlibrary._tcp`, by the finder the remote and the admin page use): an open library is chosen
with one press, and *Stop using it* is there too. A library with a read password is not chosen on
the screen: the list marks it, and a press says to choose it on the admin page** (2026-12-15, the
person's).

- **No password is typed on the screen.** A television's remote has no letters to type one with,
  and the on-screen keyboard exists only on a touch screen; the admin page already takes the
  password, on a phone or a computer that has a keyboard.
- **Choosing asks the library first, as the admin page's choice does**, by the same code, on a
  thread of its own: the screen never waits on the network. The list says it is asking meanwhile,
  and says why when the library refuses; a library whose advert did not say it has a read password
  is sent to the admin page when it asks for one.

Settled while building it (2026-12-15):

- ***Stop using it* asks nothing more**, as the admin page's does not: the copy it deletes comes
  back whole when the library is chosen again.
- **The list is reached where Settings is**: a computer's and a tablet's screens. A television's
  remote passes over Settings ([the
  decision](interface.md#on-a-television-the-remote-plays-the-song-and-reaches-practice-and-the-views)),
  and a phone's sheets have no General section, so those choose on the admin page as before.

## A library's read password is optional; changing it always needs its code

**Reading a library's packages is open unless its owner sets a read password; adding and removing
them always needs its code** (2026-12-15), as KaraokeMachine's.

- **The code is the app's kind**: six digits the library makes at its first start, asked for and
  counted as the app's are, so the admin page and the Package Builder give it the same way. A
  library has no screen, so it prints the code to its console and its log at every start, and on
  its own page to a browser on the same computer. Seeing the computer the library runs on is its
  equivalent of being in the room.
- **The read password** is set on the library's page. A device given it signs in once and keeps
  only the token it gets back, in the library's folder; the password is written nowhere. A token the
  library stops taking is said on the card, which asks for the password again.

## The library's code may be a password of its owner's

**The six digits that change a library may be replaced by a password its owner chooses, on the
library's page, by the same rule and the same route as [the
app's](interface.md#a-password-of-ones-own-set-on-the-admin-page). `pm-library --reset-password`
makes a new code when it is forgotten** (2026-12-18, the person's: a library on a box with no screen
should have a password they set, not one read from a log).

- **Never printed**: a library with a chosen password prints at each start that it asks for one,
  never which, and its page on its own computer shows none either.
- **The way back in is the library's own computer**, as the app's is its own screen. The page opened
  there asks for nothing and takes another password; for a box with no browser there is the command
  line, under KaraokeMachine's name for it. A New code button on the page would add nothing: whoever
  could press it can already choose a password.
- **`--reset-password` makes the code and exits** rather than serving, as `--autostart` does, so it
  works beside a service or a container that holds the port. The library is then started again.
- **The read password stays apart**: it opens the copy to devices, and this one changes the library.

## The library advertises under a name of its own

**`_pmlibrary._tcp`, not `_pianomachine._tcp`**, so the remote's list never offers a library as
an app to play; and **`/discover` says `app: "pm-library"`**, so a tool given an address knows
what it is talking to, as in KaraokeMachine. The TXT records are the app's, with `auth` saying
whether reading needs a password.

## The library's page is a page of its own, in the admin page's look

**The library serves a small page of its own, with a Library and a Songs tab**: its name, its
addresses, its counts and its read password; and its packages, added, listed and taken away. It
looks like the app's admin page (`sm-web-static`'s stylesheet and toasts) and adds a package the way
it does, a file picked or dropped, sent to the same route.

*Since 2026-12-18 it is drawn in the admin page's [settings
window](interface.md#the-admin-page-is-drawn-as-a-settings-window-as-karaokemachines-owners-page),
its two tabs in the sidebar, with the admin page's own stylesheet; it is still a page of its own.*

*Changed 2026-12-15, while building it:* it was to be the app's admin page with fewer tabs. That
page is one script over the app's whole API, laid out as the app's screen, and would have needed a
second mode at every turn for a host with no song, no Stage and no panels; the library's few cards
are a fraction of its size on their own. What the person meets is the same: a page in the same look
whose Songs tab sends packages as the admin page does.

## On a desktop the library lives in the icon bar; it can start at sign-in; Linux gets a package

**As KaraokeMachine's, for its reasons** (2026-12-15): on Windows and macOS an icon in the bar with
the page in a window, which closing leaves running and *Quit* stops; `pm-library --autostart on`
and `off` owning the sign-in registration, offered by the setup and the page; on Linux no icon, and
a `pianomachine-library` `.deb` of its own with a systemd unit installed disabled. Built after the
core; on Linux the tarball and the portable copy carry the program as well, for a computer that is
not Debian's.

**Closing the window leaves the library running.** A program somebody thinks they closed should not
go on running unseen, but the library is the opposite case: a service the devices in other rooms
depend on for the whole evening, and somebody closing its window wants it out of the way, not gone.
The icon is there from the first start, so it is never running unannounced, and *Quit* on its menu
stops it. **On Linux it runs without an icon or a window**: the tray's only backend there links the
libraries the desktop builds refuse, and the page is reached in a browser at the library's address.

**A library with no icon stops cleanly when asked** (2026-12-18), as KaraokeMachine's: SIGTERM,
which `systemctl stop` and `docker stop` send, or Ctrl-C at its console, withdraws its
announcement and then stops the server, which lets the requests in flight finish, as *Quit* does.
Until then it handled no signal: under systemd it ended with no goodbye on the network, and as
PID 1 in a container it ignored the signal until `docker stop` killed it.

### The library can start when its owner signs in

**A library that has to be started by hand is off on the evening it is needed** (2026-12-15). So
the setup and the library's page offer to start it at sign-in, and it starts to its icon with no
window.

**The program owns the registration, and everything else asks it.** `pm-library --autostart on` and
`off` make and remove it, as `--register` owns the file associations the Windows setup asks the app
and the Builder for. The setup and the page's switch both go through it, so there is one definition
of what "starts at sign-in" writes and one way to take it back. Uninstalling removes it.

| Platform | What it writes | Where it is offered |
|---|---|---|
| Windows | a value under the current user's `Run` key | a task in the setup, unticked by default, and the page |
| macOS | a login item through `SMAppService` | the page, and once at the first start |
| Linux | a systemd unit the `.deb` installs, disabled | `systemctl enable`, named in the guide |

**The Windows setup's task is unticked** (2026-12-17; it was ticked, as KaraokeMachine's). The
library is part of the full install, so a ticked task left a library running at every sign-in for
somebody who only wanted the app. Starting it at sign-in is a choice its owner makes: in the setup,
or on its page. An upgrade keeps whatever the last install chose, as Inno Setup does for every task.

**The Windows setup's finish page does not offer to start the library.** It is an advanced program,
and that page is read by somebody who wants the app. The sign-in task starts it at the next sign-in,
and the Start menu starts it now.

**On macOS the setup cannot do it.** The `.pkg` installs as root, and a login item belongs to one
user and is registered by the app itself. So the first start asks once.

**On Linux it is a service, not a login.** The computer a library runs on there may have nobody
signing in, so it starts with the computer. The unit ships disabled, because installing a package
should not by itself open a port on the network.

**The switch reads the registration, not a setting.** Whether the library starts at sign-in is a
fact the operating system holds, and the owner can change it there too (Task Manager's Startup tab,
macOS's Login Items). A copy in `settings.json` would be a second answer that could disagree.

**The switch is *Start when I sign in*, on the Library tab of the library's own page**, in that
page's look rather than KaraokeMachine's card. Where the library's computer has no sign-in to start
at, the switch is not drawn, and the sentence saying what to do instead is.

**What the registration starts is the run that made it.** On Windows the `Run` value is the windowed
`pm-library` with `--background`, which starts it to its icon, and with the `--data-dir` and `--port`
of the run that registered, so the same library starts on the same port. A value Task Manager
switched off counts as off. A macOS login item takes no arguments, so the app tells a login launch
apart by its own launch event. **On Linux `--autostart` registers nothing**: it names
`systemctl enable` and exits with an error, so a script that expected a registration notices.
