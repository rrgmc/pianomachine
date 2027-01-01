# The repository itself

> Product decisions, each with the reasoning that produced it: what the product must do, and why
> it is that way. Part of [`docs/decisions/`](README.md); how the thing is built is in
> [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md).

## How the documents are organized

**The documents follow KaraokeMachine's layout** (2026-11-30), each answering one question:

- [`docs/decisions/`](README.md): why something is the way it is. Authoritative.
- [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md) and [`docs/architecture/`](../architecture/): how it
  is built, and what was found building it.
- [`docs/research/`](../research/): investigations; findings, never commitments.
- [`docs/plans/`](../plans/): what is being built, in which milestones. A plan is deleted in the
  change that finishes it, once what it found has moved to the architecture notes and here.

It replaced a single spec, `docs/specs/pianomachine-v1.md`, which mixed all four. A spec is fine for
settling a design; once code exists, the decisions outlive it and the plan does not.

## The README is for the people who use it

**[`README.md`](../../README.md) speaks only to someone who installs and plays PianoMachine; building
it is in [`BUILDING.md`](../../BUILDING.md)** (2026-12-01), as in KaraokeMachine. The README's
commands are the installed programs' (`pianomachine`, `pm-package-builder`, `pm-pack`), never
`task` or `cargo`; the toolchain, the Taskfile, the `midi` feature, the release scripts and where a
build has been checked are in `BUILDING.md`. A user reading the front page should not have to skip
past instructions written for someone else.

**The README is short; the [user guide](../GUIDE.md) has the detail** (2026-12-02). The README says
what PianoMachine is, shows it in screenshots, installs it and gets a song playing, in a page; every
feature, key and option is in `docs/GUIDE.md`. A change a user would notice updates the guide, and
the README too when it changes the summary. The screenshots show only public-domain songs, written
for them, and are drawn with `--screenshot` with `PM_DATA` pointed at a trial folder, so no one's
own packages show.

**The README's pictures are drawn by a script from songs kept in the repository** (2026-12-04).
`task screenshots` (`tools/dev/screenshots.sh`) draws them on any machine from
`tools/dev/screenshots/`: public-domain tunes written for the pictures as small MIDI files, and
the `pm-pack` spec that packs them. The songs are the source rather than a built `.pmpkg`, so a
song can be changed or added and the package made again; they are a few kilobytes each.
`--screenshot` writes a PNG itself, the same bytes for the same screen, so a redraw that changes
nothing leaves the tree clean.

**Feature pull requests leave the README's pictures alone; a pull request of its own redraws
them** (2026-12-09). A PNG cannot be merged, and nearly every change to the screen redraws the
same pictures, so two such pull requests open at once always conflicted on them, and the merge
queue cannot settle a conflict: one had to be merged by hand and checked again. The pictures were
already falling behind master meanwhile, as most changes did not redraw them. Now a feature
changes no file in `docs/images` and not the README text that describes them (their alt text and
captions); every so often, or before a release, one pull request runs `task screenshots` and
commits every picture that changed, with that text. A new picture or song for them is that kind of
pull request too.

## The website is a page per language that sends readers to the release and the guide

**PianoMachine has a website at <https://rrgmc.github.io/pianomachine/>: one hand-written page per
language in [`site/`](../../site/README.md), English at the root and Brazilian Portuguese at
`pt-BR/`, published by GitHub Actions** (2026-12-12), as KaraokeMachine's is. It is for the same
reader as the README, someone deciding whether to install PianoMachine, who should not have to read
a repository's front page to find out: what it is, the screenshots, what each platform gets, the
keys to start, and two buttons, **Download** and **Read the guide**.

- **The two languages are the app's.** Each page is whole and written in its own language, since
  a page's sentences carry their own emphasis; each links the other by that language's own name.
  `tools/dist/site.sh` refuses two pages that differ in their sections, pictures or links out.
- **The guide is linked, not copied.** [`docs/GUIDE.md`](../GUIDE.md) stays the one user guide, read
  on GitHub, so nothing on the site goes stale against it. KaraokeMachine renders its manual onto
  its site with mdBook from chapter files; PianoMachine's guide is one file, and rendering it would
  mean a pinned mdBook and splitting the guide for a gain of looks alone. The guide and the links out
  are English, and the Portuguese page says so beside them.
- **One download link, the release page**, because a file's name carries its version; the page's
  table says what each platform gets, as the README's does, and links none of the files.
- **The sample music packs are a plain link** (2026-12-27) to
  <https://karaokemachine.cc/pianomachine>, as in the README, so that a reader with no MIDI files has
  something to play. Nothing here says that the site is affiliated with PianoMachine. Its page is
  linked rather than its files, whose names carry a version.
- **The pictures are the README's**, staged from `docs/images` by the script and never committed a
  second time, so `task screenshots` redraws both, and a redraw republishes the site.
- **No request to another server** (no font, no CDN, no analytics) and **no absolute path**, since
  the site is served one segment down; the script refuses both. **One exception** (2026-12-22): the
  badge of the app's listing on Claude AI Directory, in the footer. The directory lists an app for
  free only when its site loads the badge from there; a copy of the image, or the badge in the
  README, was refused. A reader's browser therefore asks that server for one picture. The script
  allows that one address and nothing else.
- **The palette is the app's** (`sm_ui::Theme::DARK`, the icon, the note colors), so the screenshots
  sit in the colors they were drawn in.

A change a user would notice updates the site when it changes what the page says, as it updates the
README's summary; most changes touch only the guide.

## The order things are built in

**Something playable first, packages once parts are proven** (2026-11-30). The milestones are in
[`docs/plans/v1.md`](../plans/v1.md).

## The song corpus is used, never copied

**A large local library of MIDI and KAR files is used to test parsing, playback and parts, and none
of it is committed** (2026-11-30). It is not redistributable and far too large. When a file exposes a
bug, a minimal synthetic fixture that reproduces its shape is added instead. No committed file names
where the library is, or anything else about the machine it is on.

## The code mirrors KaraokeMachine's

**A new piece of PianoMachine that has a KaraokeMachine counterpart takes that counterpart's
shape** (2026-12-01): the same crate split, folder placement, module names, type and function
names, route paths, page structure and stack wherever they mean the same thing, with `pm-` for
`km-`. KaraokeMachine's `crates/song/km-curation` (the database, the scan, the package writer) is
PianoMachine's `crates/song/pm-curation`; its `tools/cmd/km-package-builder` (server, handlers,
views, askama templates, htmx, `static/style.css`, `ui.js`, the desktop window) is
`tools/cmd/pm-package-builder`; its `km-package-builder.kmbuild` SQLite database in the curated
root is `pm-package-builder.pmbuild`.

The two products' tools are used alike by the same person, so they should work alike; the code is
[copied from KaraokeMachine](foundations.md#code-from-karaokemachine-is-copied-not-shared) rather
than reinvented, and a copy that keeps its shape stays easy to compare with the original. A piece
that ends up the same in both can later be extracted into a crate both use. Nothing is shared yet.

Where PianoMachine's domain differs, it departs, and keeps KaraokeMachine's names for whatever
remains the same: parts and how well they separate instead of lyrics and their sync, no karaoke
machine to reach, one package file instead of volumes.

The rule applies to new work and to code being ported; existing crates are not moved for it. The
first, spec-based builder was renamed `pm-spec-editor` and kept for editing a song's parts, so that
`pm-package-builder` is free for the tool shaped like KaraokeMachine's; it is
[retired](curation.md#the-spec-editor-is-retired) now that the Builder edits parts.

## What is copied from KaraokeMachine is listed

**Every piece copied or ported from KaraokeMachine is listed in
[`architecture/from-karaokemachine.md`](../architecture/from-karaokemachine.md), with what changed**
(2026-12-01), updated in the same change as the copy or as a change that moves it further from the
original. Copies drift silently; the list is what tells which ones still track KaraokeMachine, and it
is where a library shared by both products would start.

## The Android shell is Kotlin, in KaraokeMachine's layout

**The Android project takes KaraokeMachine's layout and names (`ports/machine/android`,
`tools/port/machine/android`, `MainActivity` over SDL's activity, Cargo building the native side
and Gradle only packaging it), and is written in Kotlin with the Kotlin DSL and a version catalog,
where KaraokeMachine's is Java and Groovy** (2026-12-07). It departs from
[the mirroring rule](#the-code-mirrors-karaokemachines) in the language only: the person's Android
projects are Kotlin, built the same way everywhere (AGP 9, JDK 21, versions in
`gradle/libs.versions.toml`, the version from the release), and the shell is small enough that the
language costs little when it is compared with KaraokeMachine's. SDL's own Java is vendored as it
is, as KaraokeMachine's is.

## Everything is written in US English

**The app's text, the code's identifiers (types, functions, variables, modules, files, flags), its
comments and the documents are all in US English** (2026-12-01): `color`, `center`, `canceled`,
`license` (the noun), `-ize`, not `colour`, `centre`, `cancelled`, `licence`, `-ise`.

One spelling throughout keeps search and naming predictable, and the app's users read US English.
This overrides [mirroring KaraokeMachine's names](#the-code-mirrors-karaokemachines) where
KaraokeMachine spells a word the UK way: the code takes the US spelling. A name on the wire stays
as KaraokeMachine writes it, so packages remain shared: the fix `recentre_bend` in a package's
JSON is `Fix::RecenterBend` in the code. A UK spelling a user may already type is still accepted,
such as `--colours` beside `--colors`.

## PianoMachine never uses KaraokeMachine's ports

**Every port PianoMachine listens on by default is in 7370–7379, and none is ever one of
KaraokeMachine's** (2026-12-01). KaraokeMachine takes 8177–8182 for its own programs (the machine,
the Package Builder, the remote, `km-admin`, the simple builder, song sync) and x77–x81 in every
hundred from 8200 up for its checkouts and worktrees, so the whole 8100–8999 range is left to it.
PianoMachine's own trial runs take x70–x79 from 7400 up; see
[below](#trial-runs-keep-off-the-persons-own-ports-and-data).

| Port | Program |
|---|---|
| 7370 | The app's API (`pm-api`), on the loopback address |
| 7371 | The Package Builder (`--port 0` for any free one) |
| 7372 | The song library, `pm-library` ([the decision](library.md#one-library-serves-every-device-in-the-house)) |
| 7373–7379 | Free, for PianoMachine's next listeners |

The two apps are run on the same computer by the same person, often both at once; a shared port
makes the second one fail to start, and worse, lets a tool aimed at one reach the other. A new
listener takes the next free port in the block, and this table, in the same change.

**The Package Builder listens on 7371, not on any free port** (2026-12-01; it took any free one
before). It opens its own page, so nobody has to know the address, but a fixed one can be
bookmarked, is the same in every run's log, and is where KaraokeMachine's builder puts its own:
one past its app. A second builder started while one runs fails to start, saying so, rather than
opening a second copy of the same database on another port.

## Trial runs keep off the person's own ports and data

**The defaults in 7370–7379 are the person's own runs; a run started to try a change, from a
checkout or a worktree, never uses them** (2026-12-01), as in KaraokeMachine. Each checkout owns a
hundred from 7400 up, and its last two digits name the program as the default block does:

| Checkout | App API | Package Builder |
|---|---|---|
| The main checkout | 7470 | 7471 |
| Worktrees, in `git worktree list`'s order | 7570, 7670, 7770, 7870, 7970 | 7571, 7671, 7771, 7871, 7971 |

```sh
PM_SETTINGS= task run -- --api-port 7570        # or --no-api when nothing plays on it
PM_PACKAGE_BUILDER_RECENT= task builder DIR=local/trial -- --init --port 7571
```

A trial run writes none of the person's state either. `PM_PACKAGE_BUILDER_RECENT` set and empty
keeps the builder's recent list untouched, and the builder curates a folder made for the trial (a
copy, or one under `local/`), never one the person curates: its database is in the folder, so a
trial there changes their work. Its Play goes to the trial app by its address on that folder's
Settings. `PM_SETTINGS` set and empty keeps the app's `settings.json` untouched (2026-12-01; the
app kept no settings until then). `PM_DATA` names another data folder, so a trial reads none of the
person's packages and downloads into none of their folders (2026-12-02), and keeps its views and
the songs' last setups in `Views` and `Last` there rather than in the person's documents
(2026-12-13; a trial saving a view wrote into their own views folder until then).

A person runs both apps, and their own copies of these tools, while sessions try changes in
several worktrees at once; a trial on a default port either fails to start beside their run, or
takes the port and has their tools talk to a build under test.

## Agent instructions live in AGENTS.md

**The instructions for coding agents are in `AGENTS.md`; `CLAUDE.md` holds only `@AGENTS.md`**
(2026-12-05). Several agents work in this repository (Claude Code, Codex and others); `AGENTS.md`
is the name they read, and Claude Code reads `CLAUDE.md`, which imports it. One file means the
rules never drift between agents. Machine-local notes stay in the gitignored `CLAUDE.local.md`,
which `AGENTS.md` points every agent to.

## Code only one platform compiles is a file named for it

**What only one platform compiles lives in a file of its own, named for the platform:
`windows.rs`, `macos.rs`, `linux.rs`, `android.rs` or `ios.rs`** (2026-12-07), beside or below the
shared file that declares it (`#[cfg(windows)] mod windows;`, or `#[path = "platform/windows.rs"]`
when the module has another name). A build script's Windows step is `build/windows.rs`. **What
every other platform does instead is `other.rs`**, beside it, even when it is a line: the shared
file keeps only the `#[cfg]` declarations and calls into the module, never a `#[cfg]` item or
statement of its own (2026-12-07). Code only the two phones compile is named for what it is
(the apps' `phone.rs`) and listed in both components. A `cfg!(...)` expression stays where it is:
every platform compiles all of its branches, so a Linux build checks them.

CI reads the names: `platforms` in `ci.yml` runs the Windows or macOS job when a pull request
changes a file of that platform, and the Android and iOS components take their files, so a change
only they compile skips the Linux build. An Android one runs the `android` job instead, clippy
over the native library for both ABIs, and an iOS one the `ios` job, clippy over the static
library for the device on a Mac; every full run has both (2026-12-15): the 1.24.0 release failed
on an Android-only file that no CI job had compiled. One pattern per platform (`*/windows.rs`) covers every
crate, so a new platform file needs no new rule. A change to how a shared file calls them carries
the label `ci:full`. Code two desktops share and nothing else compiles (the Package
Builder's window, `desktop.rs`) is named on both lines.

This departs from [KaraokeMachine's layout](#the-code-mirrors-karaokemachines), which keeps platform
modules inline; each copy that moved says so in
[`from-karaokemachine.md`](../architecture/from-karaokemachine.md).

## Master is reached through pull requests that pass CI

**Every change reaches `master` through a pull request, merged with a merge commit once the `CI ok`
check passes on a branch up to date with `master`** (2026-12-05), as in KaraokeMachine. A ruleset
on the default branch enforces it, for everybody: no direct pushes, no force pushes, no deletion.
`.github/workflows/ci.yml` runs what `task check` runs. Pull requests build on Linux only, and
Windows and macOS run on every push to `master` and on changes to the workflows, the toolchain pin
or the lockfile, since CI time is the main cost and those two catch little a Linux build misses.
Docs-only and version-only changes build nothing; the iOS app is built only by `release.yml`.

**Windows and macOS also run in the merge queue and on every release tag, and on a pull request
that changes code only that platform compiles** (2026-12-07). The queue is the last run before a
change reaches `master`, so a fault on one platform stops there rather than after the merge; and
`release.yml` calls `ci.yml` on the tag and fills the draft only when it passes, so nothing is
released that the full CI has not seen. The label `ci:full` runs every platform on one pull
request.

Until then the repository merged locally and had no CI, which let a break on one platform reach
`master` unseen until the next release built it.

**While many pull requests wait to merge at once, they go through GitHub's merge queue**
(2026-12-07). Several sessions opening pull requests together each had to update their branch and
run CI again whenever another one merged first. The queue tests one group at a time, of up to five
pull requests, and merges the group when its newest commit passes `CI ok`, so branches no longer
need to be up to date. `merge-queue` in `.github/personal-rules.yml` records whether it is on;
`/personal-rules:merge-queue off` turns it off once the pace settles.

**A push to `master` no longer builds macOS and iOS; a daily run does** (2027-01-01). This replaces
the macOS part of the rule above. The queue has already built that commit on every platform, so
another macOS run finds nothing new. Linux, Windows and Android still build on the push, which keeps
their caches fresh. The daily run keeps those of macOS and iOS fresh, and builds nothing on a day
when no code reached `master`. `queue-cleanup.yml` cancels the runs that
the queue abandons after a failure, and the Actions variable `CI_PAUSED` can pause CI.
