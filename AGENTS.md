# PianoMachine

A Rust + SDL3 app for learning to play songs from MIDI/KAR files, on any instrument, alone or in a
band's rehearsal.

**This file is conventions and pointers, and stays short**; the detail lives in the documents below.
It is the instructions for every coding agent; `CLAUDE.md` only imports it, so edit this file.
Machine-local facts (the song corpus, a SoundFont) are in `CLAUDE.local.md` when present: read it,
and never copy it into a tracked file.

## The documents, and which answers what

| Read this | To answer |
|---|---|
| [`docs/decisions/`](docs/decisions/) | why something is the way it is, [indexed](docs/decisions/README.md) |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) + [`docs/architecture/`](docs/architecture/) | how it is built, and what was found building it |
| [`docs/plans/`](docs/plans/) | what is being built, in which milestones |
| [`docs/research/`](docs/research/) | investigations: findings, never commitments |
| [`README.md`](README.md) | the front page, for end users: what it is, screenshots, installing it |
| [`docs/GUIDE.md`](docs/GUIDE.md) | the user guide: every feature, key and option |
| [`BUILDING.md`](BUILDING.md) | building, running from source, testing and packaging |
| [`site/README.md`](site/README.md) | the website, rrgmc.github.io/pianomachine: its rules, and `task site` |

1. **A new product decision gets an entry in [`docs/decisions/`](docs/decisions/)**, in the file for
   its area, with its reasoning and date; so does a changed requirement. Never record one only in
   an architecture note or a plan.
2. **A change of technical direction updates the architecture notes in the same change as the
   code**: a design that turned out wrong, a dependency swap, an invalidated assumption.
3. **A decision is authoritative over an architecture note**; where they disagree, fix the note.
4. **Research notes are not decisions**: nothing in one is committed until it is in `decisions/`.
5. **A plan is deleted in the change that finishes its work**, once what it found has moved to the
   architecture notes and the decisions. Settling a design with a spec is fine; when it is done,
   split it into these documents rather than committing it as a spec.

## Building and checking

- **`Taskfile.yml` is the index of what can be run**; `task` lists it. Add a task for anything
  routine rather than documenting a command elsewhere.
- **Run `task check` before committing** (fmt, clippy with `-D warnings`, tests, and the app again
  with the `midi` feature): it is what CI runs.
- The real-SoundFont test and `task run` read the bank from `PM_SOUNDFONT`; never commit a path
  to one.
- **Never try a change on a default port (7370–7379) or with the person's data**: this checkout's
  hundred (main 74xx, worktrees 75xx… in `git worktree list` order; app x70, builder x71),
  `PM_PACKAGE_BUILDER_RECENT=` empty, and a trial folder; see
  [the decision](docs/decisions/repository.md#trial-runs-keep-off-the-persons-own-ports-and-data).
- Crates: `crates/song/pm-song` (MIDI into a timeline), `crates/song/pm-pkg` (`.pmpkg` packages
  and the catalog), `crates/playback/pm-audio` (sequencer, player, cpal output),
  `crates/playback/pm-display` (SDL3 screen and song browser), `crates/playback/pm-midi` (MIDI
  out and in, for the app's `midi` feature), `crates/playback/pm-bank` (the bundled GM bank,
  GeneralUser GS), `crates/machine/pm-machine-core` (the
  machine under the app's screen: settings, bank, audio, MIDI, the song list, words, the window, the
  device run), `crates/machine/pianomachine` (the app), `crates/machine/pm-machine-ios` (the iOS
  app's static library, for the iPhone and the iPad; the shell is `ports/machine/ios`),
  `crates/machine/pm-api` (the app's
  HTTP API, on this device or the home network, `km-api`'s shape), `crates/machine/pm-pack` (the
  command line over specs), `crates/machine/pm-library` (the song library, headless), `crates/song/pm-curation` (the Package Builder's database, scan and words),
  `tools/cmd/pm-package-builder` (the
  Package Builder). Platform (`sm-locale`, `sm-osopen`, `sm-androidlog`, `sm-register`, `sm-android`, `sm-ios`), song (`sm-pkg`, `sm-fixes`, `sm-melody`, `sm-lyrics`), audio
  (`sm-audio-out`, `sm-bank`, `sm-midi-io`), screen (`sm-qr`, `sm-text`, `sm-ui`), and web (`sm-web-guard`, `sm-web-static`, `sm-folders`, `sm-webshell`) crates come
  from `songmachine-lib`.
- **Every word the Package Builder shows is a catalog key** (`pm-curation/i18n/*.ftl`, every
  locale in step with `en.ftl`); its tests fail on a key said but not in the catalog.
- **Mirror KaraokeMachine's layout and names** (crates, folders, modules, types, routes, pages;
  `pm-` for `km-`) for anything with a KaraokeMachine counterpart; see
  [the decision](docs/decisions/repository.md#the-code-mirrors-karaokemachines).
- **List every copy from KaraokeMachine** in
  [`docs/architecture/from-karaokemachine.md`](docs/architecture/from-karaokemachine.md), with what
  changed, in the same change as the copy.
- Nothing reached from the audio callback allocates, locks or does I/O; see `pm-audio`'s crate docs.
- **Code only one platform compiles goes in a file named for it** (`windows.rs`, `macos.rs`,
  `linux.rs`, `android.rs`, `ios.rs`), and every other platform's stand-in in `other.rs`; a
  shared file keeps only the `#[cfg]` declarations. CI's `platforms` rules find them; see
  [the decision](docs/decisions/repository.md#code-only-one-platform-compiles-is-a-file-named-for-it).
- **Write US English everywhere**: text, identifiers, comments and docs (`color`, `center`, `-ize`); see
  [the decision](docs/decisions/repository.md#everything-is-written-in-us-english).

## README

- **Keep [`docs/GUIDE.md`](docs/GUIDE.md) current, and the README short.** Any change a user would
  notice updates the guide in the same commit; the README only when its summary, install table or
  screenshots change.
- **Draw the README's screenshots with `task screenshots`**: public-domain songs only, from
  `tools/dev/screenshots/`; a new picture or song goes in there and in the script, never a one-off.
- **Never redraw the README's pictures in a feature PR**: leave `docs/images` and the pictures'
  alt text and captions alone; a PR of its own redraws them all. See
  [the decision](docs/decisions/repository.md#the-readme-is-for-the-people-who-use-it).
- **The README is for end users only**: installed programs' commands, never `task` or `cargo`.
  Anything about building, running from source or packaging goes in [`BUILDING.md`](BUILDING.md).

## Worktrees

- **Always work in a git worktree, never in the main checkout.** Before the first edit to a tracked
  file, use your tool's worktree command (Claude Code: `EnterWorktree`), or `git fetch origin`, then
  `git worktree add -b <branch> .claude/worktrees/<branch> origin/master`. Never branch from the
  local `master`: merges happen on GitHub, so it is often behind.
- Keep the main checkout on a clean `master`: no edits, builds, branch switches or commits there.
- After merging, remove the worktree and delete its branch.
