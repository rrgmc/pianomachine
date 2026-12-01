# PianoMachine

A Rust + SDL3 app for learning to play songs from MIDI/KAR files. See
[`docs/PLAN.md`](docs/PLAN.md) for the idea and [`docs/specs/`](docs/specs/) for the specs.

## Building and checking

- **`Taskfile.yml` is the index of what can be run**; `task` lists it. Add a task for anything
  routine rather than documenting a command elsewhere.
- **Run `task check` before committing** (fmt, clippy with `-D warnings`, tests): it is what CI runs.
- The real-SoundFont test and `task run` read the bank from `PM_SOUNDFONT`; never commit a path
  to one.
- Crates: `crates/song/pm-song` (MIDI into a timeline), `crates/song/pm-pkg` (`.pmpkg` packages
  and the catalog), `crates/playback/pm-audio` (sequencer, player, cpal output),
  `crates/playback/pm-display` (SDL3 screen and song browser), `crates/machine/pianomachine` (the
  app), `crates/machine/pm-pack` (builds packages until the Package Builder exists).
- Nothing reached from the audio callback allocates, locks or does I/O; see `pm-audio`'s crate docs.

## README

- **Keep [`README.md`](README.md) current.** Any change a user would notice (a feature, a platform, a
  status change such as the first code landing) updates the README in the same commit.

## Worktrees

- **Always work in a git worktree, never in the main checkout.** Before the first edit to a tracked
  file, call `EnterWorktree` (or `git worktree add -b <branch> .claude/worktrees/<branch> master`).
- Keep the main checkout on a clean `master`: no edits, builds, branch switches or commits there.
- After merging, remove the worktree and delete its branch.
